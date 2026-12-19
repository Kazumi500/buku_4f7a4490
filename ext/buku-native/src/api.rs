//! Request dispatcher: one JSON-in / JSON-out route used by the TSX screens.

use crate::db::{self, Res};
use crate::util::*;
use crate::{export, master, ops};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::Path;

/// Route handler with explicit folders (used by tests and by the app host).
pub fn handle_in(route: &str, body: &str, data_dir: &Path, export_dir: &Path) -> Result<String, String> {
    let conn = db::open_at(&data_dir.join("buku.db"))?;
    auto_backup(&conn, data_dir);
    let b: Value = if body.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(body).map_err(|e| format!("Permintaan tidak valid: {e}"))?
    };
    let route = route.trim();
    let result: Res<Value> = if route == "/app/info" {
        app_info(&conn, data_dir, export_dir)
    } else if route == "/backup/now" {
        backup_now(&conn, data_dir)
    } else if route == "/pref/save" {
        pref_save(&conn, &b)
    } else if let Some(r) = master::dispatch(&conn, route, &b) {
        r
    } else if let Some(r) = ops::dispatch(&conn, route, &b) {
        r
    } else if let Some(r) = export::dispatch(&conn, route, &b, export_dir) {
        r
    } else {
        Err(format!("Rute tidak dikenal: {route}"))
    };
    match result {
        Ok(v) => Ok(v.to_string()),
        Err(e) => Err(e),
    }
}

/// Route handler using the folders the desktop app runs with.
pub fn handle(route: &str, body: &str) -> Result<String, String> {
    handle_in(route, body, &db::data_dir(), &db::export_dir())
}

fn backup_dir(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("backups")
}

fn vacuum_into(conn: &Connection, dest: &Path) -> Res<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder cadangan: {e}"))?;
    }
    if dest.exists() {
        let _ = std::fs::remove_file(dest);
    }
    let escaped = dest.display().to_string().replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}'")).map_err(|e| format!("Gagal membuat cadangan: {e}"))?;
    Ok(())
}

/// One backup per calendar day, keeping the seven newest daily files.
fn auto_backup(conn: &Connection, data_dir: &Path) {
    let day = today();
    if db::meta_get(conn, "last_backup").as_deref() == Some(day.as_str()) {
        return;
    }
    let dir = backup_dir(data_dir);
    let dest = dir.join(format!("buku-{day}.db"));
    if vacuum_into(conn, &dest).is_err() {
        return;
    }
    let _ = db::meta_set(conn, "last_backup", &day);
    // Rotate: daily files sort by date in their names.
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut daily: Vec<std::path::PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let Some(n) = p.file_name().and_then(|s| s.to_str()) else { return false };
                n.len() == 18 && n.starts_with("buku-") && n.ends_with(".db")
            })
            .collect();
        daily.sort();
        if daily.len() > 7 {
            for old in &daily[..daily.len() - 7] {
                let _ = std::fs::remove_file(old);
            }
        }
    }
}

fn backup_now(conn: &Connection, data_dir: &Path) -> Res<Value> {
    let secs: i64 = timestamp().parse().unwrap_or(0);
    let name = format!("buku-manual-{}-{secs}.db", today());
    let dest = backup_dir(data_dir).join(name);
    vacuum_into(conn, &dest)?;
    Ok(json!({"path": dest.display().to_string()}))
}

fn app_info(conn: &Connection, data_dir: &Path, export_dir: &Path) -> Res<Value> {
    let version = env!("CARGO_PKG_VERSION");
    let backup_count = std::fs::read_dir(backup_dir(data_dir)).map(|rd| rd.flatten().count()).unwrap_or(0);
    Ok(json!({
        "version": version,
        "dataDir": data_dir.display().to_string(),
        "dbPath": data_dir.join("buku.db").display().to_string(),
        "backupDir": backup_dir(data_dir).display().to_string(),
        "backupCount": backup_count,
        "exportDir": export_dir.display().to_string(),
        "theme": db::meta_get(conn, "theme").unwrap_or_else(|| "light".into()),
        "companyName": db::meta_get(conn, "company_name").unwrap_or_else(|| "GAS JAYA".into()),
    }))
}

fn pref_save(conn: &Connection, b: &Value) -> Res<Value> {
    let theme = jtrim(b, "theme").to_lowercase();
    if theme == "light" || theme == "dark" {
        db::meta_set(conn, "theme", &theme)?;
    }
    Ok(json!({"ok": true}))
}
