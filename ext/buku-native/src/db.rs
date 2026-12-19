//! SQLite storage for Buku: schema, template seed, and small query helpers.

use rusqlite::{Connection, OptionalExtension, params};
use std::path::PathBuf;

pub type Res<T> = Result<T, String>;

pub fn open_at(path: &std::path::Path) -> Res<Connection> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let conn = Connection::open(path).map_err(|e| format!("Gagal membuka basis data: {e}"))?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 4000;")
        .map_err(|e| format!("Gagal menyiapkan basis data: {e}"))?;
    init_schema(&conn)?;
    Ok(conn)
}

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("BUKU_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if cfg!(windows) {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("Buku");
        }
    }
    if cfg!(target_os = "macos") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/Buku");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("buku");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/buku");
    }
    PathBuf::from("buku-data")
}

pub fn export_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("BUKU_EXPORT_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if cfg!(windows) {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            return PathBuf::from(profile).join("Documents").join("Buku").join("Ekspor");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join("Documents").join("Buku").join("Ekspor");
    }
    PathBuf::from("buku-ekspor")
}

fn init_schema(conn: &Connection) -> Res<()> {
    conn.execute_batch(
        r#"
CREATE TABLE IF NOT EXISTS meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS units (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  code TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  location TEXT NOT NULL DEFAULT '',
  sort INTEGER NOT NULL DEFAULT 0,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS sale_groups (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  sort INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS group_units (
  group_id INTEGER NOT NULL REFERENCES sale_groups(id) ON DELETE CASCADE,
  unit_id INTEGER NOT NULL REFERENCES units(id),
  PRIMARY KEY (group_id, unit_id)
);

CREATE TABLE IF NOT EXISTS cash_pos (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  sort INTEGER NOT NULL DEFAULT 0,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS partners (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  is_supplier INTEGER NOT NULL DEFAULT 0,
  is_pembeli INTEGER NOT NULL DEFAULT 0,
  is_kebun INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS drivers (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  note TEXT NOT NULL DEFAULT '',
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS accounts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  code TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  type TEXT NOT NULL,
  is_system INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS expense_categories (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  sort INTEGER NOT NULL DEFAULT 0,
  active INTEGER NOT NULL DEFAULT 1,
  account_id INTEGER NOT NULL REFERENCES accounts(id)
);

CREATE TABLE IF NOT EXISTS unit_categories (
  unit_id INTEGER NOT NULL REFERENCES units(id),
  category_id INTEGER NOT NULL REFERENCES expense_categories(id),
  sort INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (unit_id, category_id)
);

CREATE TABLE IF NOT EXISTS daily_entries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  unit_id INTEGER NOT NULL REFERENCES units(id),
  date TEXT NOT NULL,
  kg REAL NOT NULL DEFAULT 0,
  price REAL NOT NULL DEFAULT 0,
  purchase INTEGER NOT NULL DEFAULT 0,
  uang_masuk INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '',
  UNIQUE (unit_id, date)
);

CREATE TABLE IF NOT EXISTS daily_expenses (
  daily_id INTEGER NOT NULL REFERENCES daily_entries(id) ON DELETE CASCADE,
  category_id INTEGER NOT NULL REFERENCES expense_categories(id),
  amount INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (daily_id, category_id)
);

CREATE TABLE IF NOT EXISTS garden_entries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  unit_id INTEGER NOT NULL REFERENCES units(id),
  date TEXT NOT NULL,
  partner_id INTEGER REFERENCES partners(id) ON DELETE SET NULL,
  collector TEXT NOT NULL DEFAULT '',
  tonnage REAL NOT NULL DEFAULT 0,
  price REAL NOT NULL DEFAULT 0,
  gross INTEGER NOT NULL DEFAULT 0,
  lansir_rate REAL NOT NULL DEFAULT 0,
  lansir INTEGER NOT NULL DEFAULT 0,
  net INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS sales (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  date TEXT NOT NULL,
  scope_type TEXT NOT NULL CHECK (scope_type IN ('unit', 'group')),
  scope_id INTEGER NOT NULL,
  driver_id INTEGER REFERENCES drivers(id) ON DELETE SET NULL,
  partner_id INTEGER REFERENCES partners(id) ON DELETE SET NULL,
  kg REAL NOT NULL DEFAULT 0,
  price REAL NOT NULL DEFAULT 0,
  amount INTEGER NOT NULL DEFAULT 0,
  loding_ram TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS monthly_costs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  period TEXT NOT NULL,
  unit_id INTEGER NOT NULL REFERENCES units(id),
  category_id INTEGER NOT NULL REFERENCES expense_categories(id),
  name TEXT NOT NULL DEFAULT '',
  amount INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS kas_entries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  date TEXT NOT NULL,
  person TEXT NOT NULL DEFAULT '',
  description TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('masuk', 'keluar')),
  amount INTEGER NOT NULL DEFAULT 0,
  pos_id INTEGER NOT NULL REFERENCES cash_pos(id),
  source TEXT NOT NULL DEFAULT '',
  unit_id INTEGER REFERENCES units(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS employees (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  position TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL DEFAULT '',
  base INTEGER NOT NULL DEFAULT 0,
  allowance INTEGER NOT NULL DEFAULT 0,
  rate INTEGER NOT NULL DEFAULT 0,
  sort INTEGER NOT NULL DEFAULT 0,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS payroll (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  period TEXT NOT NULL,
  employee_id INTEGER REFERENCES employees(id) ON DELETE SET NULL,
  name TEXT NOT NULL,
  position TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL DEFAULT '',
  base INTEGER NOT NULL DEFAULT 0,
  allowance INTEGER NOT NULL DEFAULT 0,
  hours REAL NOT NULL DEFAULT 0,
  rate INTEGER NOT NULL DEFAULT 0,
  gross INTEGER NOT NULL DEFAULT 0,
  panjar INTEGER NOT NULL DEFAULT 0,
  net INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS opening_balances (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL CHECK (kind IN ('unit', 'cash')),
  ref_id INTEGER NOT NULL,
  period TEXT NOT NULL,
  amount INTEGER NOT NULL DEFAULT 0,
  UNIQUE (kind, ref_id, period)
);

CREATE TABLE IF NOT EXISTS periods (
  period TEXT PRIMARY KEY,
  closed INTEGER NOT NULL DEFAULT 0,
  closed_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS journal_entries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  date TEXT NOT NULL,
  period TEXT NOT NULL,
  source_type TEXT NOT NULL,
  source_id INTEGER NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '',
  UNIQUE (source_type, source_id)
);

CREATE TABLE IF NOT EXISTS journal_lines (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  entry_id INTEGER NOT NULL REFERENCES journal_entries(id) ON DELETE CASCADE,
  account_id INTEGER NOT NULL REFERENCES accounts(id),
  debit INTEGER NOT NULL DEFAULT 0,
  credit INTEGER NOT NULL DEFAULT 0,
  unit_id INTEGER,
  pos_id INTEGER,
  memo TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_daily_unit_date ON daily_entries(unit_id, date);
CREATE INDEX IF NOT EXISTS idx_garden_unit_date ON garden_entries(unit_id, date);
CREATE INDEX IF NOT EXISTS idx_sales_scope_date ON sales(scope_type, scope_id, date);
CREATE INDEX IF NOT EXISTS idx_sales_date ON sales(date);
CREATE INDEX IF NOT EXISTS idx_kas_date ON kas_entries(date);
CREATE INDEX IF NOT EXISTS idx_payroll_period ON payroll(period);
CREATE INDEX IF NOT EXISTS idx_monthly_cost_period ON monthly_costs(period, unit_id);
CREATE INDEX IF NOT EXISTS idx_journal_lines_entry ON journal_lines(entry_id);
"#,
    )
    .map_err(|e| format!("Gagal membuat skema: {e}"))?;

    let seeded: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = 'seeded'", [], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    if seeded.is_none() {
        seed(conn)?;
    }
    Ok(())
}

fn seed(conn: &Connection) -> Res<()> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("INSERT OR IGNORE INTO meta(key, value) VALUES ('company_name', 'GAS JAYA')", [])
        .map_err(|e| e.to_string())?;

    // Chart of accounts (template).
    let accounts: [(&str, &str, &str, i64); 11] = [
        ("1101", "Kas Timbangan", "aset", 1),
        ("1102", "Kas Pusat", "aset", 1),
        ("1201", "Piutang Penjualan TBS", "aset", 1),
        ("2101", "Utang Pembelian Buah Kebun", "liabilitas", 1),
        ("2102", "Utang Biaya Operasional", "liabilitas", 1),
        ("3101", "Saldo Awal", "ekuitas", 1),
        ("3201", "Dana Masuk Pusat", "ekuitas", 1),
        ("4101", "Penjualan TBS", "pendapatan", 1),
        ("5101", "Pembelian TBS", "beban", 1),
        ("5102", "Pembelian Buah Kebun", "beban", 1),
        ("6901", "Biaya Operasional Pusat", "beban", 1),
    ];
    for (code, name, typ, sys) in accounts {
        tx.execute(
            "INSERT OR IGNORE INTO accounts(code, name, type, is_system) VALUES (?1, ?2, ?3, ?4)",
            params![code, name, typ, sys],
        )
        .map_err(|e| e.to_string())?;
    }

    // Expense categories; each has its own ledger account (61xx).
    let cats: [&str; 10] = [
        "LODING",
        "BONGKAR",
        "UANG JALAN",
        "LANSIR",
        "RUMAH & PLN",
        "SEWA MOBIL",
        "BENSIN / BRI LINK",
        "LAIN-LAIN",
        "GAJI ADMIN",
        "BIAYA BULANAN LAIN",
    ];
    for (i, name) in cats.iter().enumerate() {
        let code = format!("61{:02}", i + 1);
        tx.execute(
            "INSERT OR IGNORE INTO accounts(code, name, type, is_system) VALUES (?1, ?2, 'beban', 1)",
            params![code, name],
        )
        .map_err(|e| e.to_string())?;
        let account_id: i64 = tx
            .query_row("SELECT id FROM accounts WHERE code = ?1", params![code], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT OR IGNORE INTO expense_categories(name, sort, active, account_id) VALUES (?1, ?2, 1, ?3)",
            params![name, (i + 1) as i64, account_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // Weighbridge units.
    let units: [(&str, &str, &str, i64); 4] = [
        ("KM6", "KM 6", "Timbangan KM Enam", 1),
        ("KPB", "KP. BONE", "Timbangan Kampung Bone", 2),
        ("SBC", "SAMBERA C", "Timbangan Sambera C", 3),
        ("DRD", "D. REDAN", "Timbangan Danau Redan", 4),
    ];
    for (code, name, loc, sort) in units {
        tx.execute(
            "INSERT OR IGNORE INTO units(code, name, location, sort, active) VALUES (?1, ?2, ?3, ?4, 1)",
            params![code, name, loc, sort],
        )
        .map_err(|e| e.to_string())?;
    }

    // Central cash positions.
    let pos: [&str; 5] = ["PABRIK GAS", "CV. AZKA", "KEBUN & EXA", "TIMBANGAN", "LAIN-LAIN"];
    for (i, name) in pos.iter().enumerate() {
        tx.execute(
            "INSERT OR IGNORE INTO cash_pos(name, sort, active) VALUES (?1, ?2, 1)",
            params![name, (i + 1) as i64],
        )
        .map_err(|e| e.to_string())?;
    }

    // Default daily columns per unit, following the May 2026 workbook.
    let mapping: [(&str, &[&str]); 4] = [
        ("KM6", &["LODING", "BONGKAR", "UANG JALAN", "LANSIR", "RUMAH & PLN", "LAIN-LAIN"]),
        ("KPB", &["LODING", "BONGKAR", "UANG JALAN", "LAIN-LAIN"]),
        ("SBC", &["LODING", "BONGKAR", "UANG JALAN", "LAIN-LAIN"]),
        ("DRD", &["LODING", "BONGKAR", "SEWA MOBIL", "BENSIN / BRI LINK", "LAIN-LAIN"]),
    ];
    for (ucode, names) in mapping {
        let unit_id: i64 = tx
            .query_row("SELECT id FROM units WHERE code = ?1", params![ucode], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        for (i, cname) in names.iter().enumerate() {
            let cat_id: i64 = tx
                .query_row("SELECT id FROM expense_categories WHERE name = ?1", params![cname], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT OR IGNORE INTO unit_categories(unit_id, category_id, sort) VALUES (?1, ?2, ?3)",
                params![unit_id, cat_id, (i + 1) as i64],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Default sales group: the combined recap sheet of the workbook.
    tx.execute(
        "INSERT OR IGNORE INTO sale_groups(name, sort) VALUES ('SBR C + KP. BONE', 1)",
        [],
    )
    .map_err(|e| e.to_string())?;
    let group_id: i64 = tx
        .query_row("SELECT id FROM sale_groups WHERE name = 'SBR C + KP. BONE'", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    for ucode in ["KPB", "SBC"] {
        let unit_id: i64 = tx
            .query_row("SELECT id FROM units WHERE code = ?1", params![ucode], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT OR IGNORE INTO group_units(group_id, unit_id) VALUES (?1, ?2)",
            params![group_id, unit_id],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("INSERT OR REPLACE INTO meta(key, value) VALUES ('seeded', '1')", [])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// ---------- small helpers ----------

pub fn meta_get(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get(0))
        .optional()
        .ok()
        .flatten()
}

pub fn meta_set(conn: &Connection, key: &str, value: &str) -> Res<()> {
    conn.execute(
        "INSERT INTO meta(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn account_id(conn: &Connection, code: &str) -> Res<i64> {
    conn.query_row("SELECT id FROM accounts WHERE code = ?1", params![code], |r| r.get(0))
        .map_err(|e| format!("Akun {code} tidak ditemukan: {e}"))
}

pub fn is_period_closed(conn: &Connection, period: &str) -> bool {
    conn.query_row("SELECT closed FROM periods WHERE period = ?1", params![period], |r| r.get::<_, i64>(0))
        .optional()
        .ok()
        .flatten()
        .unwrap_or(0)
        != 0
}

pub fn ensure_period_open(conn: &Connection, period: &str) -> Res<()> {
    if is_period_closed(conn, period) {
        Err(format!("Periode {} sudah ditutup. Buka kembali di menu Tutup Buku untuk mengubah data.", crate::util::period_label(period)))
    } else {
        Ok(())
    }
}
