use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{self, Read, Seek, SeekFrom}, path::{Path, PathBuf}};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Game {
    pub path: String, pub title: String, pub game_id: String, pub region: String,
    pub size: u64, pub sha256: String, pub icon: Option<String>,
    #[serde(default)] pub favorite: bool,
    #[serde(default)] pub collection: String,
}

pub fn err<E: ToString>(e: E) -> String { e.to_string() }
pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(err)?;
    fs::create_dir_all(&d).map_err(err)?;
    Ok(d)
}
pub fn hash_file(p: &Path) -> Result<String, String> {
    let mut f = File::open(p).map_err(err)?;
    let mut h = Sha256::new();
    io::copy(&mut f, &mut h).map_err(err)?;
    Ok(format!("{:x}", h.finalize()))
}

fn at(f: &mut File, off: u64, len: usize) -> io::Result<Vec<u8>> {
    f.seek(SeekFrom::Start(off))?;
    let mut b = vec![0; len];
    f.read_exact(&mut b)?;
    Ok(b)
}
fn le32(b: &[u8], o: usize) -> u32 { b.get(o..o + 4).map_or(0, |s| u32::from_le_bytes(s.try_into().unwrap())) }

/// Lê um setor de 2048 bytes de ISO ou CSO (CISO v1).
fn sector(f: &mut File, cso: bool, n: u32) -> io::Result<Vec<u8>> {
    if !cso { return at(f, n as u64 * 2048, 2048); }
    let h = at(f, 0, 24)?;
    let (block, align) = (le32(&h, 16), h[21]);
    if block != 2048 || align > 22 { return Err(io::ErrorKind::Unsupported.into()); }
    let idx = at(f, 24 + n as u64 * 4, 8)?;
    let (a, b) = (le32(&idx, 0), le32(&idx, 4));
    let start = ((a & 0x7fff_ffff) as u64) << align;
    let end = ((b & 0x7fff_ffff) as u64) << align;
    if a & 0x8000_0000 != 0 { return at(f, start, 2048); }
    let raw = at(f, start, end.saturating_sub(start).min(8192) as usize)?;
    let mut out = vec![0; 2048];
    flate2::read::DeflateDecoder::new(&raw[..]).read_exact(&mut out)?;
    Ok(out)
}

/// Localiza um arquivo no ISO9660 (ex.: PSP_GAME/PARAM.SFO).
fn iso_file(f: &mut File, cso: bool, path: &str) -> Option<Vec<u8>> {
    let pvd = sector(f, cso, 16).ok()?;
    let (mut lba, mut size) = (le32(&pvd, 158), le32(&pvd, 166));
    for part in path.split('/') {
        let mut found = None;
        'dir: for s in 0..size.div_ceil(2048).min(64) {
            let d = sector(f, cso, lba + s).ok()?;
            let mut o = 0;
            while o + 34 <= d.len() && d[o] != 0 {
                let name = d.get(o + 33..o + 33 + d[o + 32] as usize)?;
                if String::from_utf8_lossy(name).split(';').next() == Some(part) {
                    found = Some((le32(&d, o + 2), le32(&d, o + 10)));
                    break 'dir;
                }
                o += d[o] as usize;
            }
        }
        (lba, size) = found?;
    }
    if size > 4_000_000 { return None; }
    let mut out = Vec::new();
    for s in 0..size.div_ceil(2048) { out.extend(sector(f, cso, lba + s).ok()?); }
    out.truncate(size as usize);
    Some(out)
}

fn sfo_get(s: &[u8], key: &str) -> Option<String> {
    if s.get(..4)? != b"\0PSF" { return None; }
    let (keys, data) = (le32(s, 8) as usize, le32(s, 12) as usize);
    for i in 0..(le32(s, 16) as usize).min(256) {
        let e = 20 + i * 16;
        let k = keys + u16::from_le_bytes([*s.get(e)?, *s.get(e + 1)?]) as usize;
        if s.get(k..)?.split(|&c| c == 0).next()? == key.as_bytes() {
            let v = data + le32(s, e + 12) as usize;
            let raw = s.get(v..v + le32(s, e + 4) as usize)?;
            return Some(String::from_utf8_lossy(raw).trim_end_matches('\0').to_string());
        }
    }
    None
}

fn inspect(p: &Path) -> Result<Game, String> {
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mut f = File::open(p).map_err(err)?;
    let (mut sfo, mut png) = (None, None);
    match ext.as_str() {
        "iso" | "cso" => {
            let c = ext == "cso";
            sfo = iso_file(&mut f, c, "PSP_GAME/PARAM.SFO");
            png = iso_file(&mut f, c, "PSP_GAME/ICON0.PNG");
        }
        "pbp" => {
            let h = at(&mut f, 0, 40).map_err(err)?;
            let part = |f: &mut File, i: usize| {
                let (a, b) = (le32(&h, 8 + i * 4), le32(&h, 12 + i * 4));
                let n = b.saturating_sub(a) as usize;
                (n > 0 && n < 4_000_000).then(|| at(f, a as u64, n).ok()).flatten()
            };
            sfo = part(&mut f, 0);
            png = part(&mut f, 1);
        }
        _ => {} // CHD: importado sem metadados internos
    }
    let get = |k| sfo.as_deref().and_then(|s| sfo_get(s, k));
    let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let game_id = get("DISC_ID").unwrap_or_default();
    let region = match game_id.get(..4) {
        Some("ULUS" | "UCUS" | "NPUH" | "NPUG") => "América",
        Some("ULES" | "UCES" | "NPEH" | "NPEG") => "Europa",
        Some("ULJM" | "ULJS" | "UCJS" | "NPJH") => "Japão",
        Some("UCAS" | "ULAS") => "Ásia",
        _ => "Desconhecida",
    }.to_string();
    Ok(Game {
        path: p.to_string_lossy().into(), title: get("TITLE").unwrap_or(stem), game_id, region,
        size: p.metadata().map_err(err)?.len(), sha256: hash_file(p)?,
        icon: png.map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b))),
        ..Default::default()
    })
}

pub fn load(app: &AppHandle) -> Vec<Game> {
    data_dir(app).ok().and_then(|d| fs::read(d.join("library.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn save(app: &AppHandle, g: &[Game]) -> Result<(), String> {
    let d = data_dir(app)?;
    let tmp = d.join("library.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(g).map_err(err)?).map_err(err)?;
    fs::rename(tmp, d.join("library.json")).map_err(err)
}

pub fn extract_zip(zip: &Path, dest: &Path) -> Result<(), String> {
    // ZipArchive::extract rejeita caminhos que escapam do destino (zip slip)
    zip::ZipArchive::new(File::open(zip).map_err(err)?).map_err(err)?.extract(dest).map_err(err)
}

pub fn import_path(app: &AppHandle, root: &Path) -> Result<Vec<Game>, String> {
    let mut games = load(app);
    let mut queue = vec![root.to_path_buf()];
    while let Some(q) = queue.pop() {
        for e in walkdir::WalkDir::new(q).into_iter().flatten().filter(|e| e.file_type().is_file()) {
            let p = e.path();
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
            if ext == "zip" {
                let out = data_dir(app)?.join("roms").join(&hash_file(p)?[..16]);
                if !out.exists() && extract_zip(p, &out).is_ok() { queue.push(out); }
            } else if ["iso", "cso", "chd", "pbp"].contains(&ext.as_str())
                && !games.iter().any(|g| Path::new(&g.path) == p) {
                if let Ok(g) = inspect(p) { games.push(g); }
            }
        }
    }
    save(app, &games)?;
    Ok(games)
}

#[tauri::command]
pub fn list_games(app: AppHandle) -> Vec<Game> { load(&app) }
#[tauri::command]
pub async fn scan(app: AppHandle, dir: String) -> Result<Vec<Game>, String> {
    tauri::async_runtime::spawn_blocking(move || import_path(&app, Path::new(&dir))).await.map_err(err)?
}
#[tauri::command]
pub fn update_game(app: AppHandle, path: String, favorite: bool, collection: String) -> Result<(), String> {
    let mut g = load(&app);
    for x in g.iter_mut().filter(|x| x.path == path) { x.favorite = favorite; x.collection = collection.clone(); }
    save(&app, &g)
}
