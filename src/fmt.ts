// Number, money, date and period formatting for Indonesian bookkeeping.

export const MONTHS = [
  "Januari", "Februari", "Maret", "April", "Mei", "Juni",
  "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];
export const MONTHS_SHORT = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

/** Rp1.234.567, negative as -Rp1.234.567. */
export function fmtRp(n: number): string {
  const neg = n < 0;
  const v = Math.abs(Math.round(Number.isFinite(n) ? n : 0));
  const digits = String(v);
  let out = "";
  for (let i = 0; i < digits.length; i++) {
    if (i > 0 && (digits.length - i) % 3 === 0) out += ".";
    out += digits[i];
  }
  return (neg ? "-Rp" : "Rp") + out;
}

/** Plain number with thousand dots and up to `dec` decimals (comma decimal mark). */
export function fmtNum(n: number, dec = 2): string {
  const v = Number.isFinite(n) ? n : 0;
  const neg = v < 0;
  const abs = Math.abs(v);
  const factor = Math.pow(10, dec);
  const rounded = Math.round(abs * factor) / factor;
  const whole = Math.floor(rounded);
  let digits = String(whole);
  let out = "";
  for (let i = 0; i < digits.length; i++) {
    if (i > 0 && (digits.length - i) % 3 === 0) out += ".";
    out += digits[i];
  }
  const frac = Math.round((rounded - whole) * factor);
  if (frac > 0) out += "," + String(frac).padStart(dec, "0").replace(/0+$/, "");
  return (neg ? "-" : "") + out;
}

export function fmtKg(n: number): string {
  return fmtNum(n, 2) + " kg";
}

/** Input text for a numeric value: grouped thousands and comma decimals, "" for zero. */
export function numText(n: number | null | undefined): string {
  if (n === null || n === undefined || !Number.isFinite(n) || n === 0) return "";
  return fmtNum(n, 4);
}

/**
 * Formats typed digits with a dot every three places, e.g. "1234567" becomes
 * "1.234.567". A leading minus and a comma decimal (when allowed) are kept so
 * the field stays editable while the user types.
 */
export function groupNumInput(s: string, allowDecimal = true): string {
  const raw = (s || "").trimStart();
  const neg = raw.startsWith("-");
  let t = raw.replace(/[^0-9,]/g, "");
  if (!allowDecimal) {
    t = t.replace(/,/g, "");
  } else {
    const i = t.indexOf(",");
    if (i >= 0) t = t.slice(0, i) + "," + t.slice(i + 1).replace(/,/g, "");
  }
  const comma = t.indexOf(",");
  const intRaw = comma >= 0 ? t.slice(0, comma) : t;
  const frac = comma >= 0 ? t.slice(comma + 1) : "";
  const intDigits = intRaw.replace(/^0+(?=\d)/, "");
  let grouped = "";
  for (let i = 0; i < intDigits.length; i++) {
    if (i > 0 && (intDigits.length - i) % 3 === 0) grouped += ".";
    grouped += intDigits[i];
  }
  let out = grouped;
  if (comma >= 0) out = (grouped || "0") + "," + frac;
  return (neg ? "-" : "") + out;
}

/** Whole-rupiah fields: grouping dots only. */
export function groupMoneyInput(s: string): string {
  return groupNumInput(s, false);
}

/** Parses a typed number: "7000", "7.000", "7000,5", "7.000,5". Dots are thousands separators. */
export function parseNum(s: string): number {
  let t = (s || "").trim().replace(/\s/g, "").replace(/^Rp/i, "");
  if (!t) return 0;
  const neg = t.startsWith("-");
  t = t.replace(/^-/, "");
  t = t.replace(/\./g, "").replace(",", ".");
  const v = Number(t);
  if (!Number.isFinite(v)) return 0;
  return neg ? -v : v;
}

/** Whole rupiah from a typed amount: strips "Rp", spaces and dots. */
export function parseMoney(s: string): number {
  const t = (s || "").trim();
  if (!t) return 0;
  const neg = t.startsWith("-");
  const digits = t.replace(/[^0-9]/g, "");
  if (!digits) return 0;
  const v = parseInt(digits, 10);
  return neg ? -v : v;
}

export function todayISO(): string {
  const d = new Date();
  return isoOf(d);
}

export function isoOf(d: Date): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

/** "2026-05-05" becomes "05/05/2026". */
export function fmtDate(iso: string): string {
  if (!iso || iso.length < 10) return iso || "";
  return `${iso.slice(8, 10)}/${iso.slice(5, 7)}/${iso.slice(0, 4)}`;
}

/** "05/05/2026" becomes "2026-05-05"; null when it is not a real date. */
export function parseDateInput(s: string): string | null {
  const m = (s || "").trim().match(/^(\d{1,2})[\/\-.](\d{1,2})[\/\-.](\d{4})$/);
  if (!m) return null;
  const day = parseInt(m[1], 10);
  const mon = parseInt(m[2], 10);
  const year = parseInt(m[3], 10);
  if (mon < 1 || mon > 12 || day < 1) return null;
  const dim = new Date(year, mon, 0).getDate();
  if (day > dim) return null;
  return `${year}-${String(mon).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

export function periodOf(iso: string): string {
  return (iso || "").slice(0, 7);
}

/** "2026-05" becomes "Mei 2026". */
export function periodLabel(period: string): string {
  if (!period || period.length < 7) return period || "";
  const y = period.slice(0, 4);
  const m = parseInt(period.slice(5, 7), 10);
  return `${MONTHS[(m - 1 + 12) % 12] || ""} ${y}`;
}

export function periodShort(period: string): string {
  if (!period || period.length < 7) return period || "";
  const m = parseInt(period.slice(5, 7), 10);
  return `${MONTHS_SHORT[(m - 1 + 12) % 12]} ${period.slice(2, 4)}`;
}

export function addMonths(period: string, delta: number): string {
  const y = parseInt(period.slice(0, 4), 10);
  const m = parseInt(period.slice(5, 7), 10) - 1 + delta;
  const ny = y + Math.floor(m / 12);
  const nm = ((m % 12) + 12) % 12 + 1;
  return `${String(ny).padStart(4, "0")}-${String(nm).padStart(2, "0")}`;
}

export function daysInMonth(period: string): number {
  const y = parseInt(period.slice(0, 4), 10);
  const m = parseInt(period.slice(5, 7), 10);
  return new Date(y, m, 0).getDate();
}

export function lastDay(period: string): string {
  return `${period}-${String(daysInMonth(period)).padStart(2, "0")}`;
}

/** Default date for a new entry in `period`: today if it falls in that month, else the 1st. */
export function defaultEntryDate(period: string): string {
  const t = todayISO();
  return periodOf(t) === period ? t : `${period}-01`;
}

export function pct(n: number | null | undefined): string {
  if (n === null || n === undefined || !Number.isFinite(n)) return "-";
  return (n * 100).toFixed(1).replace(".", ",") + "%";
}

export function marginText(margin: number | null): string {
  return margin === null ? "-" : pct(margin);
}

/** Compact rupiah for tight chart labels: Rp21,7 jt, Rp1,2 M. */
export function fmtRpShort(n: number): string {
  const a = Math.abs(n);
  const s = n < 0 ? "-" : "";
  if (a >= 1e9) return s + "Rp" + (a / 1e9).toFixed(1).replace(".", ",") + " M";
  if (a >= 1e6) return s + "Rp" + (a / 1e6).toFixed(1).replace(".", ",") + " jt";
  if (a >= 1e4) return s + "Rp" + Math.round(a / 1e3) + " rb";
  return fmtRp(n);
}
