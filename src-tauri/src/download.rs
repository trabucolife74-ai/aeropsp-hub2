use crate::library::{data_dir, err, extract_zip, hash_file, import_path, Game};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter};

#[derive(Deserialize)]
pub struct Item { id: String, file: String, url: String, sha256: String }
#[derive(Serialize, Clone)]
struct Progress { id: String, done: u64, total: u64, mbps: f64, eta: u64 }

fn safe(n: &str) -> bool {
    !n.is_empty() && !n.starts_with('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || "._- ".contains(c))
}

#[tauri::command]
pub async fn fetch_catalog(app: AppHandle, url: String) -> Result<serde_json::Value, String> {
    let cache = data_dir(&app)?.join("catalog.json");
    let remote = async {
        if !url.starts_with("https://") { return Err("Use uma URL https".to_string()); }
        let v: serde_json::Value = serde_json::from_slice(
            &reqwest::get(&url).await.map_err(err)?.error_for_status().map_err(err)?.bytes().await.map_err(err)?,
        ).map_err(err)?;
        if !v["items"].is_array() { return Err("Catálogo inválido".into()); }
        Ok(v)
    }.await;
    match remote {
        Ok(v) => {
            // troca atômica; a versão anterior fica em .bak
            let tmp = cache.with_extension("tmp");
            fs::write(&tmp, v.to_string()).map_err(err)?;
            let _ = fs::copy(&cache, cache.with_extension("bak"));
            fs::rename(tmp, &cache).map_err(err)?;
            Ok(v)
        }
        Err(e) => fs::read(&cache).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or(e),
    }
}

#[tauri::command]
pub async fn download(app: AppHandle, item: Item) -> Result<Vec<Game>, String> {
    if !safe(&item.id) || !safe(&item.file) || !item.url.starts_with("https://") {
        return Err("Item do catálogo inválido".into());
    }
    let dir = data_dir(&app)?.join("downloads").join(&item.id);
    fs::create_dir_all(&dir).map_err(err)?;
    let (part, dest) = (dir.join(format!("{}.part", item.file)), dir.join(&item.file));
    let have = part.metadata().map(|m| m.len()).unwrap_or(0);

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(30))
        .build().map_err(err)?;
    let mut req = client.get(&item.url);
    if have > 0 { req = req.header("Range", format!("bytes={have}-")); }
    let res = req.send().await.map_err(|e| format!("Sem conexão: {e}"))?;

    // 416: o .part já está completo (ou inválido); o hash decide
    if res.status().as_u16() != 416 {
        let res = res.error_for_status().map_err(err)?;
        let resumed = res.status().as_u16() == 206;
        let mut done = if resumed { have } else { 0 };
        let total = done + res.content_length().unwrap_or(0);
        let mut out = fs::OpenOptions::new().create(true).write(true)
            .append(resumed).truncate(!resumed).open(&part).map_err(err)?;
        let (start, first, mut last) = (Instant::now(), done, Instant::now());
        let mut stream = res.bytes_stream();
        while let Some(chunk) = stream.next().await {
            // erro de rede mantém o .part para retomar depois
            let chunk = chunk.map_err(|e| format!("Conexão interrompida (pode retomar): {e}"))?;
            out.write_all(&chunk).map_err(err)?;
            done += chunk.len() as u64;
            if last.elapsed().as_millis() > 250 || done == total {
                let bps = (done - first) as f64 / start.elapsed().as_secs_f64().max(0.001);
                let eta = (total.saturating_sub(done) as f64 / bps.max(1.0)) as u64;
                let _ = app.emit("progress", Progress { id: item.id.clone(), done, total, mbps: bps / 1_048_576.0, eta });
                last = Instant::now();
            }
        }
        if total > 0 && done < total { return Err("Download incompleto, tente retomar".into()); }
    }
    if !hash_file(&part)?.eq_ignore_ascii_case(&item.sha256) {
        let _ = fs::remove_file(&part);
        return Err("SHA-256 não confere; arquivo removido".into());
    }
    fs::rename(&part, &dest).map_err(err)?;
    let target = if item.file.to_lowercase().ends_with(".zip") {
        let out = dir.join("content");
        if let Err(e) = extract_zip(&dest, &out) { let _ = fs::remove_dir_all(&out); return Err(e); }
        let _ = fs::remove_file(&dest);
        out
    } else { dest };
    import_path(&app, &target)
}
