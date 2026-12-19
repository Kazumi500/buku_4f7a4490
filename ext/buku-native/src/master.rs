//! Master data routes: company, units, sale groups, cash positions, partners, drivers,
//! employees, expense categories and bootstrap for the UI.

use crate::db::{self, Res};
use crate::reports;
use crate::util::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

fn exists(conn: &Connection, sql: &str, id: i64) -> bool {
    conn.query_row(sql, params![id], |_| Ok(())).optional().ok().flatten().is_some()
}

fn name_taken(conn: &Connection, table: &str, name: &str, except_id: i64) -> bool {
    let sql = format!("SELECT 1 FROM {table} WHERE name = ?1 COLLATE NOCASE AND id <> ?2");
    conn.query_row(&sql, params![name, except_id], |_| Ok(())).optional().ok().flatten().is_some()
}

pub fn dispatch(conn: &Connection, route: &str, b: &Value) -> Option<Res<Value>> {
    let r = match route {
        "/bootstrap" => bootstrap(conn),
        "/master/company" => company(conn, b),
        "/master/unit/save" => unit_save(conn, b),
        "/master/unit/delete" => unit_delete(conn, b),
        "/master/group/save" => group_save(conn, b),
        "/master/group/delete" => group_delete(conn, b),
        "/master/pos/save" => pos_save(conn, b),
        "/master/pos/delete" => pos_delete(conn, b),
        "/master/partner/save" => partner_save(conn, b),
        "/master/partner/delete" => partner_delete(conn, b),
        "/master/driver/save" => driver_save(conn, b),
        "/master/driver/delete" => driver_delete(conn, b),
        "/master/employee/save" => employee_save(conn, b),
        "/master/employee/delete" => employee_delete(conn, b),
        "/master/category/create" => category_create(conn, b),
        "/master/category/rename" => category_rename(conn, b),
        "/master/category/delete" => category_delete(conn, b),
        "/master/category/unit-set" => category_unit_set(conn, b),
        _ => return None,
    };
    Some(r)
}

fn bootstrap(conn: &Connection) -> Res<Value> {
    let mut units = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, code, name, location, sort, active FROM units ORDER BY sort, id").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| {
                Ok(json!({"id": r.get::<_, i64>(0)?, "code": r.get::<_, String>(1)?, "name": r.get::<_, String>(2)?, "location": r.get::<_, String>(3)?, "sort": r.get::<_, i64>(4)?, "active": r.get::<_, i64>(5)? != 0}))
            })
            .map_err(|e| e.to_string())?;
        for u in rs.flatten() {
            units.push(u);
        }
    }
    let groups = reports::list_groups(conn).into_iter().map(|g| json!({"id": g.id, "name": g.name, "unitIds": g.unit_ids})).collect::<Vec<_>>();
    let mut cash_pos = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, name, sort, active FROM cash_pos ORDER BY sort, id").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "sort": r.get::<_, i64>(2)?, "active": r.get::<_, i64>(3)? != 0})))
            .map_err(|e| e.to_string())?;
        for p in rs.flatten() {
            cash_pos.push(p);
        }
    }
    let mut categories = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, name, sort, active FROM expense_categories ORDER BY sort, id").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)))
            .map_err(|e| e.to_string())?;
        for (id, name, sort, active) in rs.flatten() {
            let mut unit_ids = Vec::new();
            if let Ok(mut s2) = conn.prepare("SELECT unit_id FROM unit_categories WHERE category_id = ?1 ORDER BY sort") {
                if let Ok(rs2) = s2.query_map(params![id], |r| r.get::<_, i64>(0)) {
                    unit_ids = rs2.flatten().collect();
                }
            }
            categories.push(json!({"id": id, "name": name, "sort": sort, "active": active != 0, "unitIds": unit_ids}));
        }
    }
    let mut partners = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, name, is_supplier, is_pembeli, is_kebun, note, active FROM partners ORDER BY name COLLATE NOCASE").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| {
                Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "isSupplier": r.get::<_, i64>(2)? != 0, "isPembeli": r.get::<_, i64>(3)? != 0, "isKebun": r.get::<_, i64>(4)? != 0, "note": r.get::<_, String>(5)?, "active": r.get::<_, i64>(6)? != 0}))
            })
            .map_err(|e| e.to_string())?;
        for p in rs.flatten() {
            partners.push(p);
        }
    }
    let mut drivers = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, name, note, active FROM drivers ORDER BY name COLLATE NOCASE").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "note": r.get::<_, String>(2)?, "active": r.get::<_, i64>(3)? != 0})))
            .map_err(|e| e.to_string())?;
        for d in rs.flatten() {
            drivers.push(d);
        }
    }
    let mut employees = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, name, position, category, base, allowance, rate, sort, active FROM employees ORDER BY sort, name COLLATE NOCASE").map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map([], |r| {
                Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "position": r.get::<_, String>(2)?, "category": r.get::<_, String>(3)?, "base": r.get::<_, i64>(4)?, "allowance": r.get::<_, i64>(5)?, "rate": r.get::<_, i64>(6)?, "sort": r.get::<_, i64>(7)?, "active": r.get::<_, i64>(8)? != 0}))
            })
            .map_err(|e| e.to_string())?;
        for e in rs.flatten() {
            employees.push(e);
        }
    }

    // Payroll category suggestions: fixed seeds plus whatever exists in employees or payroll.
    let mut payroll_categories: Vec<String> = ["TIMBANGAN", "SUPIR", "SUPIR KEBUN", "SUPI BU AJI", "NARI", "OPERATOR"].iter().map(|s| s.to_string()).collect();
    for sql in ["SELECT DISTINCT category FROM employees WHERE category <> ''", "SELECT DISTINCT category FROM payroll WHERE category <> ''"] {
        if let Ok(mut stmt) = conn.prepare(sql) {
            if let Ok(rs) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for c in rs.flatten() {
                    if !payroll_categories.iter().any(|x| x.eq_ignore_ascii_case(&c)) {
                        payroll_categories.push(c);
                    }
                }
            }
        }
    }
    let mut kas_sources: Vec<String> = ["Setoran Unit", "Modal Pemilik", "Pinjaman", "Lain-lain"].iter().map(|s| s.to_string()).collect();
    if let Ok(mut stmt) = conn.prepare("SELECT DISTINCT source FROM kas_entries WHERE kind = 'masuk' AND source <> ''") {
        if let Ok(rs) = stmt.query_map([], |r| r.get::<_, String>(0)) {
            for s in rs.flatten() {
                if !kas_sources.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
                    kas_sources.push(s);
                }
            }
        }
    }

    let today = today();
    let default_period = default_period(conn);
    Ok(json!({
        "companyName": db::meta_get(conn, "company_name").unwrap_or_else(|| "GAS JAYA".into()),
        "theme": db::meta_get(conn, "theme").unwrap_or_else(|| "light".into()),
        "today": today,
        "currentPeriod": period_of(&today),
        "defaultPeriod": default_period,
        "units": units,
        "groups": groups,
        "cashPos": cash_pos,
        "categories": categories,
        "partners": partners,
        "drivers": drivers,
        "employees": employees,
        "payrollCategories": payroll_categories,
        "kasSources": kas_sources,
    }))
}

/// Latest month that has any data, else the current month.
pub fn default_period(conn: &Connection) -> String {
    let mut periods: Vec<String> = Vec::new();
    for sql in [
        "SELECT DISTINCT substr(date,1,7) FROM daily_entries",
        "SELECT DISTINCT substr(date,1,7) FROM garden_entries",
        "SELECT DISTINCT substr(date,1,7) FROM sales",
        "SELECT DISTINCT substr(date,1,7) FROM kas_entries",
        "SELECT DISTINCT period FROM monthly_costs",
        "SELECT DISTINCT period FROM payroll",
        "SELECT DISTINCT period FROM opening_balances",
        "SELECT period FROM periods",
    ] {
        if let Ok(mut stmt) = conn.prepare(sql) {
            if let Ok(rs) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for p in rs.flatten() {
                    if valid_period(&p) {
                        periods.push(p);
                    }
                }
            }
        }
    }
    periods.into_iter().max().unwrap_or_else(|| period_of(&today()))
}

fn company(conn: &Connection, b: &Value) -> Res<Value> {
    let name = jtrim(b, "name");
    if name.is_empty() {
        return Err("Nama perusahaan wajib diisi.".into());
    }
    db::meta_set(conn, "company_name", &name)?;
    Ok(json!({"ok": true}))
}

fn unit_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let code = jtrim(b, "code").to_uppercase();
    let name = jtrim(b, "name");
    let location = jtrim(b, "location");
    let sort = ji64(b, "sort");
    let active = !b.get("active").map(|v| matches!(v, Value::Bool(false))).unwrap_or(false);
    if code.is_empty() || name.is_empty() {
        return Err("Kode dan nama unit wajib diisi.".into());
    }
    if let Some(other) = conn.query_row("SELECT id FROM units WHERE code = ?1 AND id <> ?2", params![code, id], |r| r.get::<_, i64>(0)).optional().map_err(|e| e.to_string())? {
        let n: String = conn.query_row("SELECT name FROM units WHERE id = ?1", params![other], |r| r.get(0)).unwrap_or_default();
        return Err(format!("Kode unit {code} sudah dipakai oleh {n}."));
    }
    if id > 0 {
        if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", id) {
            return Err("Unit tidak ditemukan.".into());
        }
        conn.execute(
            "UPDATE units SET code = ?1, name = ?2, location = ?3, sort = ?4, active = ?5 WHERE id = ?6",
            params![code, name, location, sort, active as i64, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        conn.execute(
            "INSERT INTO units(code, name, location, sort, active) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![code, name, location, sort, active as i64],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": conn.last_insert_rowid()}))
    }
}

fn unit_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Unit tidak ditemukan.")?;
    let used: i64 = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM daily_entries WHERE unit_id = ?1) + (SELECT COUNT(*) FROM garden_entries WHERE unit_id = ?1) + (SELECT COUNT(*) FROM monthly_costs WHERE unit_id = ?1) + (SELECT COUNT(*) FROM kas_entries WHERE unit_id = ?1) + (SELECT COUNT(*) FROM group_units WHERE unit_id = ?1) + (SELECT COUNT(*) FROM opening_balances WHERE kind = 'unit' AND ref_id = ?1) + (SELECT COUNT(*) FROM sales WHERE scope_type = 'unit' AND scope_id = ?1)",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if used > 0 {
        return Err("Unit sudah dipakai data. Nonaktifkan saja agar tidak muncul di pilihan.".into());
    }
    conn.execute("DELETE FROM units WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn group_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let name = jtrim(b, "name");
    if name.is_empty() {
        return Err("Nama grup wajib diisi.".into());
    }
    if name_taken(conn, "sale_groups", &name, id) {
        return Err(format!("Nama grup {name} sudah dipakai."));
    }
    let mut unit_ids: Vec<i64> = Vec::new();
    for v in jarr(b, "unitIds") {
        if let Some(uid) = v.as_i64() {
            if !unit_ids.contains(&uid) {
                unit_ids.push(uid);
            }
        }
    }
    if unit_ids.is_empty() {
        return Err("Pilih minimal satu unit untuk grup.".into());
    }
    for uid in &unit_ids {
        let name_u: Option<String> = conn.query_row("SELECT name FROM units WHERE id = ?1", params![uid], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(uname) = name_u else { return Err("Unit dalam grup tidak ditemukan.".into()) };
        if let Some(other) = conn.query_row("SELECT g.name FROM group_units gu JOIN sale_groups g ON g.id = gu.group_id WHERE gu.unit_id = ?1 AND gu.group_id <> ?2", params![uid, id], |r| r.get::<_, String>(0)).optional().map_err(|e| e.to_string())? {
            return Err(format!("Unit {uname} sudah tergabung di grup {other}."));
        }
        let unit_sales: i64 = conn.query_row("SELECT COUNT(*) FROM sales WHERE scope_type = 'unit' AND scope_id = ?1", params![uid], |r| r.get(0)).unwrap_or(0);
        if unit_sales > 0 {
            return Err(format!("Unit {uname} punya penjualan satuan. Hapus penjualan itu dulu bila unit mau masuk grup."));
        }
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let gid = if id > 0 {
        if !exists(&tx, "SELECT 1 FROM sale_groups WHERE id = ?1", id) {
            return Err("Grup tidak ditemukan.".into());
        }
        tx.execute("UPDATE sale_groups SET name = ?1 WHERE id = ?2", params![name, id]).map_err(|e| e.to_string())?;
        id
    } else {
        let sort: i64 = tx.query_row("SELECT COALESCE(MAX(sort), 0) + 1 FROM sale_groups", [], |r| r.get(0)).unwrap_or(1);
        tx.execute("INSERT INTO sale_groups(name, sort) VALUES (?1, ?2)", params![name, sort]).map_err(|e| e.to_string())?;
        tx.last_insert_rowid()
    };
    tx.execute("DELETE FROM group_units WHERE group_id = ?1", params![gid]).map_err(|e| e.to_string())?;
    for uid in &unit_ids {
        tx.execute("INSERT INTO group_units(group_id, unit_id) VALUES (?1, ?2)", params![gid, uid]).map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": gid}))
}

fn group_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Grup tidak ditemukan.")?;
    let sales: i64 = conn.query_row("SELECT COUNT(*) FROM sales WHERE scope_type = 'group' AND scope_id = ?1", params![id], |r| r.get(0)).unwrap_or(0);
    if sales > 0 {
        return Err("Grup sudah punya data penjualan. Hapus penjualannya dulu atau ubah isi grup.".into());
    }
    conn.execute("DELETE FROM sale_groups WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn pos_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let name = jtrim(b, "name");
    let sort = ji64(b, "sort");
    let active = !b.get("active").map(|v| matches!(v, Value::Bool(false))).unwrap_or(false);
    if name.is_empty() {
        return Err("Nama pos kas wajib diisi.".into());
    }
    if name_taken(conn, "cash_pos", &name, id) {
        return Err(format!("Pos kas {name} sudah ada."));
    }
    if id > 0 {
        if !exists(conn, "SELECT 1 FROM cash_pos WHERE id = ?1", id) {
            return Err("Pos kas tidak ditemukan.".into());
        }
        conn.execute("UPDATE cash_pos SET name = ?1, sort = ?2, active = ?3 WHERE id = ?4", params![name, sort, active as i64, id]).map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        conn.execute("INSERT INTO cash_pos(name, sort, active) VALUES (?1, ?2, ?3)", params![name, sort, active as i64]).map_err(|e| e.to_string())?;
        Ok(json!({"id": conn.last_insert_rowid()}))
    }
}

fn pos_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Pos kas tidak ditemukan.")?;
    let used: i64 = conn.query_row("SELECT COUNT(*) FROM kas_entries WHERE pos_id = ?1", params![id], |r| r.get(0)).unwrap_or(0);
    if used > 0 {
        return Err("Pos kas sudah dipakai transaksi. Nonaktifkan saja.".into());
    }
    conn.execute("DELETE FROM cash_pos WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn partner_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let name = jtrim(b, "name");
    let note = jtrim(b, "note");
    let is_supplier = jbool(b, "isSupplier");
    let is_pembeli = jbool(b, "isPembeli");
    let is_kebun = jbool(b, "isKebun");
    let active = !b.get("active").map(|v| matches!(v, Value::Bool(false))).unwrap_or(false);
    if name.is_empty() {
        return Err("Nama rekanan wajib diisi.".into());
    }
    if !is_supplier && !is_pembeli && !is_kebun {
        return Err("Pilih minimal satu peran rekanan.".into());
    }
    if name_taken(conn, "partners", &name, id) {
        return Err(format!("Rekanan {name} sudah ada."));
    }
    if id > 0 {
        if !exists(conn, "SELECT 1 FROM partners WHERE id = ?1", id) {
            return Err("Rekanan tidak ditemukan.".into());
        }
        conn.execute(
            "UPDATE partners SET name = ?1, is_supplier = ?2, is_pembeli = ?3, is_kebun = ?4, note = ?5, active = ?6 WHERE id = ?7",
            params![name, is_supplier as i64, is_pembeli as i64, is_kebun as i64, note, active as i64, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        conn.execute(
            "INSERT INTO partners(name, is_supplier, is_pembeli, is_kebun, note, active) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![name, is_supplier as i64, is_pembeli as i64, is_kebun as i64, note, active as i64],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": conn.last_insert_rowid()}))
    }
}

fn partner_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Rekanan tidak ditemukan.")?;
    let used: i64 = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM sales WHERE partner_id = ?1) + (SELECT COUNT(*) FROM garden_entries WHERE partner_id = ?1)",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if used > 0 {
        return Err("Rekanan sudah dipakai transaksi. Nonaktifkan saja.".into());
    }
    conn.execute("DELETE FROM partners WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn driver_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let name = jtrim(b, "name");
    let note = jtrim(b, "note");
    let active = !b.get("active").map(|v| matches!(v, Value::Bool(false))).unwrap_or(false);
    if name.is_empty() {
        return Err("Nama supir wajib diisi.".into());
    }
    if name_taken(conn, "drivers", &name, id) {
        return Err(format!("Supir {name} sudah ada."));
    }
    if id > 0 {
        if !exists(conn, "SELECT 1 FROM drivers WHERE id = ?1", id) {
            return Err("Supir tidak ditemukan.".into());
        }
        conn.execute("UPDATE drivers SET name = ?1, note = ?2, active = ?3 WHERE id = ?4", params![name, note, active as i64, id]).map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        conn.execute("INSERT INTO drivers(name, note, active) VALUES (?1, ?2, ?3)", params![name, note, active as i64]).map_err(|e| e.to_string())?;
        Ok(json!({"id": conn.last_insert_rowid()}))
    }
}

fn driver_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Supir tidak ditemukan.")?;
    let used: i64 = conn.query_row("SELECT COUNT(*) FROM sales WHERE driver_id = ?1", params![id], |r| r.get(0)).unwrap_or(0);
    if used > 0 {
        return Err("Supir sudah dipakai data penjualan. Nonaktifkan saja.".into());
    }
    conn.execute("DELETE FROM drivers WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn employee_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let name = jtrim(b, "name");
    let position = jtrim(b, "position");
    let category = jtrim(b, "category").to_uppercase();
    let base = ji64(b, "base").max(0);
    let allowance = ji64(b, "allowance").max(0);
    let rate = ji64(b, "rate").max(0);
    let sort = ji64(b, "sort");
    let active = !b.get("active").map(|v| matches!(v, Value::Bool(false))).unwrap_or(false);
    if name.is_empty() {
        return Err("Nama karyawan wajib diisi.".into());
    }
    if id > 0 {
        if !exists(conn, "SELECT 1 FROM employees WHERE id = ?1", id) {
            return Err("Karyawan tidak ditemukan.".into());
        }
        conn.execute(
            "UPDATE employees SET name = ?1, position = ?2, category = ?3, base = ?4, allowance = ?5, rate = ?6, sort = ?7, active = ?8 WHERE id = ?9",
            params![name, position, category, base, allowance, rate, sort, active as i64, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        let sort = if sort == 0 {
            conn.query_row("SELECT COALESCE(MAX(sort), 0) + 1 FROM employees", [], |r| r.get::<_, i64>(0)).unwrap_or(1)
        } else {
            sort
        };
        conn.execute(
            "INSERT INTO employees(name, position, category, base, allowance, rate, sort, active) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![name, position, category, base, allowance, rate, sort, active as i64],
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({"id": conn.last_insert_rowid()}))
    }
}

fn employee_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Karyawan tidak ditemukan.")?;
    conn.execute("DELETE FROM employees WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn next_category_account_code(conn: &Connection) -> String {
    let mut n = 1;
    loop {
        let code = format!("61{n:02}");
        let exists: Option<i64> = conn.query_row("SELECT id FROM accounts WHERE code = ?1", params![code], |r| r.get(0)).optional().ok().flatten();
        if exists.is_none() {
            return code;
        }
        n += 1;
    }
}

fn category_create(conn: &Connection, b: &Value) -> Res<Value> {
    let name = jtrim(b, "name").to_uppercase();
    if name.is_empty() {
        return Err("Nama kategori biaya wajib diisi.".into());
    }
    if name_taken(conn, "expense_categories", &name, 0) {
        return Err(format!("Kategori {name} sudah ada."));
    }
    let unit_ids: Vec<i64> = jarr(b, "unitIds").iter().filter_map(|v| v.as_i64()).collect();
    for uid in &unit_ids {
        if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", *uid) {
            return Err("Unit tidak ditemukan.".into());
        }
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let code = next_category_account_code(&tx);
    tx.execute("INSERT INTO accounts(code, name, type, is_system) VALUES (?1, ?2, 'beban', 1)", params![code, name]).map_err(|e| e.to_string())?;
    let account_id = tx.last_insert_rowid();
    let sort: i64 = tx.query_row("SELECT COALESCE(MAX(sort), 0) + 1 FROM expense_categories", [], |r| r.get(0)).unwrap_or(1);
    tx.execute("INSERT INTO expense_categories(name, sort, active, account_id) VALUES (?1, ?2, 1, ?3)", params![name, sort, account_id]).map_err(|e| e.to_string())?;
    let cat_id = tx.last_insert_rowid();
    for uid in &unit_ids {
        let next: i64 = tx.query_row("SELECT COALESCE(MAX(sort), 0) + 1 FROM unit_categories WHERE unit_id = ?1", params![uid], |r| r.get(0)).unwrap_or(1);
        tx.execute("INSERT OR IGNORE INTO unit_categories(unit_id, category_id, sort) VALUES (?1, ?2, ?3)", params![uid, cat_id, next]).map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": cat_id}))
}

fn category_rename(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Kategori tidak ditemukan.")?;
    let name = jtrim(b, "name").to_uppercase();
    if name.is_empty() {
        return Err("Nama kategori wajib diisi.".into());
    }
    if name_taken(conn, "expense_categories", &name, id) {
        return Err(format!("Kategori {name} sudah ada."));
    }
    let account_id: i64 = conn.query_row("SELECT account_id FROM expense_categories WHERE id = ?1", params![id], |r| r.get(0)).map_err(|_| "Kategori tidak ditemukan.".to_string())?;
    conn.execute("UPDATE expense_categories SET name = ?1 WHERE id = ?2", params![name, id]).map_err(|e| e.to_string())?;
    conn.execute("UPDATE accounts SET name = ?1 WHERE id = ?2", params![name, account_id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn category_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Kategori tidak ditemukan.")?;
    let used: i64 = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM daily_expenses WHERE category_id = ?1) + (SELECT COUNT(*) FROM monthly_costs WHERE category_id = ?1)",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if used > 0 {
        return Err("Kategori sudah dipakai transaksi. Nonaktifkan dengan melepasnya dari semua unit bila perlu.".into());
    }
    let account_id: Option<i64> = conn.query_row("SELECT account_id FROM expense_categories WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM unit_categories WHERE category_id = ?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM expense_categories WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    if let Some(acc) = account_id {
        let lines: i64 = tx.query_row("SELECT COUNT(*) FROM journal_lines WHERE account_id = ?1", params![acc], |r| r.get(0)).unwrap_or(0);
        if lines == 0 {
            let _ = tx.execute("DELETE FROM accounts WHERE id = ?1 AND is_system = 1", params![acc]);
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

fn category_unit_set(conn: &Connection, b: &Value) -> Res<Value> {
    let unit_id = jopt_i64(b, "unitId").ok_or("Unit tidak ditemukan.")?;
    if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", unit_id) {
        return Err("Unit tidak ditemukan.".into());
    }
    let mut cat_ids: Vec<i64> = Vec::new();
    for v in jarr(b, "categoryIds") {
        if let Some(id) = v.as_i64() {
            if !cat_ids.contains(&id) {
                let ok: bool = exists(conn, "SELECT 1 FROM expense_categories WHERE id = ?1", id);
                if !ok {
                    return Err("Kategori tidak ditemukan.".into());
                }
                cat_ids.push(id);
            }
        }
    }
    // Categories dropped from this unit must not have data in this unit.
    let current: Vec<i64> = {
        let mut stmt = conn.prepare("SELECT category_id FROM unit_categories WHERE unit_id = ?1").map_err(|e| e.to_string())?;
        let rs = stmt.query_map(params![unit_id], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string())?;
        rs.flatten().collect()
    };
    for old in current {
        if !cat_ids.contains(&old) {
            let used: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM daily_expenses e JOIN daily_entries d ON d.id = e.daily_id WHERE d.unit_id = ?1 AND e.category_id = ?2",
                    params![unit_id, old],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if used > 0 {
                let name: String = conn.query_row("SELECT name FROM expense_categories WHERE id = ?1", params![old], |r| r.get(0)).unwrap_or_default();
                return Err(format!("Kategori {name} sudah dipakai data unit ini sehingga tidak bisa dilepas."));
            }
        }
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM unit_categories WHERE unit_id = ?1", params![unit_id]).map_err(|e| e.to_string())?;
    for (i, cid) in cat_ids.iter().enumerate() {
        tx.execute("INSERT INTO unit_categories(unit_id, category_id, sort) VALUES (?1, ?2, ?3)", params![unit_id, cid, (i + 1) as i64]).map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}
