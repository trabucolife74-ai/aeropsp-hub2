use crate::library::err;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize)]
pub struct Cheat { name: String, enabled: bool, lines: Vec<String> }

fn id_ok(id: &str) -> bool {
    id.len() == 9 && id.is_ascii() && id[..4].chars().all(|c| c.is_ascii_uppercase()) && id[4..].chars().all(|c| c.is_ascii_digit())
}
fn hex(s: &str) -> bool { s.len() == 10 && s.starts_with("0x") && s[2..].chars().all(|c| c.is_ascii_hexdigit()) }

/// Aceita arquivo por jogo ou cheat.db (filtra o bloco _S do ID).
pub fn parse(text: &str, id: &str) -> Result<Vec<Cheat>, String> {
    let (mut out, mut active): (Vec<Cheat>, bool) = (Vec::new(), true);
    for (n, l) in text.trim_start_matches('\u{feff}').lines().map(str::trim).enumerate() {
        if let Some(s) = l.strip_prefix("_S ") {
            active = s.replace('-', "").trim() == id;
        } else if !active || l.is_empty() || l.starts_with("_G") || l.starts_with('#') || l.starts_with("//") {
            continue;
        } else if l.starts_with("_C0") || l.starts_with("_C1") {
            out.push(Cheat { name: l[3..].trim().into(), enabled: l.starts_with("_C1"), lines: vec![] });
        } else {
            let p: Vec<_> = l.split_whitespace().collect();
            match (p.as_slice(), out.last_mut()) {
                (["_L", a, v], Some(c)) if hex(a) && hex(v) => c.lines.push(format!("_L {a} {v}")),
                _ => return Err(format!("Linha {} inválida: {l}", n + 1)),
            }
        }
    }
    if let Some(c) = out.iter().find(|c| c.lines.is_empty() || c.name.is_empty()) {
        return Err(format!("Cheat sem nome ou sem códigos: {}", c.name));
    }
    Ok(out)
}

pub fn render(id: &str, list: &[Cheat]) -> String {
    let mut s = format!("_S {}-{}\n_G {id}\n", &id[..4], &id[4..]);
    for c in list {
        s += &format!("_C{} {}\n", c.enabled as u8, c.name);
        for l in &c.lines { s += l; s.push('\n'); }
    }
    s
}

#[tauri::command]
pub fn parse_cheats(text: String, game_id: String) -> Result<Vec<Cheat>, String> {
    if !id_ok(&game_id) { return Err("Game ID inválido".into()); }
    parse(&text, &game_id)
}
#[tauri::command]
pub fn load_cheats(memstick: String, game_id: String) -> Result<String, String> {
    if !id_ok(&game_id) { return Err("Game ID inválido".into()); }
    let p = Path::new(&memstick).join("PSP/Cheats").join(format!("{game_id}.ini"));
    if !p.exists() { return Ok(String::new()); }
    fs::read_to_string(p).map_err(err)
}
#[tauri::command]
pub fn save_cheats(memstick: String, game_id: String, text: String) -> Result<usize, String> {
    let list = parse_cheats(text, game_id.clone())?;
    let dir = Path::new(&memstick).join("PSP/Cheats");
    fs::create_dir_all(&dir).map_err(err)?;
    let p = dir.join(format!("{game_id}.ini"));
    if p.exists() { fs::copy(&p, p.with_extension("ini.bak")).map_err(err)?; }
    fs::write(p, render(&game_id, &list)).map_err(err)?;
    Ok(list.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn valida_cwcheat() {
        assert_eq!(super::parse("_C1 A\n_L 0x20000000 0x00000001", "ULUS12345").unwrap().len(), 1);
        assert!(super::parse("_C0 A\n_L 0x123 zz", "ULUS12345").is_err());
    }
}
