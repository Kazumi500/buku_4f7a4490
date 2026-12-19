//! A small PDF writer for printable reports (A4, Helvetica core fonts).
//! No external crates: reports are drawn with text, rules and table headers.

pub struct Pdf {
    pub w: f32,
    pub h: f32,
    pages: Vec<Vec<u8>>,
    cur: Vec<u8>,
}

impl Pdf {
    /// A new document. Landscape A4 is 842 x 595 points, portrait is 595 x 842.
    pub fn new(landscape: bool) -> Self {
        let (w, h) = if landscape { (842.0, 595.0) } else { (595.0, 842.0) };
        Pdf { w, h, pages: Vec::new(), cur: Vec::new() }
    }

    /// Finishes the current page and starts a new one.
    pub fn new_page(&mut self) {
        if !self.cur.is_empty() {
            let old = std::mem::take(&mut self.cur);
            self.pages.push(old);
        }
    }

    fn py(&self, y_top: f32) -> f32 {
        self.h - y_top
    }

    pub fn text(&mut self, x: f32, y_top_baseline: f32, size: f32, bold: bool, s: &str) {
        if s.is_empty() {
            return;
        }
        let font = if bold { "/F2" } else { "/F1" };
        let cmd = format!(
            "BT {} {} Tf 1 0 0 1 {:.2} {:.2} Tm ({}) Tj ET\n",
            font,
            size,
            x,
            self.py(y_top_baseline),
            pdf_escape(s)
        );
        self.cur.extend_from_slice(cmd.as_bytes());
    }

    pub fn text_right(&mut self, x_right: f32, y_top_baseline: f32, size: f32, bold: bool, s: &str) {
        let w = text_width(s, size, bold);
        self.text(x_right - w, y_top_baseline, size, bold, s);
    }

    pub fn text_center(&mut self, x_center: f32, y_top_baseline: f32, size: f32, bold: bool, s: &str) {
        let w = text_width(s, size, bold);
        self.text(x_center - w / 2.0, y_top_baseline, size, bold, s);
    }

    pub fn hline(&mut self, x1: f32, x2: f32, y_top: f32, width: f32, gray: f32) {
        let y = self.py(y_top);
        let cmd = format!("{gray} G {width} w {x1:.2} {y:.2} m {x2:.2} {y:.2} l S 0 G\n");
        self.cur.extend_from_slice(cmd.as_bytes());
    }

    pub fn vline(&mut self, x: f32, y1_top: f32, y2_top: f32, width: f32, gray: f32) {
        let cmd = format!(
            "{gray} G {width} w {x:.2} {:.2} m {x:.2} {:.2} l S 0 G\n",
            self.py(y1_top),
            self.py(y2_top)
        );
        self.cur.extend_from_slice(cmd.as_bytes());
    }

    pub fn fill_rect(&mut self, x: f32, y_top: f32, w: f32, h: f32, gray: f32) {
        let y = self.py(y_top + h);
        let cmd = format!("{gray} g {x:.2} {y:.2} {w:.2} {h:.2} re f 0 g\n");
        self.cur.extend_from_slice(cmd.as_bytes());
    }

    pub fn finish(mut self, title: &str) -> Vec<u8> {
        self.new_page();
        if self.pages.is_empty() {
            self.pages.push(Vec::new());
        }
        let n = self.pages.len();
        // Object numbers: 1 catalog, 2 pages, 3 font F1, 4 font F2, 5.. pages and contents.
        let page_obj = |i: usize| 5 + i * 2;
        let content_obj = |i: usize| 6 + i * 2;
        let mut objs: Vec<Vec<u8>> = Vec::new();
        objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", page_obj(i))).collect();
        objs.push(format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).into_bytes());
        objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
        objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
        for (i, page) in self.pages.iter().enumerate() {
            let head = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.0} {:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                self.w, self.h, content_obj(i)
            );
            objs.push(head.into_bytes());
            let mut stream = Vec::new();
            stream.extend_from_slice(format!("<< /Length {} >>\nstream\n", page.len()).as_bytes());
            stream.extend_from_slice(page);
            stream.extend_from_slice(b"endstream");
            objs.push(stream);
        }
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets: Vec<usize> = Vec::new();
        for (i, obj) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            out.extend_from_slice(obj);
            out.extend_from_slice(b"\nendobj\n");
        }
        let xref_at = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", objs.len() + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for off in &offsets {
            out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        let title16 = pdf_escape(title);
        out.extend_from_slice(
            format!("trailer\n<< /Size {} /Root 1 0 R /Info << /Title ({}) /Producer (Buku) >> >>\nstartxref\n{xref_at}\n%%EOF\n", objs.len() + 1, title16).as_bytes(),
        );
        out
    }
}

fn pdf_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\n' | '\r' | '\t' => out.push(' '),
            c if (c as u32) < 127 && (c as u32) >= 32 => out.push(c),
            c if (c as u32) <= 255 => out.push_str(&format!("\\{:03o}", c as u32)),
            _ => out.push('?'),
        }
    }
    out
}

/// Approximate Helvetica text width in points at `size` (close enough for table layout).
pub fn text_width(s: &str, size: f32, bold: bool) -> f32 {
    let mut em = 0.0f32;
    for ch in s.chars() {
        em += match ch {
            ' ' => 0.278,
            '0'..='9' => 0.556,
            '.' | ',' | ':' | ';' | '/' | '-' | '|' => 0.3,
            'i' | 'l' | 'j' | 'I' | '!' | '\'' => 0.26,
            'f' | 't' | 'r' | '(' | ')' | '[' | ']' => 0.35,
            'm' | 'w' | 'M' | 'W' => 0.86,
            'A'..='Z' => 0.68,
            'a'..='z' => 0.53,
            _ => 0.56,
        };
    }
    em * size * if bold { 1.05 } else { 1.0 }
}

/// Truncates text with an ellipsis so it fits in `max_w` points.
pub fn fit_text(s: &str, max_w: f32, size: f32, bold: bool) -> String {
    if text_width(s, size, bold) <= max_w {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let candidate = format!("{out}{ch}...");
        if text_width(&candidate, size, bold) > max_w {
            break;
        }
        out.push(ch);
    }
    format!("{out}...")
}
