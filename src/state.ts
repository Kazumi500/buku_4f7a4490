// App-wide reactive state and small async helpers.
import { effect, setColorScheme, signal, untracked } from "nsh";
import { call, type Bootstrap, type ExportResult } from "./api";

export type PageId = "ringkasan" | "timbangan" | "penjualan" | "kas" | "gaji" | "laporan" | "tutup" | "master";

export const page = signal<PageId>("ringkasan");
export const period = signal<string>("");
export const boot = signal<Bootstrap | null>(null);
export const refresh = signal(0);
export const scheme = signal<"light" | "dark">("light");

export interface ToastMsg {
  id: number;
  text: string;
  kind: "ok" | "err";
}
export const toast = signal<ToastMsg | null>(null);
let toastSeq = 0;

export function notify(text: string, kind: "ok" | "err" = "ok") {
  const id = ++toastSeq;
  toast.set({ id, text, kind });
  setTimeout(() => {
    const t = toast();
    if (t && t.id === id) toast.set(null);
  }, kind === "err" ? 6000 : 3800);
}

export interface ExportNote {
  id: number;
  label: string;
  path: string;
}
export const exports = signal<ExportNote[]>([]);
let exportSeq = 0;

/** Runs a mutation, reports the outcome as a toast, and refreshes every query on success. */
export async function run<T>(work: () => Promise<T>, okText?: string): Promise<T | null> {
  try {
    const v = await work();
    if (okText) notify(okText, "ok");
    refresh.update((n) => n + 1);
    return v;
  } catch (e: any) {
    notify(e && e.message ? e.message : String(e), "err");
    return null;
  }
}

/** Runs a report export and keeps the saved path on screen. */
export async function runExport(kind: string, format: "csv" | "pdf", extra: any, label: string): Promise<ExportResult | null> {
  const res = await run(() => call<ExportResult>("/laporan/export", { kind, period: period(), format, ...extra }));
  if (res) {
    const note: ExportNote = { id: ++exportSeq, label: `${label} (${format.toUpperCase()})`, path: res.path };
    exports.update((list) => [note, ...list].slice(0, 6));
    notify(`Ekspor tersimpan: ${res.path}`, "ok");
  }
  return res;
}

/** Loads data for the current period and refresh counter; reloads when those change. */
export function query<T>(deps: () => unknown, load: () => Promise<T>) {
  const data = signal<T | null>(null);
  const error = signal("");
  const loading = signal(true);
  const version = signal(0);
  let seq = 0;
  effect(() => {
    deps();
    refresh();
    version();
    const mine = ++seq;
    // Defer the loading flag so the effect body never writes a signal while it runs.
    queueMicrotask(() => {
      if (mine === seq) loading.set(true);
    });
    untracked(load)
      .then((v) => {
        if (mine === seq) {
          data.set(v);
          error.set("");
          loading.set(false);
        }
      })
      .catch((e: any) => {
        if (mine === seq) {
          error.set(e && e.message ? e.message : String(e));
          loading.set(false);
        }
      });
  });
  return { data, error, loading, reload: () => version.update((n) => n + 1) };
}

/** Applies the chosen appearance and remembers it for the next launch. */
export function applyScheme(next: "light" | "dark") {
  scheme.set(next);
  setColorScheme(next);
  call("/pref/save", { theme: next }).catch(() => {});
}

/** Applies the stored appearance without writing it back. */
export function initScheme(next: string) {
  const s = next === "dark" ? "dark" : "light";
  scheme.set(s);
  setColorScheme(s);
}

/** Re-reads master data after a master change, keeping the current period and theme. */
export async function reloadBoot() {
  const b = await call<Bootstrap>("/bootstrap");
  boot.set(b);
  if (!period()) period.set(b.defaultPeriod);
}

export function bootUnitName(id: number): string {
  const b = boot();
  const u = b ? b.units.find((x) => x.id === id) : null;
  return u ? u.name : "";
}

export function errText(e: any): string {
  return e && e.message ? e.message : String(e);
}
