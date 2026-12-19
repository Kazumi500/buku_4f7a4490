//! Printable exports: CSV (semicolon, UTF-8 BOM) and PDF (A4) for each report.

use crate::db::Res;
use crate::pdf::{Pdf, fit_text, text_width};
use crate::reports;
use crate::util::*;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::path::PathBuf;

const MARGIN: f32 = 34.0;

#[derive(Clone)]
pub struct PCol {
    pub title: String,
    pub weight: f32,
    pub align: u8, // 0 left, 1 right, 2 center
}

fn col(title: &str, weight: f32, align: u8) -> PCol {
    PCol { title: title.to_string(), weight, align }
}

fn pc(title: &str, weight: f32, align: u8) -> PCol {
    col(title, weight, align)
}
fn pn(title: &str, weight: f32) -> PCol {
    col(title, weight, 1)
}

fn stamp() -> String {
    let secs: i64 = timestamp().parse().unwrap_or(0);
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    // Civil date from days since epoch.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, (rem % 3600) / 60, rem % 60)
}

fn stamp_long() -> String {
    let s = stamp();
    if s.len() < 15 {
        return s;
    }
    format!("{}-{}-{} {}:{}:{}", &s[0..4], &s[4..6], &s[6..8], &s[9..11], &s[11..13], &s[13..15])
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_uppercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_matches('-').chars().take(28).collect()
}

fn csv_escape(s: &str) -> String {
    if s.contains(';') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_line(cells: &[String]) -> String {
    cells.iter().map(|c| csv_escape(c)).collect::<Vec<_>>().join(";")
}

fn csv_text(headers: &[String], rows: &[Vec<String>], blocks: &[(Vec<String>, Vec<Vec<String>>)]) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str(&csv_line(headers));
    out.push_str("\r\n");
    for r in rows {
        out.push_str(&csv_line(r));
        out.push_str("\r\n");
    }
    for (title, brows) in blocks {
        out.push_str("\r\n");
        out.push_str(&csv_line(title));
        out.push_str("\r\n");
        for r in brows {
            out.push_str(&csv_line(r));
            out.push_str("\r\n");
        }
    }
    out
}

fn write_file(dir: &std::path::Path, kind: &str, detail: &str, period: &str, ext: &str, bytes: &[u8]) -> Res<String> {
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder ekspor {}: {e}", dir.display()))?;
    let mut name = format!("{kind}_{}", period);
    if !detail.is_empty() {
        name.push('_');
        name.push_str(&slug(detail));
    }
    name.push('_');
    name.push_str(&stamp());
    name.push('.');
    name.push_str(ext);
    let path: PathBuf = dir.join(name);
    std::fs::write(&path, bytes).map_err(|e| format!("Gagal menulis {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

// ---------------- PDF table renderer ----------------

struct TableDoc {
    pdf: Pdf,
    title: String,
    cols: Vec<PCol>,
    widths: Vec<f32>,
    font: f32,
    page: u32,
    y: f32,
}

impl TableDoc {
    fn new(title: &str, subtitle: &str, cols: Vec<PCol>, font: f32) -> Self {
        let mut pdf = Pdf::new(true);
        let usable = pdf.w - 2.0 * MARGIN;
        let weight_sum: f32 = cols.iter().map(|c| c.weight.max(0.1)).sum();
        let widths: Vec<f32> = cols.iter().map(|c| usable * c.weight.max(0.1) / weight_sum).collect();
        pdf.text(MARGIN, 44.0, 15.0, true, title);
        let mut sy = 60.0;
        for line in subtitle.split('\n') {
            pdf.text(MARGIN, sy, 8.6, false, line);
            sy += 11.5;
        }
        Self { pdf, title: title.to_string(), cols, widths, font, page: 1, y: sy + 4.0 }
    }

    fn usable(&self) -> f32 {
        self.pdf.w - 2.0 * MARGIN
    }

    fn footer(&mut self) {
        let y = self.pdf.h - 18.0;
        let left = format!("Buku - {} - dicetak {}", self.title, stamp_long());
        self.pdf.text(MARGIN, y, 7.0, false, &left);
        let right = format!("Halaman {}", self.page);
        let w = text_width(&right, 8.0, false);
        self.pdf.text(self.pdf.w - MARGIN - w, y, 8.0, false, &right);
        self.pdf.hline(MARGIN, self.pdf.w - MARGIN, y - 9.0, 0.4, 0.75);
    }

    fn header_row(&mut self) {
        let row_h = 17.0;
        let mut x = MARGIN;
        self.pdf.hline(MARGIN, MARGIN + self.usable(), self.y, 0.8, 0.2);
        for (i, c) in self.cols.iter().enumerate() {
            let w = self.widths[i];
            let label = fit_text(&c.title, w - 5.0, 7.6, true);
            match c.align {
                1 => self.pdf.text_right(x + w - 3.0, self.y + 11.0, 7.6, true, &label),
                2 => self.pdf.text_center(x + w / 2.0, self.y + 11.0, 7.6, true, &label),
                _ => self.pdf.text(x + 2.0, self.y + 11.0, 7.6, true, &label),
            }
            x += w;
        }
        self.y += row_h;
        self.pdf.hline(MARGIN, MARGIN + self.usable(), self.y, 0.5, 0.35);
    }

    fn new_page(&mut self) {
        self.footer();
        self.pdf.new_page();
        self.page += 1;
        self.pdf.text(MARGIN, 34.0, 9.5, true, &format!("{} (lanjutan)", self.title));
        self.y = 42.0;
        self.header_row();
    }

    fn wrap(text: &str, max_w: f32, size: f32, bold: bool) -> Vec<String> {
        if text_width(text, size, bold) <= max_w {
            return vec![text.to_string()];
        }
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in text.split_whitespace() {
            let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if text_width(&candidate, size, bold) <= max_w || cur.is_empty() {
                if text_width(&candidate, size, bold) <= max_w {
                    cur = candidate;
                } else {
                    // A single very long word: hard split.
                    let mut piece = String::new();
                    for ch in word.chars() {
                        if text_width(&format!("{piece}{ch}"), size, bold) > max_w && !piece.is_empty() {
                            lines.push(std::mem::take(&mut piece));
                        }
                        piece.push(ch);
                    }
                    cur = piece;
                }
            } else {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }

    fn row(&mut self, cells: &[String], bold: bool) {
        let line_h = self.font + 2.2;
        let mut wrapped: Vec<Vec<String>> = Vec::new();
        let mut max_lines = 1usize;
        for (i, c) in cells.iter().enumerate() {
            let w = self.widths.get(i).copied().unwrap_or(40.0);
            let ls = if bold && self.cols.get(i).map(|x| x.align).unwrap_or(0) != 1 && w > 90.0 {
                Self::wrap(c, w - 5.0, self.font, bold)
            } else if w > 70.0 && self.cols.get(i).map(|x| x.align).unwrap_or(0) == 0 {
                Self::wrap(c, w - 5.0, self.font, bold)
            } else {
                vec![fit_text(c, w - 5.0, self.font, bold)]
            };
            max_lines = max_lines.max(ls.len());
            wrapped.push(ls);
        }
        let row_h = max_lines as f32 * line_h + 4.0;
        if self.y + row_h > self.pdf.h - 34.0 {
            self.new_page();
        }
        let mut x = MARGIN;
        for i in 0..self.cols.len() {
            let w = self.widths[i];
            let align = self.cols[i].align;
            let lines = wrapped.get(i).cloned().unwrap_or_default();
            for (li, line) in lines.iter().enumerate() {
                let ty = self.y + 9.0 + li as f32 * line_h;
                match align {
                    1 => self.pdf.text_right(x + w - 3.0, ty, self.font, bold, line),
                    2 => self.pdf.text_center(x + w / 2.0, ty, self.font, bold, line),
                    _ => self.pdf.text(x + 2.0, ty, self.font, bold, line),
                }
            }
            x += w;
        }
        self.y += row_h;
    }

    fn rule(&mut self, width: f32, gray: f32) {
        if self.y + 4.0 > self.pdf.h - 34.0 {
            self.new_page();
        }
        self.pdf.hline(MARGIN, MARGIN + self.usable(), self.y, width, gray);
        self.y += 2.0;
    }

    fn gap(&mut self, h: f32) {
        self.y += h;
    }

    fn heading(&mut self, text: &str) {
        if self.y + 22.0 > self.pdf.h - 34.0 {
            self.new_page();
        }
        self.y += 8.0;
        self.pdf.text(MARGIN, self.y + 8.0, 9.6, true, text);
        self.y += 16.0;
    }

    fn finish(mut self) -> Vec<u8> {
        self.footer();
        self.pdf.finish(&self.title)
    }
}

fn text_rows(rows: &[Vec<String>], bold: bool) -> Vec<(Vec<String>, bool)> {
    rows.iter().map(|r| (r.clone(), bold)).collect()
}

// ---------------- Timbangan ----------------

fn export_timbangan(conn: &Connection, dir: &std::path::Path, b: &Value, pdf: bool, period: &str) -> Res<(String, usize)> {
    let unit_id = jopt_i64(b, "unitId").ok_or("Pilih unit timbangan untuk diekspor.")?;
    let sheet = reports::unit_sheet(conn, unit_id, period)?;
    let detail = sheet.unit.name.clone();
    let mut header: Vec<String> = vec!["Tanggal".into(), "Berat (kg)".into(), "Harga".into(), "Jumlah".into()];
    for c in &sheet.columns {
        header.push(c.name.clone());
    }
    header.extend(["Uang Masuk".into(), "Harian".into(), "Saldo".into()]);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut totals: Vec<String> = vec!["TOTAL".into(), fmt_plain_f64(sheet.total_kg), String::new(), sheet.total_purchase.to_string()];
    for (i, _c) in sheet.columns.iter().enumerate() {
        let sum: i64 = sheet.rows.iter().map(|r| r.amounts.get(i).copied().unwrap_or(0)).sum();
        totals.push(sum.to_string());
    }
    totals.extend([sheet.total_uang_masuk.to_string(), sheet.total_harian.to_string(), sheet.closing.to_string()]);
    for r in &sheet.rows {
        if r.has_entry {
            let mut line = vec![r.date.clone(), fmt_plain_f64(r.kg), fmt_plain_f64(r.price), r.purchase.to_string()];
            for a in &r.amounts {
                line.push(a.to_string());
            }
            line.extend([r.uang_masuk.to_string(), r.harian.to_string(), r.saldo.to_string()]);
            rows.push(line);
        }
    }
    let count = rows.len();
    if !pdf {
        let mut all: Vec<Vec<String>> = Vec::new();
        let mut open = vec!["SALDO AWAL".to_string(), String::new(), String::new(), String::new()];
        open.resize(header.len() - 3, String::new());
        open.extend([String::new(), String::new(), sheet.opening.to_string()]);
        all.push(open);
        all.extend(rows);
        all.push(totals);
        let blocks = vec![(vec!["Ringkasan".into(), "Nilai".into()], vec![
            vec!["Total Berat (kg)".into(), fmt_plain_f64(sheet.total_kg)],
            vec!["Total Pembelian TBS".into(), sheet.total_purchase.to_string()],
            vec!["Total Biaya Harian".into(), sheet.total_expenses.to_string()],
            vec!["Total Uang Masuk".into(), sheet.total_uang_masuk.to_string()],
            vec!["Saldo Akhir".into(), sheet.closing.to_string()],
        ])];
        let csv = csv_text(&header, &all, &blocks);
        let path = write_file(dir, "Timbangan", &detail, period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let mut cols: Vec<PCol> = vec![pc("Tanggal", 1.25, 0), pn("Berat (kg)", 1.4), pn("Harga", 1.7), pn("Jumlah", 2.1)];
    for c in &sheet.columns {
        cols.push(pn(&c.name, 1.85));
    }
    cols.extend([pn("Uang Masuk", 2.0), pn("Harian", 2.1), pn("Saldo", 2.2)]);
    let font = if cols.len() > 13 { 6.7 } else if cols.len() > 10 { 7.2 } else { 7.8 };
    let sub = format!(
        "Periode {}  |  Saldo awal {}  |  Total berat {} kg  |  Pembelian TBS {}  |  Uang masuk {}  |  Saldo akhir {}",
        period_label(period), fmt_rp(sheet.opening), fmt_num(sheet.total_kg), fmt_rp(sheet.total_purchase), fmt_rp(sheet.total_uang_masuk), fmt_rp(sheet.closing)
    );
    let mut doc = TableDoc::new(&format!("BUKU KAS TIMBANGAN {}", sheet.unit.name.to_uppercase()), &sub, cols, font);
    doc.header_row();
    let opening_row: Vec<String> = {
        let mut v = vec!["Saldo awal".to_string(), String::new(), String::new(), String::new()];
        for _ in &sheet.columns {
            v.push(String::new());
        }
        v.extend([String::new(), String::new(), fmt_rp(sheet.opening)]);
        v
    };
    doc.row(&opening_row, true);
    let mut total: i64 = sheet.opening;
    for r in &sheet.rows {
        if !r.has_entry {
            continue;
        }
        let mut line = vec![r.date.clone(), fmt_num(r.kg), fmt_num(r.price), fmt_rp(r.purchase)];
        for a in &r.amounts {
            line.push(if *a == 0 { String::new() } else { fmt_rp(*a) });
        }
        line.extend([fmt_rp(r.uang_masuk), fmt_rp(r.harian), fmt_rp(r.saldo)]);
        doc.row(&line, false);
        total = r.saldo;
    }
    let _ = total;
    doc.rule(0.5, 0.35);
    let mut tline = vec!["TOTAL".to_string(), fmt_num(sheet.total_kg), String::new(), fmt_rp(sheet.total_purchase)];
    for (i, _) in sheet.columns.iter().enumerate() {
        let sum: i64 = sheet.rows.iter().map(|r| r.amounts.get(i).copied().unwrap_or(0)).sum();
        tline.push(fmt_rp(sum));
    }
    tline.extend([fmt_rp(sheet.total_uang_masuk), fmt_rp(sheet.total_harian), fmt_rp(sheet.closing)]);
    doc.row(&tline, true);
    doc.rule(0.8, 0.2);
    let bytes = doc.finish();
    let path = write_file(dir, "Timbangan", &detail, period, "pdf", &bytes)?;
    Ok((path, count))
}

/// Float text for PDFs (Indonesian decimal comma).
fn money_or_blank(v: i64) -> String {
    if v == 0 { String::new() } else { fmt_rp(v) }
}

// ---------------- Penjualan ----------------

struct SaleExport {
    rows: Vec<Value>,
    total_kg: f64,
    total_amount: i64,
}

fn load_sales_for_export(conn: &Connection, period: &str, scope_type: &str, scope_id: i64) -> Res<SaleExport> {
    let mut list = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.date, s.scope_type, s.scope_id, s.kg, s.price, s.amount, COALESCE(d.name, ''), COALESCE(p.name, ''), s.loding_ram FROM sales s LEFT JOIN drivers d ON d.id = s.driver_id LEFT JOIN partners p ON p.id = s.partner_id WHERE substr(s.date, 1, 7) = ?1 AND (?2 = '' OR s.scope_type = ?2) AND (?3 = 0 OR s.scope_id = ?3) ORDER BY s.date, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period, scope_type, scope_id], |r| {
            Ok(json!({
                "date": r.get::<_, String>(1)?, "scopeType": r.get::<_, String>(2)?, "scopeId": r.get::<_, i64>(3)?,
                "kg": r.get::<_, f64>(4)?, "price": r.get::<_, f64>(5)?, "amount": r.get::<_, i64>(6)?,
                "driver": r.get::<_, String>(7)?, "partner": r.get::<_, String>(8)?, "lodingRam": r.get::<_, String>(9)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        list.push(row);
    }
    let mut total_kg = 0.0;
    let mut total_amount = 0i64;
    for r in list.iter_mut() {
        let st = r.get("scopeType").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let sid = r.get("scopeId").and_then(|v| v.as_i64()).unwrap_or(0);
        let name = crate::ops::scope_name(conn, &st, sid);
        r["scopeName"] = json!(name);
        total_kg += r.get("kg").and_then(|v| v.as_f64()).unwrap_or(0.0);
        total_amount += r.get("amount").and_then(|v| v.as_i64()).unwrap_or(0);
    }
    Ok(SaleExport { rows: list, total_kg, total_amount })
}

fn export_penjualan(conn: &Connection, dir: &std::path::Path, b: &Value, pdf: bool, period: &str) -> Res<(String, usize)> {
    let scope_type = jtrim(b, "scopeType");
    let scope_id = jopt_i64(b, "scopeId").unwrap_or(0);
    let data = load_sales_for_export(conn, period, &scope_type, scope_id)?;
    let detail = if scope_id > 0 { crate::ops::scope_name(conn, &scope_type, scope_id) } else { String::new() };
    let count = data.rows.len();
    let header: Vec<String> = ["Tanggal", "Lingkup", "Supir", "Pembeli (SPB)", "Berat (kg)", "Harga", "Jumlah", "Loding Ram"].iter().map(|s| s.to_string()).collect();
    let rows: Vec<Vec<String>> = data
        .rows
        .iter()
        .map(|r| {
            vec![
                jstr(r, "date"),
                jstr(r, "scopeName"),
                jstr(r, "driver"),
                jstr(r, "partner"),
                fmt_plain_f64(jf64(r, "kg")),
                fmt_plain_f64(jf64(r, "price")),
                ji64(r, "amount").to_string(),
                jstr(r, "lodingRam"),
            ]
        })
        .collect();
    let total_row = vec!["TOTAL".to_string(), String::new(), String::new(), String::new(), fmt_plain_f64(data.total_kg), String::new(), data.total_amount.to_string(), String::new()];
    if !pdf {
        let mut all = rows.clone();
        all.push(total_row);
        let csv = csv_text(&header, &all, &[]);
        let path = write_file(dir, "Penjualan", &detail, period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let cols = vec![
        pc("Tanggal", 1.3, 0),
        pc("Lingkup", 2.0, 0),
        pc("Supir", 1.8, 0),
        pc("Pembeli (SPB)", 1.8, 0),
        pn("Berat (kg)", 1.4),
        pn("Harga", 1.6),
        pn("Jumlah", 2.2),
        pc("Loding Ram", 2.0, 0),
    ];
    let sub = format!(
        "Rekap SPB periode {}  |  {} transaksi  |  Total berat {} kg  |  Total penjualan {}",
        period_label(period), count, fmt_num(data.total_kg), fmt_rp(data.total_amount)
    );
    let title = format!("PENJUALAN TBS {}", detail.to_uppercase());
    let mut doc = TableDoc::new(title.trim(), &sub, cols, 8.0);
    doc.header_row();
    for r in &data.rows {
        doc.row(&[
            jstr(r, "date"), jstr(r, "scopeName"), jstr(r, "driver"), jstr(r, "partner"),
            fmt_num(jf64(r, "kg")), fmt_num(jf64(r, "price")), fmt_rp(ji64(r, "amount")), jstr(r, "lodingRam"),
        ], false);
    }
    doc.rule(0.5, 0.35);
    doc.row(&["TOTAL".into(), String::new(), String::new(), String::new(), fmt_num(data.total_kg), String::new(), fmt_rp(data.total_amount), String::new()], true);
    doc.rule(0.8, 0.2);
    let bytes = doc.finish();
    let path = write_file(dir, "Penjualan", &detail, period, "pdf", &bytes)?;
    Ok((path, count))
}

// ---------------- Kas pusat ----------------

fn export_kas(conn: &Connection, dir: &std::path::Path, pdf: bool, period: &str) -> Res<(String, usize)> {
    let sheet = reports::kas_sheet(conn, period)?;
    let count = sheet.rows.len();
    // Debet is one column (dana masuk); kredit is split into one column per pos kas.
    let mut header: Vec<String> = ["Tanggal", "Nama", "Keterangan", "Sumber", "Unit", "Debet"].iter().map(|s| s.to_string()).collect();
    for p in &sheet.pos {
        header.push(format!("Kredit {}", p.name));
    }
    header.push("Saldo".into());
    let mut rows: Vec<Vec<String>> = Vec::new();
    for r in &sheet.rows {
        let mut line = vec![
            r.date.clone(),
            r.person.clone(),
            r.description.clone(),
            r.source.clone(),
            r.unit_name.clone(),
            if r.kind == "masuk" { r.amount.to_string() } else { String::new() },
        ];
        for p in &sheet.pos {
            if r.kind == "keluar" && r.pos_id == p.pos_id {
                line.push(r.amount.to_string());
            } else {
                line.push(String::new());
            }
        }
        line.push(r.saldo.to_string());
        rows.push(line);
    }
    if !pdf {
        let mut blocks = Vec::new();
        let mut pos_rows: Vec<Vec<String>> = sheet.pos.iter().map(|p| vec![p.name.clone(), p.masuk.to_string(), p.keluar.to_string(), (p.masuk - p.keluar).to_string()]).collect();
        pos_rows.push(vec!["TOTAL".into(), sheet.total_masuk.to_string(), sheet.total_keluar.to_string(), (sheet.total_masuk - sheet.total_keluar).to_string()]);
        blocks.push((vec!["Pos Kas".into(), "Masuk".into(), "Keluar".into(), "Neto".into()], pos_rows));
        let mut src_rows: Vec<Vec<String>> = sheet.sources.iter().map(|s| vec![s.name.clone(), s.amount.to_string()]).collect();
        src_rows.push(vec!["TOTAL DANA MASUK".into(), sheet.total_masuk.to_string()]);
        blocks.push((vec!["Sumber Dana Masuk".into(), "Jumlah".into()], src_rows));
        blocks.push((vec!["Ringkasan".into(), "Nilai".into()], vec![
            vec!["Saldo Awal".into(), sheet.opening.to_string()],
            vec!["Total Dana Masuk".into(), sheet.total_masuk.to_string()],
            vec!["Total Pengeluaran".into(), sheet.total_keluar.to_string()],
            vec!["Saldo Akhir".into(), sheet.closing.to_string()],
        ]));
        let mut all: Vec<Vec<String>> = Vec::new();
        let mut open = vec!["SALDO AWAL".to_string(), String::new(), String::new(), String::new(), String::new(), sheet.opening.to_string()];
        for _ in &sheet.pos {
            open.push(String::new());
        }
        open.push(sheet.opening.to_string());
        all.push(open);
        all.extend(rows);
        let mut total = vec!["TOTAL".to_string(), String::new(), String::new(), String::new(), String::new(), sheet.total_masuk.to_string()];
        for p in &sheet.pos {
            total.push(p.keluar.to_string());
        }
        total.push(sheet.closing.to_string());
        all.push(total);
        let csv = csv_text(&header, &all, &blocks);
        let path = write_file(dir, "KasPusat", "", period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let mut cols: Vec<PCol> = vec![
        pc("Tanggal", 1.0, 0),
        pc("Nama", 1.35, 0),
        pc("Keterangan", 3.0, 0),
        pc("Sumber", 1.35, 0),
        pn("Debet", 1.65),
    ];
    for p in &sheet.pos {
        cols.push(pn(&p.name, 1.45));
    }
    cols.push(pn("Saldo", 1.8));
    let font = if sheet.pos.len() > 5 { 6.4 } else { 7.3 };
    let sub = format!(
        "Kas Pusat {}  |  Saldo awal {}  |  Debet (dana masuk) {}  |  Kredit per pos (pengeluaran) {}  |  Saldo akhir {}",
        period_label(period), fmt_rp(sheet.opening), fmt_rp(sheet.total_masuk), fmt_rp(sheet.total_keluar), fmt_rp(sheet.closing)
    );
    let mut doc = TableDoc::new("BUKU KAS PUSAT", &sub, cols, font);
    doc.header_row();
    let mut open_row = vec!["Saldo awal".to_string(), String::new(), String::new(), String::new(), fmt_rp(sheet.opening)];
    for _ in &sheet.pos {
        open_row.push(String::new());
    }
    open_row.push(fmt_rp(sheet.opening));
    doc.row(&open_row, true);
    for r in &sheet.rows {
        let person = if r.unit_name.is_empty() {
            r.person.clone()
        } else if r.person.is_empty() {
            r.unit_name.clone()
        } else {
            format!("{} ({})", r.person, r.unit_name)
        };
        let mut line = vec![
            r.date.clone(),
            person,
            r.description.clone(),
            r.source.clone(),
            if r.kind == "masuk" { fmt_rp(r.amount) } else { String::new() },
        ];
        for p in &sheet.pos {
            if r.kind == "keluar" && r.pos_id == p.pos_id {
                line.push(fmt_rp(r.amount));
            } else {
                line.push(String::new());
            }
        }
        line.push(fmt_rp(r.saldo));
        doc.row(&line, false);
    }
    doc.rule(0.5, 0.35);
    let mut tline = vec!["TOTAL".to_string(), String::new(), String::new(), String::new(), fmt_rp(sheet.total_masuk)];
    for p in &sheet.pos {
        tline.push(fmt_rp(p.keluar));
    }
    tline.push(fmt_rp(sheet.closing));
    doc.row(&tline, true);
    doc.rule(0.8, 0.2);
    doc.heading("RINGKASAN PER POS KAS");
    let mut pcols = vec![pc("Pos Kas", 2.5, 0), pn("Dana Masuk", 2.0), pn("Pengeluaran", 2.0), pn("Neto", 2.2)];
    let _ = &mut pcols;
    doc.cols = pcols;
    doc.widths = {
        let usable = doc.pdf.w - 2.0 * MARGIN;
        let sum: f32 = doc.cols.iter().map(|c| c.weight).sum();
        doc.cols.iter().map(|c| usable * c.weight / sum).collect()
    };
    doc.y -= 14.0;
    let saved_y = doc.y;
    doc.y = saved_y;
    doc.header_row();
    for p in &sheet.pos {
        doc.row(&[p.name.clone(), fmt_rp(p.masuk), fmt_rp(p.keluar), fmt_rp(p.masuk - p.keluar)], false);
    }
    let bytes = doc.finish();
    let path = write_file(dir, "KasPusat", "", period, "pdf", &bytes)?;
    Ok((path, count))
}

// ---------------- Gaji ----------------

pub struct PayrollExportData {
    pub rows: Vec<(String, String, String, i64, i64, f64, i64, i64, i64, i64, String)>,
    pub summary: Vec<(String, i64, i64, i64, i64)>,
    pub total_gross: i64,
    pub total_panjar: i64,
    pub total_net: i64,
}

fn payroll_data(conn: &Connection, period: &str) -> Res<PayrollExportData> {
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare("SELECT name, position, category, base, allowance, hours, rate, gross, panjar, net, note FROM payroll WHERE period = ?1 ORDER BY id")
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(4)?, r.get::<_, f64>(5)?, r.get::<_, i64>(6)?, r.get::<_, i64>(7)?, r.get::<_, i64>(8)?, r.get::<_, i64>(9)?, r.get::<_, String>(10)?))
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    let mut summary: Vec<(String, i64, i64, i64, i64)> = Vec::new();
    for r in &rows {
        let cat = if r.2.is_empty() { "(tanpa kategori)".to_string() } else { r.2.clone() };
        if let Some(slot) = summary.iter_mut().find(|s| s.0 == cat) {
            slot.1 += 1;
            slot.2 += r.7;
            slot.3 += r.8;
            slot.4 += r.9;
        } else {
            summary.push((cat, 1, r.7, r.8, r.9));
        }
    }
    let total_gross = rows.iter().map(|r| r.7).sum();
    let total_panjar = rows.iter().map(|r| r.8).sum();
    let total_net = rows.iter().map(|r| r.9).sum();
    Ok(PayrollExportData { rows, summary, total_gross, total_panjar, total_net })
}

fn export_gaji(conn: &Connection, dir: &std::path::Path, pdf: bool, period: &str) -> Res<(String, usize)> {
    let data = payroll_data(conn, period)?;
    let count = data.rows.len();
    let header: Vec<String> = ["Nama", "Jabatan", "Kategori", "Gaji Pokok", "Tunjangan", "Jam Kerja", "Tarif/Jam", "Bruto", "Panjar", "Terima Bersih", "Keterangan"].iter().map(|s| s.to_string()).collect();
    let rows: Vec<Vec<String>> = data
        .rows
        .iter()
        .map(|r| vec![r.0.clone(), r.1.clone(), r.2.clone(), r.3.to_string(), r.4.to_string(), fmt_plain_f64(r.5), r.6.to_string(), r.7.to_string(), r.8.to_string(), r.9.to_string(), r.10.clone()])
        .collect();
    if !pdf {
        let mut all = rows.clone();
        all.push(vec!["TOTAL".into(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), data.total_gross.to_string(), data.total_panjar.to_string(), data.total_net.to_string(), String::new()]);
        let block_rows: Vec<Vec<String>> = data.summary.iter().map(|s| vec![s.0.clone(), s.1.to_string(), s.2.to_string(), s.3.to_string(), s.4.to_string()]).collect();
        let blocks = vec![(vec!["Kategori".into(), "Jumlah Orang".into(), "Bruto".into(), "Panjar".into(), "Terima Bersih".into()], block_rows)];
        let csv = csv_text(&header, &all, &blocks);
        let path = write_file(dir, "Gaji", "", period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let cols = vec![
        pc("Nama", 2.0, 0),
        pc("Jabatan", 1.7, 0),
        pc("Kategori", 1.3, 0),
        pn("Gaji Pokok", 1.6),
        pn("Tunjangan", 1.5),
        pn("Jam", 0.7),
        pn("Tarif/Jam", 1.2),
        pn("Bruto", 1.6),
        pn("Panjar", 1.5),
        pn("Terima Bersih", 1.7),
        pc("Keterangan", 2.0, 0),
    ];
    let sub = format!(
        "Rekap gaji periode {}  |  {} orang  |  Bruto {}  |  Panjar {}  |  Terima bersih {}",
        period_label(period), count, fmt_rp(data.total_gross), fmt_rp(data.total_panjar), fmt_rp(data.total_net)
    );
    let mut doc = TableDoc::new("RINCIAN GAJI BULANAN", &sub, cols, 7.8);
    doc.header_row();
    for r in &data.rows {
        doc.row(&[
            r.0.clone(), r.1.clone(), r.2.clone(), fmt_rp(r.3), fmt_rp(r.4), if r.5 > 0.0 { fmt_num(r.5) } else { String::new() },
            money_or_blank(r.6), fmt_rp(r.7), fmt_rp(r.8), fmt_rp(r.9), r.10.clone(),
        ], false);
    }
    doc.rule(0.5, 0.35);
    doc.row(&["TOTAL".into(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), fmt_rp(data.total_gross), fmt_rp(data.total_panjar), fmt_rp(data.total_net), String::new()], true);
    doc.rule(0.8, 0.2);
    doc.heading("REKAP PER KATEGORI");
    doc.cols = vec![pc("Kategori", 2.4, 0), pn("Orang", 0.9), pn("Bruto", 2.0), pn("Panjar", 2.0), pn("Terima Bersih", 2.2)];
    doc.widths = {
        let usable = doc.pdf.w - 2.0 * MARGIN;
        let sum: f32 = doc.cols.iter().map(|c| c.weight).sum();
        doc.cols.iter().map(|c| usable * c.weight / sum).collect()
    };
    doc.y -= 14.0;
    doc.header_row();
    for s in &data.summary {
        doc.row(&[s.0.clone(), s.1.to_string(), fmt_rp(s.2), fmt_rp(s.3), fmt_rp(s.4)], false);
    }
    let bytes = doc.finish();
    let path = write_file(dir, "Gaji", "", period, "pdf", &bytes)?;
    Ok((path, count))
}

// ---------------- Laba per lingkup ----------------

fn export_laba(conn: &Connection, dir: &std::path::Path, pdf: bool, period: &str) -> Res<(String, usize)> {
    let scopes = reports::scope_rows(conn, period)?;
    let count = scopes.len();
    let header: Vec<String> = ["Lingkup", "Unit", "Penjualan TBS", "Pembelian TBS", "Buah Kebun Neto", "Biaya Harian", "Biaya Bulanan", "Total Biaya", "Laba", "Margin", "Berat Keluar (kg)", "Berat Masuk (kg)", "Selisih (kg)"].iter().map(|s| s.to_string()).collect();
    let rows: Vec<Vec<String>> = scopes
        .iter()
        .map(|s| {
            vec![
                s.name.clone(), s.members.join(", "), s.revenue.to_string(), s.purchase_tbs.to_string(), s.garden_net.to_string(),
                s.daily_expenses.to_string(), s.monthly_total.to_string(), s.total_cost.to_string(), s.profit.to_string(),
                s.margin.map(|m| format!("{:.2}", m * 100.0)).unwrap_or_default(), fmt_plain_f64(s.kg_keluar), fmt_plain_f64(s.kg_masuk), fmt_plain_f64(s.selisih_kg),
            ]
        })
        .collect();
    let sum = |f: fn(&reports::ScopeRow) -> i64| -> i64 { scopes.iter().map(f).sum() };
    let total_row = vec![
        "TOTAL".to_string(), String::new(), sum(|s| s.revenue).to_string(), sum(|s| s.purchase_tbs).to_string(), sum(|s| s.garden_net).to_string(),
        sum(|s| s.daily_expenses).to_string(), sum(|s| s.monthly_total).to_string(), sum(|s| s.total_cost).to_string(), sum(|s| s.profit).to_string(), String::new(),
        fmt_plain_f64(scopes.iter().map(|s| s.kg_keluar).sum()), fmt_plain_f64(scopes.iter().map(|s| s.kg_masuk).sum()), fmt_plain_f64(scopes.iter().map(|s| s.selisih_kg).sum()),
    ];
    if !pdf {
        let mut all = rows.clone();
        all.push(total_row);
        // Rincian biaya per lingkup as a second block.
        let mut detail_rows: Vec<Vec<String>> = Vec::new();
        for s in &scopes {
            for l in &s.daily_expense_lines {
                detail_rows.push(vec![s.name.clone(), "Biaya harian".into(), l.name.clone(), l.amount.to_string()]);
            }
            for m in &s.monthly_lines {
                detail_rows.push(vec![s.name.clone(), "Biaya bulanan".into(), m.name.clone(), m.amount.to_string()]);
            }
        }
        let blocks = vec![(vec!["Lingkup".into(), "Kelompok".into(), "Nama Biaya".into(), "Jumlah".into()], detail_rows)];
        let csv = csv_text(&header, &all, &blocks);
        let path = write_file(dir, "Laba", "", period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let cols = vec![
        pc("Lingkup", 2.2, 0),
        pn("Penjualan", 2.0),
        pn("Pembelian TBS", 2.0),
        pn("Buah Kebun", 1.8),
        pn("Biaya Harian", 1.8),
        pn("Biaya Bulanan", 1.8),
        pn("Total Biaya", 2.0),
        pn("Laba", 2.0),
        pn("Margin", 1.0),
        pn("Selisih kg", 1.3),
    ];
    let sub = format!(
        "Laba per unit dan grup periode {}  |  Penjualan {}  |  Total biaya {}  |  Laba {}",
        period_label(period), fmt_rp(sum(|s| s.revenue)), fmt_rp(sum(|s| s.total_cost)), fmt_rp(sum(|s| s.profit))
    );
    let mut doc = TableDoc::new("LAPORAN LABA PER UNIT DAN GRUP", &sub, cols, 8.0);
    doc.header_row();
    for s in &scopes {
        doc.row(&[
            s.name.clone(), fmt_rp(s.revenue), fmt_rp(s.purchase_tbs), fmt_rp(s.garden_net), fmt_rp(s.daily_expenses), fmt_rp(s.monthly_total),
            fmt_rp(s.total_cost), fmt_rp(s.profit), s.margin.map(|m| format!("{:.1}%", m * 100.0)).unwrap_or_else(|| "-".into()), format!("{} ({})", fmt_num(s.selisih_kg), s.members.join(", ")),
        ], false);
    }
    doc.rule(0.5, 0.35);
    doc.row(&["TOTAL".into(), fmt_rp(sum(|s| s.revenue)), fmt_rp(sum(|s| s.purchase_tbs)), fmt_rp(sum(|s| s.garden_net)), fmt_rp(sum(|s| s.daily_expenses)), fmt_rp(sum(|s| s.monthly_total)), fmt_rp(sum(|s| s.total_cost)), fmt_rp(sum(|s| s.profit)), String::new(), fmt_num(scopes.iter().map(|s| s.selisih_kg).sum())], true);
    doc.rule(0.8, 0.2);
    doc.heading("RINCIAN BIAYA HARIAN DAN BULANAN");
    doc.cols = vec![pc("Lingkup", 2.2, 0), pc("Kelompok", 1.6, 0), pc("Nama Biaya", 3.4, 0), pn("Jumlah", 2.0)];
    doc.widths = {
        let usable = doc.pdf.w - 2.0 * MARGIN;
        let sum: f32 = doc.cols.iter().map(|c| c.weight).sum();
        doc.cols.iter().map(|c| usable * c.weight / sum).collect()
    };
    doc.y -= 14.0;
    doc.header_row();
    for s in &scopes {
        for l in &s.daily_expense_lines {
            doc.row(&[s.name.clone(), "Biaya harian".into(), l.name.clone(), fmt_rp(l.amount)], false);
        }
        for m in &s.monthly_lines {
            doc.row(&[s.name.clone(), "Biaya bulanan".into(), m.name.clone(), fmt_rp(m.amount)], false);
        }
    }
    let bytes = doc.finish();
    let path = write_file(dir, "Laba", "", period, "pdf", &bytes)?;
    Ok((path, count))
}

// ---------------- Jurnal otomatis ----------------

fn export_jurnal(conn: &Connection, dir: &std::path::Path, pdf: bool, period: &str) -> Res<(String, usize)> {
    let mut rows = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT e.date, e.source_type, e.description, a.code, a.name, l.debit, l.credit, l.memo FROM journal_entries e JOIN journal_lines l ON l.entry_id = e.id JOIN accounts a ON a.id = l.account_id WHERE e.period = ?1 ORDER BY e.date, e.id, l.id",
        )
        .map_err(|e| e.to_string())?;
    let rs = stmt
        .query_map(params![period], |r| {
            Ok(vec![
                r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?.to_string(), r.get::<_, i64>(6)?.to_string(), r.get::<_, String>(7)?,
            ])
        })
        .map_err(|e| e.to_string())?;
    for row in rs.flatten() {
        rows.push(row);
    }
    let count = rows.len();
    let header: Vec<String> = ["Tanggal", "Sumber", "Uraian", "Kode Akun", "Nama Akun", "Debit", "Kredit", "Memo"].iter().map(|s| s.to_string()).collect();
    if !pdf {
        let csv = csv_text(&header, &rows, &[]);
        let path = write_file(dir, "Jurnal", "", period, "csv", csv.as_bytes())?;
        return Ok((path, count));
    }
    let cols = vec![pc("Tanggal", 1.3, 0), pc("Sumber", 1.3, 0), pc("Uraian", 2.6, 0), pc("Akun", 2.2, 0), pn("Debit", 1.8), pn("Kredit", 1.8), pc("Memo", 2.4, 0)];
    let sub = format!("Jurnal otomatis periode {}  |  {} baris jurnal", period_label(period), count);
    let mut doc = TableDoc::new("JURNAL UMUM OTOMATIS", &sub, cols, 7.8);
    doc.header_row();
    for r in &rows {
        doc.row(&[r[0].clone(), r[1].clone(), r[2].clone(), format!("{} {}", r[3], r[4]), r[5].clone(), r[6].clone(), r[7].clone()], false);
    }
    let bytes = doc.finish();
    let path = write_file(dir, "Jurnal", "", period, "pdf", &bytes)?;
    Ok((path, count))
}

// ---------------- Entry point ----------------

pub fn dispatch(conn: &Connection, route: &str, b: &Value, dir: &std::path::Path) -> Option<Res<Value>> {
    if route != "/laporan/export" {
        return None;
    }
    Some(export(conn, b, dir))
}

fn export(conn: &Connection, b: &Value, dir: &std::path::Path) -> Res<Value> {
    let kind = jtrim(b, "kind");
    let format = jtrim(b, "format").to_lowercase();
    if format != "csv" && format != "pdf" {
        return Err("Format ekspor harus csv atau pdf.".into());
    }
    let pdf = format == "pdf";
    let period = norm_period(&jstr(b, "period"));
    let (path, count) = match kind.as_str() {
        "timbangan" => export_timbangan(conn, dir, b, pdf, &period)?,
        "penjualan" => export_penjualan(conn, dir, b, pdf, &period)?,
        "kas" => export_kas(conn, dir, pdf, &period)?,
        "gaji" => export_gaji(conn, dir, pdf, &period)?,
        "laba" => export_laba(conn, dir, pdf, &period)?,
        "jurnal" => export_jurnal(conn, dir, pdf, &period)?,
        _ => return Err("Jenis laporan ekspor tidak dikenal.".into()),
    };
    Ok(json!({"path": path, "rows": count, "format": format, "kind": kind, "period": period}))
}
