use crate::library::{data_dir, err};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
use tauri::{AppHandle, Emitter};

/// Altera só as chaves pedidas, preservando o resto do ini.
fn set_key(ini: &mut Vec<String>, section: &str, key: &str, val: &str) {
    let head = format!("[{section}]");
    let start = match ini.iter().position(|l| l.trim() == head) {
        Some(i) => i,
        None => { ini.push(head); ini.len() - 1 }
    };
    let end = ini[start + 1..].iter().position(|l| l.starts_with('[')).map_or(ini.len(), |i| start + 1 + i);
    let line = format!("{key} = {val}");
    match (start + 1..end).find(|&i| ini[i].split('=').next().map(str::trim) == Some(key)) {
        Some(i) => ini[i] = line,
        None => ini.insert(end, line),
    }
}

#[tauri::command]
pub fn apply_preset(memstick: String, profile: String, backend: String) -> Result<String, String> {
    // resolução, frameskip, auto, skip buffer, lazy cache, upscale, filtro, velocidade alternativa
    let p = match profile.as_str() {
        "batata" => ["1", "1", "False", "True", "True", "1", "1", "0"],
        "equilibrado" => ["2", "0", "False", "False", "True", "1", "1", "0"],
        "fps60" => ["2", "0", "False", "False", "False", "1", "1", "0"],
        "hd" => ["4", "0", "False", "False", "False", "2", "1", "0"],
        _ => return Err("Perfil desconhecido".into()),
    };
    let api = match backend.as_str() {
        "opengl" => "0 (OPENGL)", "d3d11" => "2 (DIRECT3D11)", "vulkan" => "3 (VULKAN)",
        _ => return Err("Backend desconhecido".into()),
    };
    let path = Path::new(&memstick).join("PSP/SYSTEM/ppsspp.ini");
    let text = fs::read_to_string(&path).map_err(|_| "ppsspp.ini não encontrado: abra o PPSSPP uma vez e confira a pasta memstick")?;
    let stamp = std::time::UNIX_EPOCH.elapsed().map_err(err)?.as_secs();
    let backup = path.with_extension(format!("ini.{stamp}.bak"));
    fs::copy(&path, &backup).map_err(err)?;
    let mut ini: Vec<String> = text.lines().map(String::from).collect();
    let keys = ["InternalResolution", "FrameSkip", "AutoFrameSkip", "SkipBufferEffects",
        "TextureBackoffCache", "TexScalingLevel", "TextureFiltering", "FrameRate"];
    for (k, v) in keys.iter().zip(p) { set_key(&mut ini, "Graphics", k, v); }
    set_key(&mut ini, "Graphics", "GraphicsBackend", api);
    set_key(&mut ini, "General", "EnableCheats", "True");
    fs::write(&path, ini.join("\n")).map_err(err)?;
    Ok(format!("Perfil aplicado. Backup: {}", backup.display()))
}

#[tauri::command]
pub fn hardware() -> BTreeMap<&'static str, String> {
    let mut s = sysinfo::System::new_all();
    s.refresh_memory();
    let (cpu, ram) = (s.cpus().len(), s.total_memory() / 1_073_741_824);
    let tip = if cpu <= 2 || ram < 4 { "batata" } else if cpu >= 8 && ram >= 12 { "hd" } else { "equilibrado" };
    BTreeMap::from([("cpu", cpu.to_string()), ("ram", ram.to_string()), ("profile", tip.to_string())])
}

#[tauri::command]
pub fn launch(app: AppHandle, exe: String, rom: String, fullscreen: bool) -> Result<u32, String> {
    if cfg!(target_os = "android") {
        return Err("Lançamento no Android ainda não implementado (requer plugin Kotlin com Intent)".into());
    }
    let name = Path::new(&exe).file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    if !name.starts_with("ppsspp") { return Err("Selecione o executável do PPSSPP".into()); }
    if !Path::new(&rom).is_file() { return Err("ROM não encontrada".into()); }
    let log = data_dir(&app)?.join("ppsspp.log");
    let mut cmd = Command::new(&exe);
    cmd.arg(format!("--log={}", log.display()));
    if fullscreen { cmd.arg("--fullscreen"); }
    let mut child = cmd.arg(&rom).spawn().map_err(err)?;
    let pid = child.id();
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code());
        let text = String::from_utf8_lossy(&fs::read(log).unwrap_or_default()).into_owned();
        let lines: Vec<_> = text.lines().collect();
        let tail = lines[lines.len().saturating_sub(40)..].join("\n");
        let _ = app.emit("game-exit", format!("PPSSPP encerrou (código {code:?})\n{tail}"));
    });
    Ok(pid)
}
