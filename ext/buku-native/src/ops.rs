//! Write routes for operational records. Every save rewrites the matching
//! automatic journal entry so the hidden ledger stays in step.

use crate::db::{Res, ensure_period_open, is_period_closed};
use crate::ledger;
use crate::reports;
use crate::util::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

fn exists(conn: &Connection, sql: &str, id: i64) -> bool {
    conn.query_row(sql, params![id], |_| Ok(())).optional().ok().flatten().is_some()
}

fn check_date(date: &str) -> Res<()> {
    if valid_date(date) { Ok(()) } else { Err("Tanggal tidak valid (format dd/mm/yyyy).".into()) }
}

pub fn dispatch(conn: &Connection, route: &str, b: &Value) -> Option<Res<Value>> {
    let r = match route {
        // Unit cashbook
        "/daily/sheet" => daily_sheet(conn, b),
        "/daily/save" => daily_save(conn, b),
        "/daily/delete" => daily_delete(conn, b),
        // Garden fruit (buah kebun)
        "/garden/list" => garden_list(conn, b),
        "/garden/save" => garden_save(conn, b),
        "/garden/delete" => garden_delete(conn, b),
        // Sales (SPB recap)
        "/sales/list" => sales_list(conn, b),
        "/sales/save" => sales_save(conn, b),
        "/sales/delete" => sales_delete(conn, b),
        // Monthly unit costs
        "/monthly/list" => monthly_list(conn, b),
        "/monthly/save" => monthly_save(conn, b),
        "/monthly/delete" => monthly_delete(conn, b),
        // Central cash
        "/kas/sheet" => kas_sheet(conn, b),
        "/kas/save" => kas_save(conn, b),
        "/kas/delete" => kas_delete(conn, b),
        // Payroll
        "/payroll/sheet" => payroll_sheet(conn, b),
        "/payroll/save" => payroll_save(conn, b),
        "/payroll/delete" => payroll_delete(conn, b),
        // Opening balances
        "/opening/list" => opening_list(conn, b),
        "/opening/save" => opening_save(conn, b),
        // Reports and period control
        "/dashboard" => {
            let period = norm_period(&jstr(b, "period"));
            reports::dashboard(conn, &period).map(|d| serde_json::to_value(d).unwrap_or(Value::Null))
        }
        "/reports/scopes" => {
            let period = norm_period(&jstr(b, "period"));
            reports::scope_rows(conn, &period).map(|r| json!({"rows": r, "closed": is_period_closed(conn, &period)}))
        }
        "/periods/list" => periods_list(conn),
        "/period/close" => period_set(conn, b, true),
        "/period/reopen" => period_set(conn, b, false),
        "/ledger/summary" => ledger_summary(conn, b),
        _ => return None,
    };
    Some(r)
}

// ---------------- Daily cashbook ----------------

fn daily_sheet(conn: &Connection, b: &Value) -> Res<Value> {
    let unit_id = jopt_i64(b, "unitId").ok_or("Unit belum dipilih.")?;
    let period = norm_period(&jstr(b, "period"));
    let sheet = reports::unit_sheet(conn, unit_id, &period)?;
    serde_json::to_value(sheet).map_err(|e| e.to_string())
}

fn daily_save(conn: &Connection, b: &Value) -> Res<Value> {
    let unit_id = jopt_i64(b, "unitId").ok_or("Unit belum dipilih.")?;
    if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", unit_id) {
        return Err("Unit tidak ditemukan.".into());
    }
    let date = jtrim(b, "date");
    check_date(&date)?;
    ensure_period_open(conn, &period_of(&date))?;

    let kg = jf64(b, "kg");
    let price = jf64(b, "price");
    let uang_masuk = ji64(b, "uangMasuk");
    let note = jtrim(b, "note");
    if kg < 0.0 || price < 0.0 {
        return Err("Berat dan harga tidak boleh negatif.".into());
    }
    if uang_masuk < 0 {
        return Err("Uang masuk tidak boleh negatif.".into());
    }
    let purchase = round_i(kg * price);

    let mut expenses: Vec<(i64, i64)> = Vec::new();
    for e in jarr(b, "expenses") {
        let cid = ji64(e, "categoryId");
        let amount = ji64(e, "amount");
        if amount < 0 {
            return Err("Nilai biaya tidak boleh negatif.".into());
        }
        if cid <= 0 {
            continue;
        }
        if amount == 0 {
            continue;
        }
        let ok: Option<i64> = conn
            .query_row(
                "SELECT category_id FROM unit_categories WHERE unit_id = ?1 AND category_id = ?2",
                params![unit_id, cid],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if ok.is_none() {
            let name: String = conn.query_row("SELECT name FROM expense_categories WHERE id = ?1", params![cid], |r| r.get(0)).unwrap_or_default();
            return Err(format!("Kategori {name} tidak aktif untuk unit ini. Atur di Master Data."));
        }
        if let Some(slot) = expenses.iter_mut().find(|(c, _)| *c == cid) {
            slot.1 += amount;
        } else {
            expenses.push((cid, amount));
        }
    }
    if kg == 0.0 && uang_masuk == 0 && expenses.is_empty() && purchase == 0 {
        return Err("Isi minimal satu angka transaksi.".into());
    }

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let existing: Option<i64> = tx
        .query_row("SELECT id FROM daily_entries WHERE unit_id = ?1 AND date = ?2", params![unit_id, date], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    let id = if let Some(id) = existing {
        tx.execute(
            "UPDATE daily_entries SET kg = ?1, price = ?2, purchase = ?3, uang_masuk = ?4, note = ?5 WHERE id = ?6",
            params![kg, price, purchase, uang_masuk, note, id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM daily_expenses WHERE daily_id = ?1", params![id]).map_err(|e| e.to_string())?;
        id
    } else {
        tx.execute(
            "INSERT INTO daily_entries(unit_id, date, kg, price, purchase, uang_masuk, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![unit_id, date, kg, price, purchase, uang_masuk, note, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        tx.last_insert_rowid()
    };
    for (cid, amount) in &expenses {
        tx.execute(
            "INSERT INTO daily_expenses(daily_id, category_id, amount) VALUES (?1, ?2, ?3)",
            params![id, cid, amount],
        )
        .map_err(|e| e.to_string())?;
    }
    ledger::repost_daily(&tx, id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": id}))
}

fn daily_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Transaksi tidak ditemukan.")?;
    let row: Option<(String, String)> = conn
        .query_row("SELECT date, note FROM daily_entries WHERE id = ?1", params![id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((date, _)) = row else {
        return Ok(json!({"ok": true}));
    };
    ensure_period_open(conn, &period_of(&date))?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM daily_entries WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    ledger::remove_journal(&tx, "daily", id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Garden fruit ----------------

fn garden_list(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    let unit_id = jopt_i64(b, "unitId").unwrap_or(0);
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.unit_id, u.name, g.date, COALESCE(g.partner_id, 0), COALESCE(p.name, ''), g.collector, g.tonnage, g.price, g.gross, g.lansir_rate, g.lansir, g.net, g.note FROM garden_entries g JOIN units u ON u.id = g.unit_id LEFT JOIN partners p ON p.id = g.partner_id WHERE substr(g.date, 1, 7) = ?1 AND (?2 = 0 OR g.unit_id = ?2) ORDER BY g.date, g.id",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period, unit_id], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "unitId": r.get::<_, i64>(1)?, "unitName": r.get::<_, String>(2)?,
                "date": r.get::<_, String>(3)?, "partnerId": r.get::<_, i64>(4)?, "partnerName": r.get::<_, String>(5)?,
                "collector": r.get::<_, String>(6)?, "tonnage": r.get::<_, f64>(7)?, "price": r.get::<_, f64>(8)?,
                "gross": r.get::<_, i64>(9)?, "lansirRate": r.get::<_, f64>(10)?, "lansir": r.get::<_, i64>(11)?,
                "net": r.get::<_, i64>(12)?, "note": r.get::<_, String>(13)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    let total_tonnage: f64 = rows.iter().filter_map(|r| r.get("tonnage").and_then(|v| v.as_f64())).sum();
    let total_gross: i64 = rows.iter().filter_map(|r| r.get("gross").and_then(|v| v.as_i64())).sum();
    let total_lansir: i64 = rows.iter().filter_map(|r| r.get("lansir").and_then(|v| v.as_i64())).sum();
    let total_net: i64 = rows.iter().filter_map(|r| r.get("net").and_then(|v| v.as_i64())).sum();
    Ok(json!({
        "period": period, "rows": rows, "totalTonnage": total_tonnage, "totalGross": total_gross,
        "totalLansir": total_lansir, "totalNet": total_net, "closed": is_period_closed(conn, &period),
    }))
}

fn garden_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let unit_id = jopt_i64(b, "unitId").ok_or("Unit belum dipilih.")?;
    if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", unit_id) {
        return Err("Unit tidak ditemukan.".into());
    }
    let date = jtrim(b, "date");
    check_date(&date)?;
    ensure_period_open(conn, &period_of(&date))?;
    let partner_id = jopt_i64(b, "partnerId").filter(|v| *v > 0);
    if let Some(pid) = partner_id {
        if !exists(conn, "SELECT 1 FROM partners WHERE id = ?1", pid) {
            return Err("Kebun/rekanan tidak ditemukan.".into());
        }
    }
    let collector = jtrim(b, "collector");
    let tonnage = jf64(b, "tonnage");
    let price = jf64(b, "price");
    let lansir_rate = jf64(b, "lansirRate");
    let note = jtrim(b, "note");
    if tonnage <= 0.0 {
        return Err("Tonase buah kebun harus lebih dari nol.".into());
    }
    if price < 0.0 || lansir_rate < 0.0 {
        return Err("Harga dan lansir tidak boleh negatif.".into());
    }
    let gross = round_i(tonnage * price);
    let lansir = round_i(tonnage * lansir_rate);
    let net = gross - lansir;
    if id > 0 {
        let old_date: Option<String> = conn.query_row("SELECT date FROM garden_entries WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(old_date) = old_date else { return Err("Data buah kebun tidak ditemukan.".into()) };
        ensure_period_open(conn, &period_of(&old_date))?;
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE garden_entries SET unit_id = ?1, date = ?2, partner_id = ?3, collector = ?4, tonnage = ?5, price = ?6, gross = ?7, lansir_rate = ?8, lansir = ?9, net = ?10, note = ?11 WHERE id = ?12",
            params![unit_id, date, partner_id, collector, tonnage, price, gross, lansir_rate, lansir, net, note, id],
        )
        .map_err(|e| e.to_string())?;
        ledger::repost_garden(&tx, id)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO garden_entries(unit_id, date, partner_id, collector, tonnage, price, gross, lansir_rate, lansir, net, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![unit_id, date, partner_id, collector, tonnage, price, gross, lansir_rate, lansir, net, note, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        let new_id = tx.last_insert_rowid();
        ledger::repost_garden(&tx, new_id)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({"id": new_id}))
    }
}

fn garden_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Data buah kebun tidak ditemukan.")?;
    let date: Option<String> = conn.query_row("SELECT date FROM garden_entries WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(date) = date else { return Ok(json!({"ok": true})) };
    ensure_period_open(conn, &period_of(&date))?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM garden_entries WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    ledger::remove_journal(&tx, "garden", id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Sales ----------------

pub fn scope_name(conn: &Connection, scope_type: &str, scope_id: i64) -> String {
    match scope_type {
        "group" => conn.query_row("SELECT name FROM sale_groups WHERE id = ?1", params![scope_id], |r| r.get::<_, String>(0)).unwrap_or_default(),
        _ => conn.query_row("SELECT name FROM units WHERE id = ?1", params![scope_id], |r| r.get::<_, String>(0)).unwrap_or_default(),
    }
}

/// A unit that belongs to a sales group may only be sold through the group.
pub fn check_sale_scope(conn: &Connection, scope_type: &str, scope_id: i64) -> Res<Vec<i64>> {
    if scope_type == "group" {
        let (_, ids) = reports::scope_units(conn, "group", scope_id)?;
        if ids.is_empty() {
            return Err("Grup penjualan belum berisi unit.".into());
        }
        return Ok(ids);
    }
    if scope_type != "unit" {
        return Err("Jenis lingkup penjualan tidak dikenal.".into());
    }
    let (name, ids) = reports::scope_units(conn, "unit", scope_id)?;
    let group: Option<String> = conn
        .query_row("SELECT g.name FROM group_units gu JOIN sale_groups g ON g.id = gu.group_id WHERE gu.unit_id = ?1", params![scope_id], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(g) = group {
        return Err(format!("Unit {name} tergabung dalam grup {g}. Catat penjualannya lewat grup agar tidak terhitung dua kali."));
    }
    Ok(ids)
}

fn sales_list(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    let scope_type = jtrim(b, "scopeType");
    let scope_id = jopt_i64(b, "scopeId").unwrap_or(0);
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.date, s.scope_type, s.scope_id, s.kg, s.price, s.amount, COALESCE(d.name, ''), COALESCE(p.name, ''), s.loding_ram, s.note FROM sales s LEFT JOIN drivers d ON d.id = s.driver_id LEFT JOIN partners p ON p.id = s.partner_id WHERE substr(s.date, 1, 7) = ?1 AND (?2 = '' OR s.scope_type = ?2) AND (?3 = 0 OR s.scope_id = ?3) ORDER BY s.date, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period, scope_type, scope_id], |r| {
            let st: String = r.get(2)?;
            let sid: i64 = r.get(3)?;
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "date": r.get::<_, String>(1)?, "scopeType": st, "scopeId": sid, "scopeName": "",
                "kg": r.get::<_, f64>(4)?, "price": r.get::<_, f64>(5)?, "amount": r.get::<_, i64>(6)?,
                "driverName": r.get::<_, String>(7)?, "partnerName": r.get::<_, String>(8)?, "lodingRam": r.get::<_, String>(9)?, "note": r.get::<_, String>(10)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    for mut row in rs.flatten() {
        let st = row.get("scopeType").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let sid = row.get("scopeId").and_then(|v| v.as_i64()).unwrap_or(0);
        row["scopeName"] = json!(scope_name(conn, &st, sid));
        rows.push(row);
    }
    let total_kg: f64 = rows.iter().filter_map(|r| r.get("kg").and_then(|v| v.as_f64())).sum();
    let total_amount: i64 = rows.iter().filter_map(|r| r.get("amount").and_then(|v| v.as_i64())).sum();
    Ok(json!({"period": period, "rows": rows, "totalKg": total_kg, "totalAmount": total_amount, "closed": is_period_closed(conn, &period)}))
}

fn sales_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let scope_type = jtrim(b, "scopeType");
    let scope_id = jopt_i64(b, "scopeId").ok_or("Pilih unit atau grup penjualan.")?;
    check_sale_scope(conn, &scope_type, scope_id)?;
    let date = jtrim(b, "date");
    check_date(&date)?;
    ensure_period_open(conn, &period_of(&date))?;
    let driver_id = jopt_i64(b, "driverId").filter(|v| *v > 0);
    if let Some(d) = driver_id {
        if !exists(conn, "SELECT 1 FROM drivers WHERE id = ?1", d) {
            return Err("Supir tidak ditemukan.".into());
        }
    }
    let partner_id = jopt_i64(b, "partnerId").filter(|v| *v > 0);
    if let Some(p) = partner_id {
        if !exists(conn, "SELECT 1 FROM partners WHERE id = ?1", p) {
            return Err("Pembeli tidak ditemukan.".into());
        }
    }
    let kg = jf64(b, "kg");
    let price = jf64(b, "price");
    let loding_ram = jtrim(b, "lodingRam");
    let note = jtrim(b, "note");
    if kg <= 0.0 {
        return Err("Berat TBS (kg) harus lebih dari nol.".into());
    }
    if price < 0.0 {
        return Err("Harga tidak boleh negatif.".into());
    }
    if loding_ram.is_empty() {
        return Err("Asal muat (loding ram) wajib diisi, misalnya SBR C atau KP.BONE, SBR C.".into());
    }
    let amount = round_i(kg * price);
    if id > 0 {
        let old_date: Option<String> = conn.query_row("SELECT date FROM sales WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(old_date) = old_date else { return Err("Penjualan tidak ditemukan.".into()) };
        ensure_period_open(conn, &period_of(&old_date))?;
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE sales SET date = ?1, scope_type = ?2, scope_id = ?3, driver_id = ?4, partner_id = ?5, kg = ?6, price = ?7, amount = ?8, loding_ram = ?9, note = ?10 WHERE id = ?11",
            params![date, scope_type, scope_id, driver_id, partner_id, kg, price, amount, loding_ram, note, id],
        )
        .map_err(|e| e.to_string())?;
        ledger::repost_sale(&tx, id)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({"id": id}))
    } else {
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO sales(date, scope_type, scope_id, driver_id, partner_id, kg, price, amount, loding_ram, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![date, scope_type, scope_id, driver_id, partner_id, kg, price, amount, loding_ram, note, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        let new_id = tx.last_insert_rowid();
        ledger::repost_sale(&tx, new_id)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({"id": new_id}))
    }
}

fn sales_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Penjualan tidak ditemukan.")?;
    let date: Option<String> = conn.query_row("SELECT date FROM sales WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(date) = date else { return Ok(json!({"ok": true})) };
    ensure_period_open(conn, &period_of(&date))?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM sales WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    ledger::remove_journal(&tx, "sale", id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Monthly unit costs ----------------

fn monthly_list(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.period, m.unit_id, u.name, m.category_id, c.name, m.name, m.amount, m.note FROM monthly_costs m JOIN units u ON u.id = m.unit_id JOIN expense_categories c ON c.id = m.category_id WHERE m.period = ?1 ORDER BY u.sort, m.id",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "period": r.get::<_, String>(1)?, "unitId": r.get::<_, i64>(2)?, "unitName": r.get::<_, String>(3)?,
                "categoryId": r.get::<_, i64>(4)?, "categoryName": r.get::<_, String>(5)?, "name": r.get::<_, String>(6)?,
                "amount": r.get::<_, i64>(7)?, "note": r.get::<_, String>(8)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    let total: i64 = rows.iter().filter_map(|r| r.get("amount").and_then(|v| v.as_i64())).sum();
    Ok(json!({"period": period, "rows": rows, "total": total, "closed": is_period_closed(conn, &period)}))
}

fn monthly_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let period = jstr(b, "period");
    if !valid_period(&period) {
        return Err("Periode biaya bulanan tidak valid.".into());
    }
    ensure_period_open(conn, &period)?;
    let unit_id = jopt_i64(b, "unitId").ok_or("Unit belum dipilih.")?;
    if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", unit_id) {
        return Err("Unit tidak ditemukan.".into());
    }
    let category_id = jopt_i64(b, "categoryId").ok_or("Kategori biaya belum dipilih.")?;
    if !exists(conn, "SELECT 1 FROM expense_categories WHERE id = ?1", category_id) {
        return Err("Kategori biaya tidak ditemukan.".into());
    }
    let name = jtrim(b, "name");
    let amount = ji64(b, "amount");
    let note = jtrim(b, "note");
    if amount <= 0 {
        return Err("Nilai biaya bulanan harus lebih dari nol.".into());
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let new_id = if id > 0 {
        let old_period: Option<String> = tx.query_row("SELECT period FROM monthly_costs WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(old_period) = old_period else { return Err("Biaya bulanan tidak ditemukan.".into()) };
        ensure_period_open(&tx, &old_period)?;
        tx.execute(
            "UPDATE monthly_costs SET period = ?1, unit_id = ?2, category_id = ?3, name = ?4, amount = ?5, note = ?6 WHERE id = ?7",
            params![period, unit_id, category_id, name, amount, note, id],
        )
        .map_err(|e| e.to_string())?;
        id
    } else {
        tx.execute(
            "INSERT INTO monthly_costs(period, unit_id, category_id, name, amount, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![period, unit_id, category_id, name, amount, note, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        tx.last_insert_rowid()
    };
    ledger::repost_monthly(&tx, new_id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": new_id}))
}

fn monthly_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Biaya bulanan tidak ditemukan.")?;
    let period: Option<String> = conn.query_row("SELECT period FROM monthly_costs WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(period) = period else { return Ok(json!({"ok": true})) };
    ensure_period_open(conn, &period)?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM monthly_costs WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    ledger::remove_journal(&tx, "monthly", id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Central cash ----------------

fn kas_sheet(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    serde_json::to_value(reports::kas_sheet(conn, &period)?).map_err(|e| e.to_string())
}

fn kas_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let date = jtrim(b, "date");
    check_date(&date)?;
    ensure_period_open(conn, &period_of(&date))?;
    let kind = jtrim(b, "kind").to_lowercase();
    if kind != "masuk" && kind != "keluar" {
        return Err("Jenis kas harus masuk atau keluar.".into());
    }
    let person = jtrim(b, "person");
    let description = jtrim(b, "description");
    let amount = ji64(b, "amount");
    let pos_id = jopt_i64(b, "posId").ok_or("Pos kas belum dipilih.")?;
    if !exists(conn, "SELECT 1 FROM cash_pos WHERE id = ?1", pos_id) {
        return Err("Pos kas tidak ditemukan.".into());
    }
    let mut source = jtrim(b, "source");
    let unit_id = jopt_i64(b, "unitId").filter(|v| *v > 0);
    if let Some(uid) = unit_id {
        if !exists(conn, "SELECT 1 FROM units WHERE id = ?1", uid) {
            return Err("Unit sumber tidak ditemukan.".into());
        }
    }
    if description.is_empty() {
        return Err("Keterangan transaksi kas wajib diisi.".into());
    }
    if amount <= 0 {
        return Err("Nilai kas harus lebih dari nol.".into());
    }
    if kind == "masuk" {
        if source.is_empty() {
            return Err("Sumber dana masuk wajib diisi.".into());
        }
    } else {
        source.clear();
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let new_id = if id > 0 {
        let old_date: Option<String> = tx.query_row("SELECT date FROM kas_entries WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(old_date) = old_date else { return Err("Transaksi kas tidak ditemukan.".into()) };
        ensure_period_open(&tx, &period_of(&old_date))?;
        tx.execute(
            "UPDATE kas_entries SET date = ?1, person = ?2, description = ?3, kind = ?4, amount = ?5, pos_id = ?6, source = ?7, unit_id = ?8 WHERE id = ?9",
            params![date, person, description, kind, amount, pos_id, source, unit_id, id],
        )
        .map_err(|e| e.to_string())?;
        id
    } else {
        tx.execute(
            "INSERT INTO kas_entries(date, person, description, kind, amount, pos_id, source, unit_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![date, person, description, kind, amount, pos_id, source, unit_id, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        tx.last_insert_rowid()
    };
    ledger::repost_kas(&tx, new_id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": new_id}))
}

fn kas_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Transaksi kas tidak ditemukan.")?;
    let date: Option<String> = conn.query_row("SELECT date FROM kas_entries WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(date) = date else { return Ok(json!({"ok": true})) };
    ensure_period_open(conn, &period_of(&date))?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM kas_entries WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    ledger::remove_journal(&tx, "kas", id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Payroll ----------------

fn payroll_sheet(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare("SELECT id, period, COALESCE(employee_id, 0), name, position, category, base, allowance, hours, rate, gross, panjar, net, note FROM payroll WHERE period = ?1 ORDER BY id")
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "period": r.get::<_, String>(1)?, "employeeId": r.get::<_, i64>(2)?, "name": r.get::<_, String>(3)?,
                "position": r.get::<_, String>(4)?, "category": r.get::<_, String>(5)?, "base": r.get::<_, i64>(6)?, "allowance": r.get::<_, i64>(7)?,
                "hours": r.get::<_, f64>(8)?, "rate": r.get::<_, i64>(9)?, "gross": r.get::<_, i64>(10)?, "panjar": r.get::<_, i64>(11)?,
                "net": r.get::<_, i64>(12)?, "note": r.get::<_, String>(13)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    // Summary by category, preserving first appearance order.
    let mut cats: Vec<(String, i64, i64, i64, i64)> = Vec::new();
    for r in &rows {
        let cat = r.get("category").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let gross = r.get("gross").and_then(|v| v.as_i64()).unwrap_or(0);
        let panjar = r.get("panjar").and_then(|v| v.as_i64()).unwrap_or(0);
        let net = r.get("net").and_then(|v| v.as_i64()).unwrap_or(0);
        let cat = if cat.is_empty() { "(tanpa kategori)".to_string() } else { cat };
        if let Some(slot) = cats.iter_mut().find(|c| c.0 == cat) {
            slot.1 += 1;
            slot.2 += gross;
            slot.3 += panjar;
            slot.4 += net;
        } else {
            cats.push((cat, 1, gross, panjar, net));
        }
    }
    let summary: Vec<Value> = cats
        .into_iter()
        .map(|(name, count, gross, panjar, net)| json!({"name": name, "count": count, "gross": gross, "panjar": panjar, "net": net}))
        .collect();
    let total_gross: i64 = rows.iter().filter_map(|r| r.get("gross").and_then(|v| v.as_i64())).sum();
    let total_panjar: i64 = rows.iter().filter_map(|r| r.get("panjar").and_then(|v| v.as_i64())).sum();
    let total_net: i64 = rows.iter().filter_map(|r| r.get("net").and_then(|v| v.as_i64())).sum();
    Ok(json!({
        "period": period, "rows": rows, "summary": summary, "totalGross": total_gross,
        "totalPanjar": total_panjar, "totalNet": total_net, "closed": is_period_closed(conn, &period),
    }))
}

fn payroll_save(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").unwrap_or(0);
    let period = jstr(b, "period");
    if !valid_period(&period) {
        return Err("Periode gaji tidak valid.".into());
    }
    ensure_period_open(conn, &period)?;
    let employee_id = jopt_i64(b, "employeeId").filter(|v| *v > 0);
    if let Some(eid) = employee_id {
        if !exists(conn, "SELECT 1 FROM employees WHERE id = ?1", eid) {
            return Err("Karyawan tidak ditemukan.".into());
        }
    }
    let name = jtrim(b, "name");
    let position = jtrim(b, "position");
    let category = jtrim(b, "category").to_uppercase();
    let base = ji64(b, "base");
    let allowance = ji64(b, "allowance");
    let hours = jf64(b, "hours");
    let rate = ji64(b, "rate");
    let panjar = ji64(b, "panjar");
    let note = jtrim(b, "note");
    if name.is_empty() {
        return Err("Nama karyawan wajib diisi.".into());
    }
    if category.is_empty() {
        return Err("Kategori gaji wajib dipilih.".into());
    }
    if base < 0 || allowance < 0 || hours < 0.0 || rate < 0 || panjar < 0 {
        return Err("Nilai gaji tidak boleh negatif.".into());
    }
    let gross = base + allowance + round_i(hours * rate as f64);
    let net = gross - panjar;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let new_id = if id > 0 {
        let old_period: Option<String> = tx.query_row("SELECT period FROM payroll WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(old_period) = old_period else { return Err("Data gaji tidak ditemukan.".into()) };
        ensure_period_open(&tx, &old_period)?;
        tx.execute(
            "UPDATE payroll SET period = ?1, employee_id = ?2, name = ?3, position = ?4, category = ?5, base = ?6, allowance = ?7, hours = ?8, rate = ?9, gross = ?10, panjar = ?11, net = ?12, note = ?13 WHERE id = ?14",
            params![period, employee_id, name, position, category, base, allowance, hours, rate, gross, panjar, net, note, id],
        )
        .map_err(|e| e.to_string())?;
        id
    } else {
        tx.execute(
            "INSERT INTO payroll(period, employee_id, name, position, category, base, allowance, hours, rate, gross, panjar, net, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![period, employee_id, name, position, category, base, allowance, hours, rate, gross, panjar, net, note, timestamp()],
        )
        .map_err(|e| e.to_string())?;
        tx.last_insert_rowid()
    };
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": new_id}))
}

fn payroll_delete(conn: &Connection, b: &Value) -> Res<Value> {
    let id = jopt_i64(b, "id").ok_or("Data gaji tidak ditemukan.")?;
    let period: Option<String> = conn.query_row("SELECT period FROM payroll WHERE id = ?1", params![id], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(period) = period else { return Ok(json!({"ok": true})) };
    ensure_period_open(conn, &period)?;
    conn.execute("DELETE FROM payroll WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true}))
}

// ---------------- Opening balances ----------------

fn opening_list(conn: &Connection, _b: &Value) -> Res<Value> {
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare("SELECT id, kind, ref_id, period, amount FROM opening_balances ORDER BY kind, ref_id")
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map([], |r| {
            let kind: String = r.get(1)?;
            let ref_id: i64 = r.get(2)?;
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "kind": kind, "refId": ref_id, "period": r.get::<_, String>(3)?, "amount": r.get::<_, i64>(4)?,
                "name": if kind == "cash" { "Kas Pusat".to_string() } else { String::new() },
            }))
        })
        .map_err(|e| e.to_string())?;
    for mut row in rs.flatten() {
        let kind = row.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let ref_id = row.get("refId").and_then(|v| v.as_i64()).unwrap_or(0);
        if kind == "unit" {
            let name: String = conn.query_row("SELECT name FROM units WHERE id = ?1", params![ref_id], |r| r.get(0)).unwrap_or_default();
            row["name"] = json!(name);
        } else {
            row["name"] = json!("Kas Pusat");
        }
        rows.push(row);
    }
    Ok(json!({"rows": rows}))
}

fn opening_save(conn: &Connection, b: &Value) -> Res<Value> {
    let kind = jtrim(b, "kind");
    if kind != "unit" && kind != "cash" {
        return Err("Jenis saldo awal tidak dikenal.".into());
    }
    let ref_id = if kind == "cash" { 0 } else { jopt_i64(b, "refId").ok_or("Unit saldo awal belum dipilih.")? };
    if kind == "unit" && !exists(conn, "SELECT 1 FROM units WHERE id = ?1", ref_id) {
        return Err("Unit tidak ditemukan.".into());
    }
    let period = jstr(b, "period");
    if !valid_period(&period) {
        return Err("Periode saldo awal tidak valid.".into());
    }
    ensure_period_open(conn, &period)?;
    let amount = ji64(b, "amount");
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    // Opening balances are only rewritten while their anchor period is open.
    {
        let mut stmt = tx
            .prepare("SELECT id, period FROM opening_balances WHERE kind = ?1 AND ref_id = ?2")
            .map_err(|e| e.to_string())?;
        let olds: Vec<(i64, String)> = stmt
            .query_map(params![kind, ref_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        for (old_id, old_period) in olds {
            ensure_period_open(&tx, &old_period)?;
            ledger::remove_journal(&tx, "opening", old_id)?;
        }
    }
    tx.execute("DELETE FROM opening_balances WHERE kind = ?1 AND ref_id = ?2", params![kind, ref_id]).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO opening_balances(kind, ref_id, period, amount) VALUES (?1, ?2, ?3, ?4)",
        params![kind, ref_id, period, amount],
    )
    .map_err(|e| e.to_string())?;
    let new_id = tx.last_insert_rowid();
    ledger::repost_opening(&tx, new_id)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(json!({"id": new_id}))
}

// ---------------- Periods and ledger ----------------

fn periods_list(conn: &Connection) -> Res<Value> {
    let mut seen: Vec<String> = Vec::new();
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
                    if valid_period(&p) && !seen.contains(&p) {
                        seen.push(p);
                    }
                }
            }
        }
    }
    let cur = period_of(&today());
    if !seen.contains(&cur) {
        seen.push(cur.clone());
    }
    seen.sort();
    let rows: Vec<Value> = seen
        .iter()
        .map(|p| json!({"period": p, "label": period_label(p), "closed": is_period_closed(conn, p), "current": *p == cur}))
        .collect();
    Ok(json!({"rows": rows}))
}

fn period_set(conn: &Connection, b: &Value, closed: bool) -> Res<Value> {
    let period = jstr(b, "period");
    if !valid_period(&period) {
        return Err("Periode tidak valid.".into());
    }
    if closed {
        conn.execute(
            "INSERT INTO periods(period, closed, closed_at) VALUES (?1, 1, ?2) ON CONFLICT(period) DO UPDATE SET closed = 1, closed_at = excluded.closed_at",
            params![period, timestamp()],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "INSERT INTO periods(period, closed, closed_at) VALUES (?1, 0, '') ON CONFLICT(period) DO UPDATE SET closed = 0, closed_at = ''",
            params![period],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(json!({"period": period, "closed": closed, "label": period_label(&period)}))
}

fn ledger_summary(conn: &Connection, b: &Value) -> Res<Value> {
    let period = norm_period(&jstr(b, "period"));
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT a.code, a.name, a.type, COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0) FROM journal_lines l JOIN journal_entries e ON e.id = l.entry_id JOIN accounts a ON a.id = l.account_id WHERE e.period = ?1 GROUP BY a.id ORDER BY a.code",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period], |r| {
            let debit: i64 = r.get(3)?;
            let credit: i64 = r.get(4)?;
            let typ: String = r.get(2)?;
            // Normal balance: debit-positive for assets/expenses, credit-positive otherwise.
            let balance = if typ == "aset" || typ == "beban" { debit - credit } else { credit - debit };
            Ok(json!({"code": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "type": typ, "debit": debit, "credit": credit, "balance": balance}))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    let total_debit: i64 = rows.iter().filter_map(|r| r.get("debit").and_then(|v| v.as_i64())).sum();
    let total_credit: i64 = rows.iter().filter_map(|r| r.get("credit").and_then(|v| v.as_i64())).sum();
    let entry_count: i64 = conn.query_row("SELECT COUNT(*) FROM journal_entries WHERE period = ?1", params![period], |r| r.get(0)).unwrap_or(0);
    Ok(json!({"period": period, "rows": rows, "totalDebit": total_debit, "totalCredit": total_credit, "entries": entry_count, "balanced": total_debit == total_credit}))
}
