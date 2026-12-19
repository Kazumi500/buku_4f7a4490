//! Automatic double-entry postings kept behind the operational screens.
//!
//! R1 keeps the ledger so later releases can print formal statements without
//! asking for the data again. Every operational record owns one journal entry
//! (source_type + source_id) that is rewritten whenever the record changes.

use crate::db::{Res, account_id};
use crate::util::*;
use rusqlite::{Connection, OptionalExtension, params};

pub struct Line {
    pub code: String,
    pub debit: i64,
    pub credit: i64,
    pub unit_id: Option<i64>,
    pub pos_id: Option<i64>,
    pub memo: String,
}

fn line(code: &str, debit: i64, credit: i64, unit_id: Option<i64>, pos_id: Option<i64>, memo: &str) -> Line {
    Line { code: code.to_string(), debit, credit, unit_id, pos_id, memo: memo.to_string() }
}

pub fn remove_journal(conn: &Connection, source_type: &str, source_id: i64) -> Res<()> {
    conn.execute(
        "DELETE FROM journal_entries WHERE source_type = ?1 AND source_id = ?2",
        params![source_type, source_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn post(conn: &Connection, date: &str, source_type: &str, source_id: i64, description: &str, lines: &[Line]) -> Res<()> {
    remove_journal(conn, source_type, source_id)?;
    let lines: Vec<&Line> = lines.iter().filter(|l| l.debit != 0 || l.credit != 0).collect();
    if lines.is_empty() {
        return Ok(());
    }
    let debit_total: i64 = lines.iter().map(|l| l.debit).sum();
    let credit_total: i64 = lines.iter().map(|l| l.credit).sum();
    if debit_total != credit_total {
        return Err(format!("Jurnal {source_type}#{source_id} tidak seimbang (debit {debit_total}, kredit {credit_total})."));
    }
    conn.execute(
        "INSERT INTO journal_entries(date, period, source_type, source_id, description, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![date, period_of(date), source_type, source_id, description, timestamp()],
    )
    .map_err(|e| e.to_string())?;
    let entry_id = conn.last_insert_rowid();
    for l in lines {
        let acc = account_id(conn, &l.code)?;
        conn.execute(
            "INSERT INTO journal_lines(entry_id, account_id, debit, credit, unit_id, pos_id, memo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![entry_id, acc, l.debit, l.credit, l.unit_id, l.pos_id, l.memo],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn repost_daily(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row(
            "SELECT date, unit_id, purchase, uang_masuk FROM daily_entries WHERE id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((date, unit_id, purchase, uang_masuk)) = row else {
        return remove_journal(conn, "daily", id);
    };
    let mut lines: Vec<Line> = Vec::new();
    if purchase > 0 {
        lines.push(line("5101", purchase, 0, Some(unit_id), None, "Pembelian TBS"));
        lines.push(line("1101", 0, purchase, Some(unit_id), None, "Pembelian TBS"));
    }
    let mut stmt = conn
        .prepare("SELECT c.account_id, e.amount, c.name FROM daily_expenses e JOIN expense_categories c ON c.id = e.category_id WHERE e.daily_id = ?1 AND e.amount <> 0 ORDER BY c.sort")
        .map_err(|e| e.to_string())?;
    let rows: Vec<(i64, i64, String)> = stmt
        .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    // Resolve account codes for the category accounts.
    for (account_id, amount, name) in rows {
        let code: String = conn
            .query_row("SELECT code FROM accounts WHERE id = ?1", params![account_id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        lines.push(line(&code, amount, 0, Some(unit_id), None, &name));
        lines.push(line("1101", 0, amount, Some(unit_id), None, &name));
    }
    if uang_masuk > 0 {
        lines.push(line("1101", uang_masuk, 0, Some(unit_id), None, "Uang masuk"));
        lines.push(line("1201", 0, uang_masuk, Some(unit_id), None, "Uang masuk"));
    }
    post(conn, &date, "daily", id, "Buku kas timbangan harian", &lines)
}

pub fn repost_garden(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row("SELECT date, unit_id, net FROM garden_entries WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((date, unit_id, net)) = row else {
        return remove_journal(conn, "garden", id);
    };
    let lines = vec![
        line("5102", net, 0, Some(unit_id), None, "Pembelian buah kebun"),
        line("2101", 0, net, Some(unit_id), None, "Pembelian buah kebun"),
    ];
    post(conn, &date, "garden", id, "Pembelian buah kebun (neto setelah lansir)", &lines)
}

pub fn repost_sale(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row("SELECT date, scope_type, scope_id, amount FROM sales WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?))
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((date, scope_type, scope_id, amount)) = row else {
        return remove_journal(conn, "sale", id);
    };
    let (name, unit_id) = if scope_type == "unit" {
        let n: String = conn.query_row("SELECT name FROM units WHERE id = ?1", params![scope_id], |r| r.get(0)).unwrap_or_default();
        (n, Some(scope_id))
    } else {
        let n: String = conn.query_row("SELECT name FROM sale_groups WHERE id = ?1", params![scope_id], |r| r.get(0)).unwrap_or_default();
        (n, None)
    };
    let memo = format!("Penjualan TBS {name}");
    let lines = vec![
        line("1201", amount, 0, unit_id, None, &memo),
        line("4101", 0, amount, unit_id, None, &memo),
    ];
    post(conn, &date, "sale", id, &memo, &lines)
}

pub fn repost_monthly(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row(
            "SELECT m.period, m.unit_id, m.amount, c.account_id, m.name, c.name FROM monthly_costs m JOIN expense_categories c ON c.id = m.category_id WHERE m.id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((period, unit_id, amount, account_id, label, cat_name)) = row else {
        return remove_journal(conn, "monthly", id);
    };
    let code: String = conn.query_row("SELECT code FROM accounts WHERE id = ?1", params![account_id], |r| r.get(0)).map_err(|e| e.to_string())?;
    let memo = if label.is_empty() { cat_name } else { label };
    let lines = vec![
        line(&code, amount, 0, Some(unit_id), None, &memo),
        line("2102", 0, amount, Some(unit_id), None, &memo),
    ];
    let date = last_day(&period);
    post(conn, &date, "monthly", id, "Biaya bulanan unit", &lines)
}

pub fn repost_kas(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row("SELECT date, kind, amount, pos_id, source, description FROM kas_entries WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?))
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((date, kind, amount, pos_id, source, description)) = row else {
        return remove_journal(conn, "kas", id);
    };
    let lines = if kind == "masuk" {
        let memo = if source.is_empty() { description.clone() } else { format!("{source}: {description}") };
        vec![
            line("1102", amount, 0, None, Some(pos_id), &memo),
            line("3201", 0, amount, None, Some(pos_id), &memo),
        ]
    } else {
        vec![
            line("6901", amount, 0, None, Some(pos_id), &description),
            line("1102", 0, amount, None, Some(pos_id), &description),
        ]
    };
    post(conn, &date, "kas", id, "Kas pusat", &lines)
}

pub fn repost_opening(conn: &Connection, id: i64) -> Res<()> {
    let row = conn
        .query_row("SELECT kind, ref_id, period, amount FROM opening_balances WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((kind, ref_id, period, amount)) = row else {
        // The caller removes journals for deleted openings before the row is gone.
        return Ok(());
    };
    let date = format!("{period}-01");
    let (memo, lines) = if kind == "unit" {
        let name: String = conn.query_row("SELECT name FROM units WHERE id = ?1", params![ref_id], |r| r.get(0)).unwrap_or_default();
        (
            format!("Saldo awal {name}"),
            vec![
                line("1101", amount, 0, Some(ref_id), None, &memo_name(&name)),
                line("3101", 0, amount, Some(ref_id), None, "Saldo awal"),
            ],
        )
    } else {
        (
            "Saldo awal kas pusat".to_string(),
            vec![line("1102", amount, 0, None, None, "Saldo awal kas pusat"), line("3101", 0, amount, None, None, "Saldo awal kas pusat")],
        )
    };
    post(conn, &date, "opening", id, &memo, &lines)
}

fn memo_name(name: &str) -> String {
    format!("Saldo awal {name}")
}
