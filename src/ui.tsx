// Shared UI pieces for Buku: ledger paper surfaces, dense tables, pickers and modal dialogs.
// Token reads live inside style functions called from JSX so a theme switch repaints live.
import { Overlay, Scroll, signal, Text, token, View, type JSX } from "nsh";
import { Button, Input } from "nsh/base";
import { addMonths, daysInMonth, fmtDate, groupMoneyInput, groupNumInput, parseDateInput, periodLabel, todayISO } from "./fmt";
import { MONO, SANS } from "./fonts";

export const C = {
  bg: () => token("background"),
  ink: () => token("foreground"),
  card: () => token("card"),
  cardInk: () => token("card-foreground"),
  muted: () => token("muted"),
  mutedInk: () => token("muted-foreground"),
  border: () => token("border"),
  input: () => token("input"),
  primary: () => token("primary"),
  primaryInk: () => token("primary-foreground"),
  secondary: () => token("secondary"),
  secondaryInk: () => token("secondary-foreground"),
  accent: () => token("accent"),
  accentInk: () => token("accent-foreground"),
  destructive: () => token("destructive"),
  destructiveInk: () => token("destructive-foreground"),
  ring: () => token("ring"),
  sidebar: () => token("sidebar"),
  sidebarInk: () => token("sidebar-foreground"),
  sidebarAccent: () => token("sidebar-accent"),
  sidebarBorder: () => token("sidebar-border"),
};

export const R = () => token("radius");

function focusRing(): any {
  return { outlineWidth: 2, outlineColor: C.accent(), outlineOffset: 1 };
}

// ---------- Buttons ----------

export type BtnKind = "primary" | "secondary" | "ghost" | "danger" | "link";

function btnFg(kind: BtnKind): string {
  if (kind === "primary") return C.primaryInk();
  if (kind === "danger") return C.destructive();
  if (kind === "ghost" || kind === "link") return C.ink();
  return C.cardInk();
}

function btnStyle(kind: BtnKind, small: boolean | undefined, disabled: boolean | undefined, selected: boolean | undefined): any {
  const bg =
    kind === "primary" ? C.primary() :
    kind === "secondary" ? (selected ? C.secondary() : C.card()) :
    "transparent";
  const bd =
    kind === "primary" ? C.primary() :
    kind === "danger" ? C.destructive() :
    kind === "secondary" ? (selected ? C.primary() : C.input()) :
    "transparent";
  return {
    backgroundColor: bg,
    borderWidth: 1,
    borderColor: bd,
    borderRadius: R() + 1,
    paddingHorizontal: small ? 8 : 11,
    paddingVertical: small ? 4 : 6,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 5,
    opacity: disabled ? 0.45 : 1,
  };
}

export function Btn(props: {
  label: string;
  onPress: () => void;
  kind?: BtnKind;
  disabled?: boolean;
  testID?: string;
  small?: boolean;
  selected?: boolean;
  busy?: boolean;
  accessibilityLabel?: string;
}) {
  return (
    <Button
      onPress={() => props.onPress()}
      disabled={props.disabled}
      testID={props.testID}
      selected={props.selected}
      busy={props.busy}
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      style={btnStyle(props.kind || "secondary", props.small, props.disabled, props.selected)}
      hoverStyle={{ opacity: props.disabled ? 0.45 : 0.85 }}
      activeStyle={{ opacity: props.disabled ? 0.45 : 0.7 }}
      focusVisibleStyle={focusRing()}
    >
      <Text
        style={{
          fontFamily: SANS,
          fontSize: props.small ? 11.5 : 12.5,
          fontWeight: "600",
          color: btnFg(props.kind || "secondary"),
          letterSpacing: 0.1,
          textDecorationLine: props.kind === "link" ? "underline" : "none",
        }}
      >
        {props.label}
      </Text>
    </Button>
  );
}

// ---------- Inputs ----------

export function inputStyle(opts: { mono?: boolean; align?: "left" | "right"; multiline?: boolean; disabled?: boolean }): any {
  return {
    height: opts.multiline ? undefined : 32,
    minHeight: opts.multiline ? 64 : undefined,
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.input(),
    borderRadius: R(),
    paddingHorizontal: 8,
    paddingVertical: opts.multiline ? 7 : 0,
    fontSize: 12.5,
    lineHeight: 18,
    fontFamily: opts.mono ? MONO : SANS,
    color: C.ink(),
    placeholderColor: C.mutedInk(),
    caretColor: C.ink(),
    textAlign: opts.align === "right" ? "right" : "left",
    opacity: opts.disabled ? 0.5 : 1,
  };
}

export function TInput(props: {
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  testID?: string;
  mono?: boolean;
  numeric?: boolean;
  /** Group typed digits with thousand dots; "money" drops commas, "num" keeps a comma decimal. */
  format?: "num" | "money";
  width?: any;
  flex?: number;
  height?: number;
  onSubmit?: () => void;
  autoFocus?: boolean;
  readonly?: boolean;
  multiline?: boolean;
  lines?: number;
  accessibilityLabel?: string;
  align?: "left" | "right";
  disabled?: boolean;
}) {
  const group = props.format || (props.numeric ? "num" : undefined);
  return (
    <Input
      value={props.value}
      onChange={({ value }) => {
        if (group === "money") props.onChange(groupMoneyInput(value));
        else if (group === "num") props.onChange(groupNumInput(value));
        else props.onChange(value);
      }}
      onSubmit={() => { if (props.onSubmit) props.onSubmit(); }}
      placeholder={props.placeholder ?? ""}
      testID={props.testID}
      autoFocus={props.autoFocus}
      readonly={props.readonly}
      multiline={props.multiline}
      keyboardType={props.numeric ? "decimal-pad" : "default"}
      selectTextOnFocus={props.numeric ? true : undefined}
      accessibilityLabel={props.accessibilityLabel ?? props.placeholder}
      style={{
        ...inputStyle({ mono: props.mono, align: props.align, multiline: props.multiline, disabled: props.disabled }),
        width: props.width,
        flex: props.flex,
        height: props.height ?? (props.multiline ? undefined : 32),
        minHeight: props.lines ? props.lines * 20 + 14 : (props.multiline ? 64 : undefined),
      }}
    />
  );
}

export function Field(props: { label: string; hint?: string; children: any; width?: any; flex?: number }) {
  return (
    <View style={{ gap: 4, width: props.width, flex: props.flex }}>
      <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>
        {props.label}
      </Text>
      {props.children}
      <If when={props.hint}>
        <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk(), lineHeight: 15 }}>{props.hint || ""}</Text>
      </If>
    </View>
  );
}

// ---------- Surfaces ----------

export function cardStyle(pad?: number, extra?: any): any {
  return {
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.border(),
    borderRadius: R() + 1,
    padding: pad ?? 14,
    ...(extra || {}),
  };
}

export function PageTitle(props: { title: string; subtitle?: string; actions?: any; kicker?: string }) {
  return (
    <View style={{ flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between", gap: 16 }}>
      <View style={{ flex: 1, gap: 3 }}>
        <If when={props.kicker}>
          <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.9, textTransform: "uppercase", color: C.accent() }}>
            {props.kicker || ""}
          </Text>
        </If>
        <Text style={{ fontFamily: SANS, fontSize: 24, lineHeight: 30, fontWeight: "600", letterSpacing: -0.5, color: C.ink() }}>{props.title}</Text>
        <If when={props.subtitle}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.mutedInk() }}>{props.subtitle || ""}</Text>
        </If>
      </View>
      <If when={props.actions}>
        <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>{props.actions}</View>
      </If>
    </View>
  );
}

export function Card(props: {
  title?: string;
  subtitle?: string;
  actions?: any;
  children?: any;
  style?: any;
  pad?: number;
  testID?: string;
}) {
  return (
    <View testID={props.testID} style={cardStyle(props.pad, props.style)}>
      <If when={props.title || props.subtitle || props.actions}>
        <View style={{ flexDirection: "row", alignItems: "flex-start", justifyContent: "space-between", gap: 12 }}>
          <View style={{ flex: 1, gap: 2 }}>
            <If when={props.title}>
              <Text style={{ fontFamily: SANS, fontSize: 14.5, fontWeight: "600", letterSpacing: -0.1, color: C.ink() }}>{props.title || ""}</Text>
            </If>
            <If when={props.subtitle}>
              <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, color: C.mutedInk() }}>{props.subtitle || ""}</Text>
            </If>
          </View>
          <If when={props.actions}>
            <View style={{ flexDirection: "row", alignItems: "center", gap: 6, flexWrap: "wrap", justifyContent: "flex-end" }}>{props.actions}</View>
          </If>
        </View>
      </If>
      <View style={{ marginTop: props.title || props.subtitle || props.actions ? 12 : 0, gap: 10 }}>{props.children}</View>
    </View>
  );
}

export function Empty(props: { title: string; hint?: string }) {
  return (
    <View style={{ alignItems: "center", justifyContent: "center", paddingVertical: 26, paddingHorizontal: 16, gap: 4 }}>
      <Text style={{ fontFamily: SANS, fontSize: 13.5, fontWeight: "600", color: C.ink() }}>{props.title}</Text>
      <If when={props.hint}>
        <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, color: C.mutedInk(), textAlign: "center" }}>{props.hint || ""}</Text>
      </If>
    </View>
  );
}

export function Pill(props: { tone?: "ok" | "warn" | "muted" | "danger"; label: string; testID?: string }) {
  const tone = props.tone || "muted";
  return (
    <View
      testID={props.testID}
      style={{
        paddingHorizontal: 7,
        paddingVertical: 2,
        borderRadius: 999,
        borderWidth: 1,
        borderColor: tone === "ok" ? C.primary() : tone === "warn" || tone === "danger" ? C.accent() : C.border(),
        backgroundColor: tone === "ok" ? C.primary() : tone === "warn" || tone === "danger" ? C.accent() : C.secondary(),
      }}
    >
      <Text
        style={{
          fontFamily: SANS,
          fontSize: 10.5,
          fontWeight: "600",
          letterSpacing: 0.3,
          color: tone === "ok" ? C.primaryInk() : tone === "warn" || tone === "danger" ? C.accentInk() : C.mutedInk(),
        }}
      >
        {props.label}
      </Text>
    </View>
  );
}

export function Stat(props: { label: string; value: string; hint?: string; tone?: "default" | "accent" | "primary" | "negative"; testID?: string }) {
  const tone = props.tone || "default";
  return (
    <View
      testID={props.testID}
      style={{
        flex: 1,
        minWidth: 150,
        backgroundColor: C.card(),
        borderWidth: 1,
        borderColor: tone === "accent" || tone === "negative" ? C.accent() : C.border(),
        borderRadius: R() + 1,
        paddingHorizontal: 12,
        paddingVertical: 10,
        gap: 3,
      }}
    >
      <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>
        {props.label}
      </Text>
      <Text
        style={{
          fontFamily: MONO,
          fontSize: 18,
          lineHeight: 24,
          fontWeight: "500",
          letterSpacing: -0.3,
          color: tone === "accent" || tone === "negative" ? C.accent() : tone === "primary" ? C.primary() : C.ink(),
        }}
      >
        {props.value}
      </Text>
      <If when={props.hint}>
        <Text style={{ fontFamily: SANS, fontSize: 11, lineHeight: 15, color: C.mutedInk() }}>{props.hint || ""}</Text>
      </If>
    </View>
  );
}

export function StatRow(props: { children: any }) {
  return <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 10 }}>{props.children}</View>;
}

// ---------- Tables ----------

export interface Column<T> {
  key: string;
  label: string;
  width: number;
  align?: "left" | "right" | "center";
  mono?: boolean;
  strong?: boolean;
  tone?: "default" | "muted" | "accent" | "primary";
  wrap?: boolean;
  render: (row: T) => string | number | JSX.Element;
}

function totalWidth<T>(cols: Column<T>[]): number {
  let n = 0;
  for (const c of cols) n += c.width;
  return n;
}

function cellJustify(align?: "left" | "right" | "center"): "flex-start" | "flex-end" | "center" {
  if (align === "right") return "flex-end";
  if (align === "center") return "center";
  return "flex-start";
}

function tdTextStyle<T>(col: Column<T>): any {
  const tone = col.tone || "default";
  return {
    fontFamily: col.mono ? MONO : SANS,
    fontSize: 12,
    lineHeight: 17,
    fontWeight: col.strong ? "600" : "normal",
    color: tone === "muted" ? C.mutedInk() : tone === "accent" ? C.accent() : tone === "primary" ? C.primary() : C.ink(),
    textAlign: col.align || "left",
  };
}

function renderCell<T>(col: Column<T>, row: T): JSX.Element {
  const v = col.render(row);
  if (typeof v === "string" || typeof v === "number") {
    return (
      <Text style={{ ...tdTextStyle(col), numberOfLines: col.wrap ? 0 : 1 }}>
        {String(v)}
      </Text>
    );
  }
  return v;
}

export function DataTable<T>(props: {
  columns: Column<T>[];
  rows: T[];
  rowKey: (r: T, index: number) => string | number;
  empty?: string;
  testID?: string;
  rowTestID?: (r: T) => string;
}) {
  return (
    <View testID={props.testID} style={{ borderWidth: 1, borderColor: C.border(), borderRadius: R() + 1, overflow: "hidden", backgroundColor: C.card() }}>
      <Scroll horizontal style={{ width: "100%" }}>
        <View style={{ width: totalWidth(props.columns) }}>
          <View style={{ flexDirection: "row", backgroundColor: C.secondary(), borderBottomWidth: 1, borderBottomColor: C.border() }}>
            <Each of={props.columns} key={(c) => c.key}>
              {(c) => (
                <View style={{ width: c().width, paddingHorizontal: 8, paddingVertical: 6, alignItems: cellJustify(c().align) }}>
                  <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk(), textAlign: c().align || "left" }}>
                    {c().label}
                  </Text>
                </View>
              )}
            </Each>
          </View>
          <If
            when={props.rows.length > 0}
            else={<Empty title={props.empty || "Belum ada data."} hint="Isi lewat tombol tambah di atas; baris akan muncul di sini." />}
          >
            <Each of={props.rows} key={props.rowKey}>
              {(r) => (
                <View testID={props.rowTestID ? props.rowTestID(r()) : undefined} style={{ flexDirection: "row", borderBottomWidth: 1, borderBottomColor: C.border(), alignItems: "center" }}>
                  <Each of={props.columns} key={(c) => c.key}>
                    {(c) => (
                      <View style={{ width: c().width, paddingHorizontal: 8, paddingVertical: 6, alignItems: cellJustify(c().align) }}>
                        {renderCell(c(), r())}
                      </View>
                    )}
                  </Each>
                </View>
              )}
            </Each>
          </If>
        </View>
      </Scroll>
    </View>
  );
}

// ---------- Overlays ----------

function overlayFill(): any {
  return {
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    backgroundColor: "rgba(8, 12, 10, 0.44)",
    alignItems: "center",
    justifyContent: "center",
    padding: 24,
  };
}

function modalPanelStyle(width: number): any {
  return {
    width,
    maxWidth: "96%",
    maxHeight: 640,
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.border(),
    borderRadius: R() + 3,
    overflow: "hidden",
  };
}

function modalHeadStyle(): any {
  return {
    flexDirection: "row",
    alignItems: "flex-start",
    justifyContent: "space-between",
    gap: 12,
    paddingHorizontal: 16,
    paddingVertical: 12,
    borderBottomWidth: 1,
    borderBottomColor: C.border(),
    backgroundColor: C.card(),
  };
}

function modalFootStyle(): any {
  return {
    flexDirection: "row",
    justifyContent: "flex-end",
    alignItems: "center",
    gap: 8,
    paddingHorizontal: 16,
    paddingVertical: 12,
    borderTopWidth: 1,
    borderTopColor: C.border(),
    backgroundColor: C.card(),
  };
}

export function Modal(props: {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children?: any;
  footer?: any;
  width?: number;
  testID?: string;
}) {
  return (
    <Overlay style={overlayFill()} onPressOutside={() => props.onClose()} onCancel={() => props.onClose()}>
      <View testID={props.testID} role="dialog" accessibilityLabel={props.title} style={modalPanelStyle(props.width ?? 560)}>
        <View style={modalHeadStyle()}>
          <View style={{ flex: 1, gap: 2 }}>
            <Text style={{ fontFamily: SANS, fontSize: 15, fontWeight: "600", color: C.ink() }}>{props.title}</Text>
            <If when={props.subtitle}>
              <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, color: C.mutedInk() }}>{props.subtitle || ""}</Text>
            </If>
          </View>
          <Btn label="Tutup" kind="ghost" small onPress={() => props.onClose()} testID={props.testID ? props.testID + "-close" : undefined} />
        </View>
        <Scroll style={{ flexShrink: 1 }} contentStyle={{ padding: 16, gap: 12 }}>
          {props.children}
        </Scroll>
        <If when={props.footer}>
          <View style={modalFootStyle()}>{props.footer}</View>
        </If>
      </View>
    </Overlay>
  );
}

// ---------- Confirmation ----------

export interface ConfirmAsk {
  title: string;
  message: string;
  okLabel: string;
  danger?: boolean;
  run: () => void;
}

export const confirmAsk = signal<ConfirmAsk | null>(null);

export function askConfirm(q: ConfirmAsk) {
  confirmAsk.set(q);
}

export function ConfirmHost() {
  return (
    <If when={confirmAsk()}>
      {(q) => (
        <Modal
          title={q().title}
          onClose={() => confirmAsk.set(null)}
          width={440}
          testID="confirm-modal"
          footer={
            <View style={{ flexDirection: "row", gap: 8 }}>
              <Btn label="Batal" kind="ghost" onPress={() => confirmAsk.set(null)} testID="confirm-cancel" />
              <Btn
                label={q().okLabel}
                kind={q().danger ? "danger" : "primary"}
                testID="confirm-ok"
                onPress={() => {
                  const fn = q().run;
                  confirmAsk.set(null);
                  fn();
                }}
              />
            </View>
          }
        >
          <Text style={{ fontFamily: SANS, fontSize: 13, lineHeight: 19, color: C.ink() }}>{q().message}</Text>
        </Modal>
      )}
    </If>
  );
}

// ---------- Picker (searchable chooser overlay) ----------

export interface Option {
  value: string;
  label: string;
  hint?: string;
}

function pickerTriggerStyle(disabled?: boolean): any {
  return {
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.input(),
    borderRadius: R(),
    height: 32,
    paddingHorizontal: 8,
    opacity: disabled ? 0.5 : 1,
  };
}

function chooserPanelStyle(): any {
  return {
    width: 400,
    maxWidth: "96%",
    maxHeight: 520,
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.border(),
    borderRadius: R() + 3,
    overflow: "hidden",
  };
}

function filteredOptions(options: Option[], q: string): Option[] {
  const t = (q || "").trim().toLowerCase();
  if (!t) return options;
  return options.filter((o) => o.label.toLowerCase().includes(t) || o.value.toLowerCase().includes(t));
}

export function Picker(props: {
  value: string | null;
  options: Option[];
  onChange: (v: string) => void;
  placeholder?: string;
  testID?: string;
  title?: string;
  width?: any;
  flex?: number;
  disabled?: boolean;
  mono?: boolean;
}) {
  const open = signal(false);
  const q = signal("");
  return (
    <View style={{ width: props.width, flex: props.flex }}>
      <Button
        onPress={() => {
          if (!props.disabled) {
            q.set("");
            open.set(true);
          }
        }}
        disabled={props.disabled}
        testID={props.testID}
        accessibilityLabel={props.title || props.placeholder || "Pilih"}
        style={pickerTriggerStyle(props.disabled)}
        hoverStyle={{ opacity: props.disabled ? 0.5 : 0.86 }}
        activeStyle={{ opacity: 0.72 }}
        focusVisibleStyle={focusRing()}
      >
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 6, flex: 1 }}>
          <Text style={{ fontFamily: props.mono ? MONO : SANS, fontSize: 12.5, flex: 1, numberOfLines: 1, color: (() => { const v = props.value; return v !== null && props.options.some((o) => o.value === v) ? C.ink() : C.mutedInk(); })() }}>
            {(() => {
              const v = props.value;
              const hit = v === null ? null : props.options.find((o) => o.value === v);
              return hit ? hit.label : (props.placeholder || "Pilih...");
            })()}
          </Text>
          <Text style={{ fontFamily: SANS, fontSize: 9, color: C.mutedInk() }}>{"\u25BE"}</Text>
        </View>
      </Button>
      <If when={open()}>
        <Overlay style={overlayFill()} onPressOutside={() => open.set(false)} onCancel={() => open.set(false)}>
          <View testID={props.testID ? props.testID + "-panel" : "picker-panel"} style={chooserPanelStyle()}>
            <View style={modalHeadStyle()}>
              <Text style={{ fontFamily: SANS, fontSize: 14, fontWeight: "600", color: C.ink(), flex: 1 }}>{props.title || props.placeholder || "Pilih"}</Text>
              <Btn label="Tutup" kind="ghost" small onPress={() => open.set(false)} />
            </View>
            <If when={props.options.length > 6}>
              <View style={{ paddingHorizontal: 12, paddingTop: 10 }}>
                <TInput value={q()} onChange={(v) => q.set(v)} placeholder="Cari..." testID={props.testID ? props.testID + "-search" : undefined} autoFocus />
              </View>
            </If>
            <Scroll style={{ flexShrink: 1 }} contentStyle={{ padding: 8, gap: 2 }}>
              <Each of={filteredOptions(props.options, q())} key={(o) => o.value}>
                {(o) => (
                  <Button
                    onPress={() => {
                      props.onChange(o().value);
                      open.set(false);
                    }}
                    testID={props.testID ? `${props.testID}-opt-${o().value}` : undefined}
                    accessibilityLabel={o().label}
                    style={{
                      flexDirection: "row",
                      alignItems: "center",
                      justifyContent: "space-between",
                      gap: 8,
                      paddingHorizontal: 9,
                      paddingVertical: 7,
                      borderRadius: R(),
                      backgroundColor: o().value === props.value ? C.secondary() : "transparent",
                    }}
                    hoverStyle={{ opacity: 0.82 }}
                    focusVisibleStyle={focusRing()}
                  >
                    <View style={{ flex: 1, gap: 1 }}>
                      <Text style={{ fontFamily: SANS, fontSize: 13, fontWeight: o().value === props.value ? "600" : "normal", color: C.ink() }}>{o().label}</Text>
                      <If when={o().hint}>
                        <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>{o().hint || ""}</Text>
                      </If>
                    </View>
                    <If when={o().value === props.value}>
                      <Text style={{ fontFamily: SANS, fontSize: 12, fontWeight: "700", color: C.accent() }}>{"\u2713"}</Text>
                    </If>
                  </Button>
                )}
              </Each>
              <If when={filteredOptions(props.options, q()).length === 0}>
                <Text style={{ padding: 10, fontSize: 12, fontFamily: SANS, color: C.mutedInk() }}>Tidak ada pilihan yang cocok.</Text>
              </If>
            </Scroll>
          </View>
        </Overlay>
      </If>
    </View>
  );
}

// ---------- Date input (type dd/mm/yyyy or pick from a calendar) ----------

const WEEKDAYS = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

interface CalCell {
  key: string;
  day: number;
  iso: string;
}

function monthCells(period: string): CalCell[] {
  if (!/^\d{4}-\d{2}$/.test(period)) return [];
  const y = parseInt(period.slice(0, 4), 10);
  const m = parseInt(period.slice(5, 7), 10);
  const offset = (new Date(y, m - 1, 1).getDay() + 6) % 7;
  const total = daysInMonth(period);
  const n = Math.ceil((offset + total) / 7) * 7;
  const out: CalCell[] = [];
  for (let i = 0; i < n; i++) {
    const day = i - offset + 1;
    if (day < 1 || day > total) {
      out.push({ key: `x${i}`, day: 0, iso: "" });
    } else {
      const iso = `${period}-${String(day).padStart(2, "0")}`;
      out.push({ key: iso, day, iso });
    }
  }
  return out;
}

function calButtonStyle(): any {
  return {
    width: 32,
    height: 32,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.input(),
    borderRadius: R(),
  };
}

function calNavStyle(): any {
  return {
    width: 28,
    height: 28,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.input(),
    borderRadius: R(),
  };
}

function calPanelStyle(): any {
  return {
    width: 266,
    backgroundColor: C.card(),
    borderWidth: 1,
    borderColor: C.border(),
    borderRadius: R() + 3,
    padding: 12,
    gap: 6,
  };
}

function calDayStyle(selected: boolean, today: boolean): any {
  return {
    width: 34,
    height: 30,
    alignItems: "center",
    justifyContent: "center",
    borderRadius: R(),
    backgroundColor: selected ? C.primary() : "transparent",
    borderWidth: 1,
    borderColor: today && !selected ? C.accent() : "transparent",
  };
}

export function DateInput(props: {
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  testID?: string;
  width?: any;
  flex?: number;
}) {
  const open = signal(false);
  const view = signal("");
  const selectedIso = () => parseDateInput(props.value) || "";
  const show = () => {
    const iso = parseDateInput(props.value) || todayISO();
    view.set(iso.slice(0, 7));
    open.set(true);
  };
  const pick = (iso: string) => {
    props.onChange(fmtDate(iso));
    open.set(false);
  };
  return (
    <View style={{ flexDirection: "row", alignItems: "center", gap: 4, width: props.width, flex: props.flex }}>
      <TInput value={props.value} onChange={props.onChange} placeholder={props.placeholder ?? "dd/mm/yyyy"} mono flex={1} testID={props.testID} accessibilityLabel="Tanggal" />
      <Button
        onPress={show}
        testID={props.testID ? props.testID + "-picker" : undefined}
        accessibilityLabel="Pilih tanggal dari kalender"
        style={calButtonStyle()}
        hoverStyle={{ opacity: 0.82 }}
        activeStyle={{ opacity: 0.7 }}
        focusVisibleStyle={focusRing()}
      >
        <Text style={{ fontFamily: SANS, fontSize: 12, color: C.ink() }}>{"\u25BE"}</Text>
      </Button>
      <If when={open()}>
        <Overlay style={overlayFill()} onPressOutside={() => open.set(false)} onCancel={() => open.set(false)}>
          <View testID={props.testID ? props.testID + "-panel" : "date-panel"} style={calPanelStyle()}>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 6 }}>
              <Button
                onPress={() => view.set(addMonths(view(), -1))}
                testID={props.testID ? props.testID + "-prev" : undefined}
                accessibilityLabel="Bulan sebelumnya"
                style={calNavStyle()}
                hoverStyle={{ opacity: 0.82 }}
                activeStyle={{ opacity: 0.7 }}
                focusVisibleStyle={focusRing()}
              >
                <Text style={{ fontFamily: SANS, fontSize: 14, color: C.ink() }}>{"\u2039"}</Text>
              </Button>
              <Text testID={props.testID ? props.testID + "-month" : undefined} style={{ flex: 1, textAlign: "center", fontFamily: SANS, fontSize: 13, fontWeight: "600", color: C.ink() }}>
                {periodLabel(view())}
              </Text>
              <Button
                onPress={() => view.set(addMonths(view(), 1))}
                testID={props.testID ? props.testID + "-next" : undefined}
                accessibilityLabel="Bulan berikutnya"
                style={calNavStyle()}
                hoverStyle={{ opacity: 0.82 }}
                activeStyle={{ opacity: 0.7 }}
                focusVisibleStyle={focusRing()}
              >
                <Text style={{ fontFamily: SANS, fontSize: 14, color: C.ink() }}>{"\u203A"}</Text>
              </Button>
            </View>
            <View style={{ flexDirection: "row" }}>
              <Each of={WEEKDAYS} key={(w) => w}>
                {(w) => (
                  <View style={{ width: 34, alignItems: "center", paddingVertical: 3 }}>
                    <Text style={{ fontFamily: SANS, fontSize: 10, fontWeight: "600", color: C.mutedInk() }}>{w()}</Text>
                  </View>
                )}
              </Each>
            </View>
            <View style={{ flexDirection: "row", flexWrap: "wrap", width: 238 }}>
              <Each of={monthCells(view())} key={(c) => c.key}>
                {(c) => (
                  <If when={c().day > 0} else={<View style={{ width: 34, height: 30 }} />}>
                    <Button
                      onPress={() => pick(c().iso)}
                      testID={props.testID ? `${props.testID}-day-${c().iso}` : undefined}
                      accessibilityLabel={`Tanggal ${c().day}`}
                      style={calDayStyle(selectedIso() === c().iso, todayISO() === c().iso)}
                      hoverStyle={{ opacity: 0.82 }}
                      activeStyle={{ opacity: 0.68 }}
                      focusVisibleStyle={focusRing()}
                    >
                      <Text style={{ fontFamily: MONO, fontSize: 12, fontWeight: selectedIso() === c().iso ? "700" : "normal", color: selectedIso() === c().iso ? C.primaryInk() : C.ink() }}>
                        {String(c().day)}
                      </Text>
                    </Button>
                  </If>
                )}
              </Each>
            </View>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8, paddingTop: 6, borderTopWidth: 1, borderTopColor: C.border() }}>
              <Text style={{ fontFamily: SANS, fontSize: 10.5, color: C.mutedInk(), flex: 1 }}>Ketik dd/mm/yyyy atau klik tanggal</Text>
              <Btn label="Hari ini" kind="ghost" small testID={props.testID ? props.testID + "-today" : undefined} onPress={() => pick(todayISO())} />
            </View>
          </View>
        </Overlay>
      </If>
    </View>
  );
}

export function Segmented(props: { value: string; options: Option[]; onChange: (v: string) => void; testIDPrefix?: string; allowClear?: boolean }) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 6 }}>
      <Each of={props.options} key={(o) => o.value}>
        {(o) => (
          <Btn
            label={o().label}
            small
            kind={o().value === props.value ? "primary" : "secondary"}
            selected={o().value === props.value}
            testID={props.testIDPrefix ? `${props.testIDPrefix}-${o().value}` : undefined}
            onPress={() => {
              if (props.allowClear && o().value === props.value) props.onChange("");
              else props.onChange(o().value);
            }}
          />
        )}
      </Each>
    </View>
  );
}

export function Divider() {
  return <View style={{ height: 1, backgroundColor: C.border(), marginVertical: 2 }} />;
}

export function Row(props: { children: any; gap?: number; align?: "center" | "flex-start" | "flex-end"; wrap?: boolean; style?: any }) {
  return (
    <View style={{ flexDirection: "row", alignItems: props.align || "flex-end", gap: props.gap ?? 10, flexWrap: props.wrap ? "wrap" : "nowrap", ...(props.style || {}) }}>
      {props.children}
    </View>
  );
}
