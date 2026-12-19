//! Read-side calculations: openings, cashbook sheets, scope profit, dashboard.

use crate::db::{Res, is_period_closed};
use crate::util::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UnitInfo {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub location: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Col {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DayRow {
    pub entry_id: Option<i64>,
    pub date: String,
    pub day: i64,
    pub kg: f64,
    pub price: f64,
    pub purchase: i64,
    pub amounts: Vec<i64>,
    pub expense_total: i64,
    pub uang_masuk: i64,
    pub harian: i64,
    pub saldo: i64,
    pub has_entry: bool,
    pub note: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Sheet {
    pub period: String,
    pub unit: UnitInfo,
    pub columns: Vec<Col>,
    pub rows: Vec<DayRow>,
    pub opening: i64,
    pub opening_period: Option<String>,
    pub opening_explicit: bool,
    pub total_kg: f64,
    pub total_purchase: i64,
    pub total_expenses: i64,
    pub total_uang_masuk: i64,
    pub total_harian: i64,
    pub closing: i64,
    pub closed: bool,
}

pub fn unit_info(conn: &Connection, unit_id: i64) -> Res<UnitInfo> {
    conn.query_row(
        "SELECT id, code, name, location FROM units WHERE id = ?1",
        params![unit_id],
        |r| Ok(UnitInfo { id: r.get(0)?, code: r.get(1)?, name: r.get(2)?, location: r.get(3)? }),
    )
    .map_err(|_| "Unit tidak ditemukan.".to_string())
}

/// Latest opening row at or before `period`; None means the balance is carried from zero.
fn opening_anchor(conn: &Connection, kind: &str, ref_id: i64, period: &str) -> Option<(String, i64)> {
    conn.query_row(
        "SELECT period, amount FROM opening_balances WHERE kind = ?1 AND ref_id = ?2 AND period <= ?3 ORDER BY period DESC LIMIT 1",
        params![kind, ref_id, period],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
    )
    .optional()
    .ok()
    .flatten()
}

/// Opening balance of a unit at the start of `period`, and the period it was anchored in.
pub fn unit_opening(conn: &Connection, unit_id: i64, period: &str) -> (i64, Option<String>) {
    let (anchor, base_amount) = match opening_anchor(conn, "unit", unit_id, period) {
        Some((p, amount)) => (Some(p), amount),
        None => (None, 0),
    };
    let start = match &anchor {
        Some(p) => format!("{p}-01"),
        None => "0000-01-01".to_string(),
    };
    let end = format!("{period}-01");
    let cash_move: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(uang_masuk - purchase), 0) FROM daily_entries WHERE unit_id = ?1 AND date >= ?2 AND date < ?3",
            params![unit_id, start, end],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let expense_move: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(e.amount), 0) FROM daily_expenses e JOIN daily_entries d ON d.id = e.daily_id WHERE d.unit_id = ?1 AND d.date >= ?2 AND d.date < ?3",
            params![unit_id, start, end],
            |r| r.get(0),
        )
        .unwrap_or(0);
    (base_amount + cash_move - expense_move, anchor)
}

/// Opening balance of the central cash at the start of `period`.
pub fn cash_opening(conn: &Connection, period: &str) -> (i64, Option<String>) {
    let (anchor, base_amount) = match opening_anchor(conn, "cash", 0, period) {
        Some((p, amount)) => (Some(p), amount),
        None => (None, 0),
    };
    let start = match &anchor {
        Some(p) => format!("{p}-01"),
        None => "0000-01-01".to_string(),
    };
    let end = format!("{period}-01");
    let mv: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(CASE WHEN kind = 'masuk' THEN amount ELSE -amount END), 0) FROM kas_entries WHERE date >= ?1 AND date < ?2",
            params![start, end],
            |r| r.get(0),
        )
        .unwrap_or(0);
    (base_amount + mv, anchor)
}

/// Columns for a unit's daily cashbook: configured categories, then any category used in the
/// period that is no longer configured (so historical data stays visible).
fn unit_columns(conn: &Connection, unit_id: i64, period: &str) -> Vec<Col> {
    let mut cols: Vec<Col> = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT c.id, c.name FROM unit_categories uc JOIN expense_categories c ON c.id = uc.category_id WHERE uc.unit_id = ?1 ORDER BY uc.sort, c.id",
    ) {
        if let Ok(rows) = stmt.query_map(params![unit_id], |r| Ok(Col { id: r.get(0)?, name: r.get(1)? })) {
            for c in rows.flatten() {
                cols.push(c);
            }
        }
    }
    let mut extra: Vec<Col> = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT DISTINCT c.id, c.name FROM daily_expenses e JOIN daily_entries d ON d.id = e.daily_id JOIN expense_categories c ON c.id = e.category_id WHERE d.unit_id = ?1 AND substr(d.date, 1, 7) = ?2 ORDER BY c.sort, c.id",
    ) {
        if let Ok(rows) = stmt.query_map(params![unit_id, period], |r| Ok(Col { id: r.get(0)?, name: r.get(1)? })) {
            for c in rows.flatten() {
                if !cols.iter().any(|x| x.id == c.id) {
                    extra.push(c);
                }
            }
        }
    }
    cols.extend(extra);
    cols
}

pub fn unit_sheet(conn: &Connection, unit_id: i64, period: &str) -> Res<Sheet> {
    let unit = unit_info(conn, unit_id)?;
    let columns = unit_columns(conn, unit_id, period);
    let (opening, opening_period) = unit_opening(conn, unit_id, period);
    let opening_explicit = opening_period.as_deref() == Some(period);

    // Load all entries of the unit's period.
    let mut entries: HashMap<String, (i64, String, f64, f64, i64, i64, String)> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, date, kg, price, purchase, uang_masuk, note FROM daily_entries WHERE unit_id = ?1 AND substr(date, 1, 7) = ?2")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![unit_id, period], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?, r.get::<_, f64>(3)?, r.get::<_, i64>(4)?, r.get::<_, i64>(5)?, r.get::<_, String>(6)?))
            })
            .map_err(|e| e.to_string())?;
        for r in rows.flatten() {
            entries.insert(r.1.clone(), r);
        }
    }
    let mut expenses: HashMap<i64, HashMap<i64, i64>> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT e.daily_id, e.category_id, e.amount FROM daily_expenses e JOIN daily_entries d ON d.id = e.daily_id WHERE d.unit_id = ?1 AND substr(d.date, 1, 7) = ?2")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![unit_id, period], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))
            .map_err(|e| e.to_string())?;
        for (daily_id, cat_id, amount) in rows.flatten() {
            expenses.entry(daily_id).or_default().insert(cat_id, amount);
        }
    }

    let mut rows: Vec<DayRow> = Vec::new();
    let mut saldo = opening;
    let mut total_kg = 0.0;
    let mut total_purchase = 0i64;
    let mut total_expenses = 0i64;
    let mut total_uang_masuk = 0i64;
    for date in month_days(period) {
        let day: i64 = date[8..10].parse().unwrap_or(0);
        if let Some((id, _, kg, price, purchase, uang_masuk, note)) = entries.get(&date) {
            let cat_map = expenses.get(id);
            let amounts: Vec<i64> = columns
                .iter()
                .map(|c| cat_map.and_then(|m| m.get(&c.id)).copied().unwrap_or(0))
                .collect();
            let expense_total: i64 = amounts.iter().sum();
            let harian = purchase + expense_total;
            saldo += uang_masuk - harian;
            total_kg += kg;
            total_purchase += purchase;
            total_expenses += expense_total;
            total_uang_masuk += uang_masuk;
            rows.push(DayRow {
                entry_id: Some(*id),
                date: date.clone(),
                day,
                kg: *kg,
                price: *price,
                purchase: *purchase,
                amounts,
                expense_total,
                uang_masuk: *uang_masuk,
                harian,
                saldo,
                has_entry: true,
                note: note.clone(),
            });
        } else {
            rows.push(DayRow {
                entry_id: None,
                date: date.clone(),
                day,
                kg: 0.0,
                price: 0.0,
                purchase: 0,
                amounts: vec![0; columns.len()],
                expense_total: 0,
                uang_masuk: 0,
                harian: 0,
                saldo,
                has_entry: false,
                note: String::new(),
            });
        }
    }

    Ok(Sheet {
        period: period.to_string(),
        unit,
        columns,
        rows,
        opening,
        opening_period,
        opening_explicit,
        total_kg,
        total_purchase,
        total_expenses,
        total_uang_masuk,
        total_harian: total_purchase + total_expenses,
        closing: saldo,
        closed: is_period_closed(conn, period),
    })
}

// ---------------- Scope profit ----------------

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct NameAmount {
    pub name: String,
    pub amount: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyLine {
    pub name: String,
    pub category: String,
    pub unit: String,
    pub amount: i64,
    pub note: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScopeRow {
    pub scope_type: String,
    pub scope_id: i64,
    pub name: String,
    pub member_ids: Vec<i64>,
    pub members: Vec<String>,
    pub has_sales: bool,
    pub sales_count: i64,
    pub kg_keluar: f64,
    pub revenue: i64,
    pub kg_masuk: f64,
    pub daily_kg: f64,
    pub garden_kg: f64,
    pub selisih_kg: f64,
    pub purchase_tbs: i64,
    pub garden_gross: i64,
    pub garden_lansir: i64,
    pub garden_net: i64,
    pub daily_expense_lines: Vec<NameAmount>,
    pub daily_expenses: i64,
    pub monthly_lines: Vec<MonthlyLine>,
    pub monthly_total: i64,
    pub total_cost: i64,
    pub profit: i64,
    pub margin: Option<f64>,
    pub uang_masuk: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GroupInfo {
    pub id: i64,
    pub name: String,
    pub unit_ids: Vec<i64>,
}

pub fn list_groups(conn: &Connection) -> Vec<GroupInfo> {
    let mut groups: Vec<GroupInfo> = Vec::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id, name FROM sale_groups ORDER BY sort, id") {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            for (id, name) in rows.flatten() {
                let mut unit_ids = Vec::new();
                if let Ok(mut s2) = conn.prepare("SELECT gu.unit_id FROM group_units gu JOIN units u ON u.id = gu.unit_id WHERE gu.group_id = ?1 ORDER BY u.sort, u.id") {
                    if let Ok(rs) = s2.query_map(params![id], |r| r.get::<_, i64>(0)) {
                        unit_ids = rs.flatten().collect();
                    }
                }
                groups.push(GroupInfo { id, name, unit_ids });
            }
        }
    }
    groups
}

fn units_expense_lines(conn: &Connection, unit_ids: &[i64], period: &str) -> Res<(Vec<NameAmount>, Vec<MonthlyLine>, i64)> {
    if unit_ids.is_empty() {
        return Ok((Vec::new(), Vec::new(), 0));
    }
    let placeholders = unit_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    // Daily expense totals by category for the units in the scope.
    let sql = format!(
        "SELECT c.id, c.name, c.sort, COALESCE(SUM(e.amount), 0) AS total FROM daily_expenses e JOIN daily_entries d ON d.id = e.daily_id JOIN expense_categories c ON c.id = e.category_id WHERE d.unit_id IN ({placeholders}) AND substr(d.date, 1, 7) = ? GROUP BY c.id, c.name, c.sort HAVING total <> 0 ORDER BY c.sort, c.id"
    );
    let mut params_vec: Vec<&dyn rusqlite::ToSql> = Vec::new();
    for id in unit_ids {
        params_vec.push(id);
    }
    params_vec.push(&period);
    let mut lines: Vec<NameAmount> = Vec::new();
    {
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params_vec.as_slice(), |r| Ok(NameAmount { name: r.get(1)?, amount: r.get(3)? })).map_err(|e| e.to_string())?;
        for l in rows.flatten() {
            lines.push(l);
        }
    }
    // Monthly costs, row by row.
    let sql2 = format!(
        "SELECT m.name, c.name, u.name, m.amount, m.note FROM monthly_costs m JOIN expense_categories c ON c.id = m.category_id JOIN units u ON u.id = m.unit_id WHERE m.unit_id IN ({placeholders}) AND m.period = ? ORDER BY u.sort, m.id"
    );
    let mut monthly: Vec<MonthlyLine> = Vec::new();
    {
        let mut stmt = conn.prepare(&sql2).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params_vec.as_slice(), |r| {
                let label: String = r.get(0)?;
                let category: String = r.get(1)?;
                Ok(MonthlyLine {
                    name: if label.is_empty() { category.clone() } else { label },
                    category,
                    unit: r.get(2)?,
                    amount: r.get(3)?,
                    note: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        for l in rows.flatten() {
            monthly.push(l);
        }
    }
    let daily: i64 = lines.iter().map(|l| l.amount).sum();
    Ok((lines, monthly, daily))
}

fn unit_cost_basics(conn: &Connection, unit_ids: &[i64], period: &str) -> Res<(f64, f64, i64, i64, i64, i64, i64)> {
    // returns daily_kg, garden_kg, purchase_tbs, garden_gross, garden_lansir, garden_net, uang_masuk
    if unit_ids.is_empty() {
        return Ok((0.0, 0.0, 0, 0, 0, 0, 0));
    }
    let ph = unit_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let mut p: Vec<&dyn rusqlite::ToSql> = Vec::new();
    for id in unit_ids {
        p.push(id);
    }
    p.push(&period);
    let sql = format!(
        "SELECT COALESCE(SUM(kg), 0), COALESCE(SUM(purchase), 0), COALESCE(SUM(uang_masuk), 0) FROM daily_entries WHERE unit_id IN ({ph}) AND substr(date, 1, 7) = ?"
    );
    let (dkg, purchase, uang_masuk): (f64, i64, i64) = conn
        .query_row(&sql, p.as_slice(), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|e| e.to_string())?;
    let sql2 = format!(
        "SELECT COALESCE(SUM(tonnage), 0), COALESCE(SUM(gross), 0), COALESCE(SUM(lansir), 0), COALESCE(SUM(net), 0) FROM garden_entries WHERE unit_id IN ({ph}) AND substr(date, 1, 7) = ?"
    );
    let (gkg, gross, lansir, net): (f64, i64, i64, i64) = conn
        .query_row(&sql2, p.as_slice(), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(|e| e.to_string())?;
    Ok((dkg, gkg, purchase, gross, lansir, net, uang_masuk))
}

fn build_scope(conn: &Connection, scope_type: &str, scope_id: i64, name: &str, member_ids: &[i64], member_names: &[String], period: &str) -> Res<ScopeRow> {
    let ph = member_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let mut p: Vec<&dyn rusqlite::ToSql> = Vec::new();
    for id in member_ids {
        p.push(id);
    }
    p.push(&period);
    let (sales_count, kg_keluar, revenue): (i64, f64, i64) = if member_ids.is_empty() {
        (0, 0.0, 0)
    } else {
        let sql = format!("SELECT COUNT(*), COALESCE(SUM(kg), 0), COALESCE(SUM(amount), 0) FROM sales WHERE scope_type = ? AND scope_id = ? AND substr(date, 1, 7) = ?");
        let mut sp: Vec<&dyn rusqlite::ToSql> = vec![&scope_type, &scope_id, &period];
        let _ = &mut sp;
        let _ = &ph;
        let _ = &p;
        conn.query_row(&sql, params![scope_type, scope_id, period], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| e.to_string())?
    };
    let (daily_kg, garden_kg, purchase_tbs, garden_gross, garden_lansir, garden_net, uang_masuk) = unit_cost_basics(conn, member_ids, period)?;
    let (daily_lines, monthly_lines, daily_expenses) = units_expense_lines(conn, member_ids, period)?;
    let monthly_total: i64 = monthly_lines.iter().map(|l| l.amount).sum();
    let kg_masuk = daily_kg + garden_kg;
    let total_cost = purchase_tbs + garden_net + daily_expenses + monthly_total;
    let profit = revenue - total_cost;
    let margin = if revenue > 0 { Some(profit as f64 / revenue as f64) } else { None };
    Ok(ScopeRow {
        scope_type: scope_type.to_string(),
        scope_id,
        name: name.to_string(),
        member_ids: member_ids.to_vec(),
        members: member_names.to_vec(),
        has_sales: sales_count > 0,
        sales_count,
        kg_keluar,
        revenue,
        kg_masuk,
        daily_kg,
        garden_kg,
        selisih_kg: kg_keluar - kg_masuk,
        purchase_tbs,
        garden_gross,
        garden_lansir,
        garden_net,
        daily_expense_lines: daily_lines,
        daily_expenses,
        monthly_lines,
        monthly_total,
        total_cost,
        profit,
        margin,
        uang_masuk,
    })
}

/// Profit rows for every reporting scope: each sales group, and each unit not in a group.
pub fn scope_rows(conn: &Connection, period: &str) -> Res<Vec<ScopeRow>> {
    let groups = list_groups(conn);
    let mut grouped: Vec<i64> = Vec::new();
    let mut rows: Vec<ScopeRow> = Vec::new();

    let mut units: Vec<(i64, String)> = Vec::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id, name FROM units ORDER BY sort, id") {
        if let Ok(rs) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            for u in rs.flatten() {
                units.push(u);
            }
        }
    }
    let unit_name: HashMap<i64, String> = units.iter().cloned().collect();

    for g in &groups {
        grouped.extend(g.unit_ids.iter().copied());
        let names: Vec<String> = g.unit_ids.iter().filter_map(|id| unit_name.get(id).cloned()).collect();
        rows.push(build_scope(conn, "group", g.id, &g.name, &g.unit_ids, &names, period)?);
    }
    for (id, name) in &units {
        if grouped.contains(id) {
            continue;
        }
        rows.push(build_scope(conn, "unit", *id, name, &[*id], &[name.clone()], period)?);
    }
    Ok(rows)
}

/// Scope with just its member units (used to validate sale input).
pub fn scope_units(conn: &Connection, scope_type: &str, scope_id: i64) -> Res<(String, Vec<i64>)> {
    if scope_type == "unit" {
        let name: String = conn
            .query_row("SELECT name FROM units WHERE id = ?1", params![scope_id], |r| r.get(0))
            .map_err(|_| "Unit tidak ditemukan.".to_string())?;
        Ok((name, vec![scope_id]))
    } else if scope_type == "group" {
        let name: String = conn
            .query_row("SELECT name FROM sale_groups WHERE id = ?1", params![scope_id], |r| r.get(0))
            .map_err(|_| "Grup tidak ditemukan.".to_string())?;
        let mut ids = Vec::new();
        let mut stmt = conn.prepare("SELECT unit_id FROM group_units WHERE group_id = ?1").map_err(|e| e.to_string())?;
        let rs = stmt.query_map(params![scope_id], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string())?;
        for id in rs.flatten() {
            ids.push(id);
        }
        Ok((name, ids))
    } else {
        Err("Jenis lingkup penjualan tidak dikenal.".to_string())
    }
}

/// Scope label for a sale row.
pub fn scope_map(conn: &Connection) -> HashMap<(String, i64), String> {
    let mut m = HashMap::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id, name FROM units") {
        if let Ok(rs) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            for (id, name) in rs.flatten() {
                m.insert(("unit".to_string(), id), name);
            }
        }
    }
    for g in list_groups(conn) {
        m.insert(("group".to_string(), g.id), g.name);
    }
    m
}

// ---------------- Central cash ----------------

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KasRow {
    pub id: i64,
    pub date: String,
    pub person: String,
    pub description: String,
    pub kind: String,
    pub amount: i64,
    pub pos_id: i64,
    pub pos_name: String,
    pub source: String,
    pub unit_id: Option<i64>,
    pub unit_name: String,
    pub saldo: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PosSummary {
    pub pos_id: i64,
    pub name: String,
    pub masuk: i64,
    pub keluar: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KasSheet {
    pub period: String,
    pub opening: i64,
    pub opening_period: Option<String>,
    pub opening_explicit: bool,
    pub rows: Vec<KasRow>,
    pub pos: Vec<PosSummary>,
    pub total_masuk: i64,
    pub total_keluar: i64,
    pub closing: i64,
    pub closed: bool,
    pub sources: Vec<NameAmount>,
    pub by_person_out: Vec<NameAmount>,
}

pub fn kas_sheet(conn: &Connection, period: &str) -> Res<KasSheet> {
    let (opening, opening_period) = cash_opening(conn, period);
    let opening_explicit = opening_period.as_deref() == Some(period);
    let mut rows: Vec<KasRow> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT k.id, k.date, k.person, k.description, k.kind, k.amount, k.pos_id, p.name, k.source, k.unit_id, COALESCE(u.name, ''), k.created_at FROM kas_entries k JOIN cash_pos p ON p.id = k.pos_id LEFT JOIN units u ON u.id = k.unit_id WHERE substr(k.date, 1, 7) = ?1 ORDER BY k.date, k.id",
            )
            .map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map(params![period], |r| {
                Ok(KasRow {
                    id: r.get(0)?,
                    date: r.get(1)?,
                    person: r.get(2)?,
                    description: r.get(3)?,
                    kind: r.get(4)?,
                    amount: r.get(5)?,
                    pos_id: r.get(6)?,
                    pos_name: r.get(7)?,
                    source: r.get(8)?,
                    unit_id: r.get(9)?,
                    unit_name: r.get(10)?,
                    saldo: 0,
                })
            })
            .map_err(|e| e.to_string())?;
        for r in rs.flatten() {
            rows.push(r);
        }
    }
    let mut saldo = opening;
    let mut total_masuk = 0i64;
    let mut total_keluar = 0i64;
    for r in rows.iter_mut() {
        if r.kind == "masuk" {
            saldo += r.amount;
            total_masuk += r.amount;
        } else {
            saldo -= r.amount;
            total_keluar += r.amount;
        }
        r.saldo = saldo;
    }

    let mut pos: Vec<PosSummary> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT p.id, p.name, COALESCE((SELECT SUM(amount) FROM kas_entries k WHERE k.pos_id = p.id AND k.kind = 'masuk' AND substr(k.date, 1, 7) = ?1), 0), COALESCE((SELECT SUM(amount) FROM kas_entries k WHERE k.pos_id = p.id AND k.kind = 'keluar' AND substr(k.date, 1, 7) = ?1), 0) FROM cash_pos p ORDER BY p.sort, p.id",
            )
            .map_err(|e| e.to_string())?;
        let rs = stmt
            .query_map(params![period], |r| Ok(PosSummary { pos_id: r.get(0)?, name: r.get(1)?, masuk: r.get(2)?, keluar: r.get(3)? }))
            .map_err(|e| e.to_string())?;
        for p in rs.flatten() {
            pos.push(p);
        }
    }

    let mut sources: Vec<NameAmount> = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT CASE WHEN source = '' THEN '(tanpa sumber)' ELSE source END, SUM(amount) FROM kas_entries WHERE kind = 'masuk' AND substr(date, 1, 7) = ?1 GROUP BY 1 ORDER BY 2 DESC")
            .map_err(|e| e.to_string())?;
        let rs = stmt.query_map(params![period], |r| Ok(NameAmount { name: r.get(0)?, amount: r.get(1)? })).map_err(|e| e.to_string())?;
        for s in rs.flatten() {
            sources.push(s);
        }
    }
    let mut by_person_out: Vec<NameAmount> = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT CASE WHEN person = '' THEN '(tanpa nama)' ELSE person END, SUM(amount) FROM kas_entries WHERE kind = 'keluar' AND substr(date, 1, 7) = ?1 GROUP BY 1 ORDER BY 2 DESC")
            .map_err(|e| e.to_string())?;
        let rs = stmt.query_map(params![period], |r| Ok(NameAmount { name: r.get(0)?, amount: r.get(1)? })).map_err(|e| e.to_string())?;
        for s in rs.flatten() {
            by_person_out.push(s);
        }
    }

    Ok(KasSheet {
        period: period.to_string(),
        opening,
        opening_period,
        opening_explicit,
        rows,
        pos,
        total_masuk,
        total_keluar,
        closing: saldo,
        closed: is_period_closed(conn, period),
        sources,
        by_person_out,
    })
}

// ---------------- Dashboard ----------------

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SeriesPoint {
    pub period: String,
    pub label: String,
    pub revenue: i64,
    pub profit: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub date: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub amount: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub period: String,
    pub period_label: String,
    pub kas_unit: i64,
    pub kas_pusat: i64,
    pub revenue: i64,
    pub profit: i64,
    pub margin: Option<f64>,
    pub kg_masuk: f64,
    pub kg_keluar: f64,
    pub selisih_kg: f64,
    pub purchase_tbs: i64,
    pub total_cost: i64,
    pub unit_saldos: Vec<NameAmount>,
    pub scopes: Vec<ScopeRow>,
    pub series: Vec<SeriesPoint>,
    pub activity: Vec<Activity>,
    pub closed: bool,
}

pub fn dashboard(conn: &Connection, period: &str) -> Res<Dashboard> {
    let scopes = scope_rows(conn, period)?;
    let mut kas_unit = 0i64;
    let mut unit_saldos = Vec::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id, name FROM units ORDER BY sort, id") {
        if let Ok(rs) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            for (id, name) in rs.flatten() {
                let (opening, _) = unit_opening(conn, id, period);
                let mv: i64 = conn
                    .query_row(
                        "SELECT COALESCE(SUM(d.uang_masuk - d.purchase), 0) - COALESCE((SELECT SUM(e.amount) FROM daily_expenses e JOIN daily_entries d2 ON d2.id = e.daily_id WHERE d2.unit_id = ?1 AND substr(d2.date, 1, 7) = ?2), 0) FROM daily_entries d WHERE d.unit_id = ?1 AND substr(d.date, 1, 7) = ?2",
                        params![id, period],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                let saldo = opening + mv;
                kas_unit += saldo;
                unit_saldos.push(NameAmount { name, amount: saldo });
            }
        }
    }
    let kas = kas_sheet(conn, period)?;
    let revenue: i64 = scopes.iter().map(|s| s.revenue).sum();
    let profit: i64 = scopes.iter().map(|s| s.profit).sum();
    let total_cost: i64 = scopes.iter().map(|s| s.total_cost).sum();
    let purchase_tbs: i64 = scopes.iter().map(|s| s.purchase_tbs).sum();
    let kg_masuk: f64 = scopes.iter().map(|s| s.kg_masuk).sum();
    let kg_keluar: f64 = scopes.iter().map(|s| s.kg_keluar).sum();
    let margin = if revenue > 0 { Some(profit as f64 / revenue as f64) } else { None };

    // 12-month series ending at `period`.
    let mut series = Vec::new();
    for i in (0..12).rev() {
        let p = add_months(period, -i);
        let rows = scope_rows(conn, &p)?;
        let r: i64 = rows.iter().map(|s| s.revenue).sum();
        let pr: i64 = rows.iter().map(|s| s.profit).sum();
        // Avoid a row of pure zeros being labelled; still returned so the chart covers a year.
        series.push(SeriesPoint { label: period_label(&p), period: p, revenue: r, profit: pr });
    }

    // Recent activity of the selected month.
    let mut act: Vec<Activity> = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT d.date, u.name, d.kg, d.purchase, d.uang_masuk FROM daily_entries d JOIN units u ON u.id = d.unit_id WHERE substr(d.date,1,7) = ?1 ORDER BY d.date DESC LIMIT 6",
    ) {
        if let Ok(rs) = stmt.query_map(params![period], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(4)?))) {
            for (date, unit, kg, purchase, uang_masuk) in rs.flatten() {
                act.push(Activity { date, kind: "timbangan".into(), title: format!("Buku kas {unit}"), detail: format!("{} kg TBS, uang masuk {}", fmt_num(kg), fmt_rp(uang_masuk)), amount: purchase });
            }
        }
    }
    if let Ok(mut stmt) = conn.prepare("SELECT s.date, CASE s.scope_type WHEN 'group' THEN g.name ELSE u.name END, s.kg, s.amount FROM sales s LEFT JOIN sale_groups g ON s.scope_type = 'group' AND g.id = s.scope_id LEFT JOIN units u ON s.scope_type = 'unit' AND u.id = s.scope_id WHERE substr(s.date,1,7) = ?1 ORDER BY s.date DESC, s.id DESC LIMIT 6") {
        if let Ok(rs) = stmt.query_map(params![period], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default(), r.get::<_, f64>(2)?, r.get::<_, i64>(3)?))) {
            for (date, scope, kg, amount) in rs.flatten() {
                act.push(Activity { date, kind: "penjualan".into(), title: format!("Penjualan TBS {scope}"), detail: format!("{} kg", fmt_num(kg)), amount });
            }
        }
    }
    if let Ok(mut stmt) = conn.prepare("SELECT k.date, k.kind, k.description, k.amount FROM kas_entries k WHERE substr(k.date,1,7) = ?1 ORDER BY k.date DESC, k.id DESC LIMIT 6") {
        if let Ok(rs) = stmt.query_map(params![period], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))) {
            for (date, kind, desc, amount) in rs.flatten() {
                act.push(Activity { date, kind: "kas".into(), title: if kind == "masuk" { "Kas pusat masuk".into() } else { "Kas pusat keluar".into() }, detail: desc, amount: if kind == "masuk" { amount } else { -amount } });
            }
        }
    }
    act.sort_by(|a, b| b.date.cmp(&a.date));
    act.truncate(10);

    Ok(Dashboard {
        period: period.to_string(),
        period_label: period_label(period),
        kas_unit,
        kas_pusat: kas.closing,
        revenue,
        profit,
        margin,
        kg_masuk,
        kg_keluar,
        selisih_kg: kg_keluar - kg_masuk,
        purchase_tbs,
        total_cost,
        unit_saldos,
        scopes,
        series,
        activity: act,
        closed: is_period_closed(conn, period),
    })
}
