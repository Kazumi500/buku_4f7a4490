// Timbangan: daily cashbook per unit with running balance, plus garden fruit purchases (buah kebun).
import { signal, Text, View } from "nsh";
import {
  call,
  type Bootstrap,
  type Col,
  type DayRow,
  type GardenList,
  type GardenRow,
  type Sheet as UnitSheet,
} from "../api";
import {
  daysInMonth,
  defaultEntryDate,
  fmtDate,
  fmtNum,
  fmtRp,
  numText,
  parseDateInput,
  parseMoney,
  parseNum,
  periodLabel,
  periodOf,
} from "../fmt";
import { boot, notify, period, query, run, runExport } from "../state";
import { MONO, SANS } from "../fonts";
import {
  askConfirm,
  Btn,
  C,
  Card,
  DataTable,
  DateInput,
  Empty,
  Field,
  Modal,
  PageTitle,
  Picker,
  R,
  Segmented,
  Stat,
  StatRow,
  TInput,
  type Column,
  type Option,
} from "../ui";
import OpeningModal, { type OpeningTarget } from "./OpeningModal";

const unitSel = signal<number | null>(null);
const openingTarget = signal<OpeningTarget | null>(null);

interface DailyForm {
  id: number;
  unitId: number;
  date: string;
  kg: string;
  price: string;
  uangMasuk: string;
  note: string;
  expenses: Record<string, string>;
}

const dailyForm = signal<DailyForm | null>(null);
const dailyCols = signal<Col[]>([]);

interface GardenForm {
  id: number;
  unitId: number;
  date: string;
  partnerId: string;
  collector: string;
  tonnage: string;
  price: string;
  lansirRate: string;
  note: string;
}

const gardenForm = signal<GardenForm | null>(null);

function bootUnitList(): Bootstrap["units"] {
  const b = boot();
  return b ? b.units : [];
}

function unitTabs(): Option[] {
  return bootUnitList().map((u) => ({ value: String(u.id), label: u.name, hint: u.code }));
}

function partnerOptions(): Option[] {
  const b = boot();
  const out: Option[] = [{ value: "0", label: "Tanpa rekanan" }];
  if (!b) return out;
  const kebun = b.partners.filter((p) => p.active && p.isKebun);
  const list = kebun.length > 0 ? kebun : b.partners.filter((p) => p.active);
  for (const p of list) out.push({ value: String(p.id), label: p.name });
  return out;
}

function moneyDash(n: number): string {
  return n === 0 ? "-" : fmtRp(n);
}

function nextFreeDate(sheet: UnitSheet): string {
  const free = sheet.rows.find((r) => !r.hasEntry);
  return free ? free.date : defaultEntryDate(period());
}

function openDailyNew(sheet: UnitSheet, date: string) {
  dailyCols.set(sheet.columns);
  dailyForm.set({ id: 0, unitId: sheet.unit.id, date: fmtDate(date), kg: "", price: "", uangMasuk: "", note: "", expenses: {} });
}

function openDailyEdit(sheet: UnitSheet, row: DayRow) {
  dailyCols.set(sheet.columns);
  const expenses: Record<string, string> = {};
  sheet.columns.forEach((c, i) => {
    const v = row.amounts[i] ?? 0;
    if (v !== 0) expenses[String(c.id)] = numText(v);
  });
  dailyForm.set({
    id: row.entryId || 0,
    unitId: sheet.unit.id,
    date: fmtDate(row.date),
    kg: numText(row.kg),
    price: numText(row.price),
    uangMasuk: numText(row.uangMasuk),
    note: row.note,
    expenses,
  });
}

function deleteDaily(row: DayRow) {
  const id = row.entryId;
  if (!id) return;
  askConfirm({
    title: "Hapus transaksi harian?",
    message: `Transaksi tanggal ${fmtDate(row.date)} (${fmtNum(row.kg, 2)} kg) beserta biaya dan jurnalnya akan dihapus. Saldo hari berikutnya ikut dihitung ulang.`,
    okLabel: "Hapus transaksi",
    danger: true,
    run: () => {
      run(() => call("/daily/delete", { id }), "Transaksi harian dihapus.");
    },
  });
}

function openGardenNew(unitId: number) {
  gardenForm.set({
    id: 0,
    unitId,
    date: fmtDate(defaultEntryDate(period())),
    partnerId: "0",
    collector: "",
    tonnage: "",
    price: "",
    lansirRate: "",
    note: "",
  });
}

function openGardenEdit(row: GardenRow) {
  gardenForm.set({
    id: row.id,
    unitId: row.unitId,
    date: fmtDate(row.date),
    partnerId: String(row.partnerId || 0),
    collector: row.collector,
    tonnage: numText(row.tonnage),
    price: numText(row.price),
    lansirRate: numText(row.lansirRate),
    note: row.note,
  });
}

function deleteGarden(row: GardenRow) {
  askConfirm({
    title: "Hapus pembelian buah kebun?",
    message: `Data buah kebun tanggal ${fmtDate(row.date)} dari ${row.partnerName || "tanpa rekanan"} (${fmtNum(row.tonnage, 2)} kg) akan dihapus beserta jurnalnya.`,
    okLabel: "Hapus data",
    danger: true,
    run: () => {
      run(() => call("/garden/delete", { id: row.id }), "Data buah kebun dihapus.");
    },
  });
}

function DailyModal() {
  const saving = signal(false);
  const f = () => dailyForm()!;
  const set = (patch: Partial<DailyForm>) => dailyForm.update((old) => (old ? { ...old, ...patch } : old));
  const setExp = (cid: number, v: string) => dailyForm.update((old) => (old ? { ...old, expenses: { ...old.expenses, [String(cid)]: v } } : old));

  const purchase = () => Math.round(parseNum(f().kg) * parseNum(f().price));
  const expenseSum = () => {
    let n = 0;
    for (const c of dailyCols()) n += parseMoney(f().expenses[String(c.id)] || "");
    return n;
  };

  const save = async () => {
    if (!dailyForm()) return;
    const iso = parseDateInput(f().date);
    if (!iso) {
      notify("Tanggal harus format dd/mm/yyyy, misalnya 05/05/2026.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/daily/save", {
          id: f().id,
          unitId: f().unitId,
          date: iso,
          kg: parseNum(f().kg),
          price: parseNum(f().price),
          uangMasuk: parseMoney(f().uangMasuk),
          note: f().note,
          expenses: dailyCols()
            .map((c) => ({ categoryId: c.id, amount: parseMoney(f().expenses[String(c.id)] || "") }))
            .filter((e) => e.amount > 0),
        }),
      "Transaksi harian tersimpan.",
    );
    saving.set(false);
    if (res) dailyForm.set(null);
  };

  return (
    <If when={dailyForm()}>
      <Modal
        title={f().id > 0 ? "Ubah transaksi timbangan" : "Isi transaksi timbangan"}
        subtitle="Satu hari satu transaksi per unit. Pembelian TBS = berat x harga; harian = pembelian + seluruh biaya."
        onClose={() => dailyForm.set(null)}
        width={620}
        testID="daily-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => dailyForm.set(null)} testID="daily-cancel" />
            <Btn label="Simpan transaksi" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="daily-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Tanggal" hint="dd/mm/yyyy atau pilih" width={176}>
            <DateInput value={f().date} onChange={(v) => set({ date: v })} placeholder="05/05/2026" testID="daily-date" />
          </Field>
          <Field label="Berat TBS (kg)" flex={1}>
            <TInput value={f().kg} onChange={(v) => set({ kg: v })} placeholder="0" mono numeric align="right" testID="daily-kg" />
          </Field>
          <Field label="Harga beli (Rp/kg)" flex={1}>
            <TInput value={f().price} onChange={(v) => set({ price: v })} placeholder="0" mono numeric align="right" testID="daily-price" />
          </Field>
        </View>
        <Field label="Uang masuk (Rp)" hint="Setoran dari penjualan TBS unit ini.">
          <TInput value={f().uangMasuk} onChange={(v) => set({ uangMasuk: v })} placeholder="0" mono numeric format="money" align="right" testID="daily-uangmasuk" />
        </Field>
        <View style={{ gap: 6 }}>
          <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>Biaya harian unit</Text>
          <If when={dailyCols().length > 0} else={<Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Belum ada kategori biaya untuk unit ini. Atur di Master Data.</Text>}>
            <View style={{ gap: 6 }}>
              <Each of={dailyCols()} key={(c) => c.id}>
                {(c) => (
                  <View style={{ flexDirection: "row", alignItems: "center", gap: 10 }}>
                    <Text style={{ width: 160, fontFamily: SANS, fontSize: 12, color: C.ink() }}>{c().name}</Text>
                    <View style={{ flex: 1 }}>
                      <TInput value={f().expenses[String(c().id)] || ""} onChange={(v) => setExp(c().id, v)} placeholder="0" mono numeric format="money" align="right" testID={`daily-exp-${c().id}`} accessibilityLabel={`Biaya ${c().name}`} />
                    </View>
                  </View>
                )}
              </Each>
            </View>
          </If>
        </View>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional" testID="daily-note" />
        </Field>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 4 }}>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Pembelian TBS</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(purchase())}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Total biaya</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(expenseSum())}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, fontWeight: "600", color: C.ink() }}>Kas keluar harian</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12.5, fontWeight: "600", color: C.ink() }}>{fmtRp(purchase() + expenseSum())}</Text>
          </View>
        </View>
      </Modal>
    </If>
  );
}

function GardenModal() {
  const saving = signal(false);
  const f = () => gardenForm()!;
  const set = (patch: Partial<GardenForm>) => gardenForm.update((old) => (old ? { ...old, ...patch } : old));
  const gross = () => Math.round(parseNum(f().tonnage) * parseNum(f().price));
  const lansir = () => Math.round(parseNum(f().tonnage) * parseNum(f().lansirRate));

  const save = async () => {
    if (!gardenForm()) return;
    const iso = parseDateInput(f().date);
    if (!iso) {
      notify("Tanggal harus format dd/mm/yyyy, misalnya 05/05/2026.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/garden/save", {
          id: f().id,
          unitId: f().unitId,
          date: iso,
          partnerId: parseInt(f().partnerId || "0", 10) || 0,
          collector: f().collector,
          tonnage: parseNum(f().tonnage),
          price: parseNum(f().price),
          lansirRate: parseNum(f().lansirRate),
          note: f().note,
        }),
      "Data buah kebun tersimpan.",
    );
    saving.set(false);
    if (res) gardenForm.set(null);
  };

  return (
    <If when={gardenForm()}>
      <Modal
        title={f().id > 0 ? "Ubah pembelian buah kebun" : "Tambah pembelian buah kebun"}
        subtitle="Bruto = tonase x harga. Lansir = tonase x tarif lansir per kg. Neto adalah biaya yang dibayar unit."
        onClose={() => gardenForm.set(null)}
        width={620}
        testID="garden-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => gardenForm.set(null)} testID="garden-cancel" />
            <Btn label="Simpan buah kebun" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="garden-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Tanggal" hint="dd/mm/yyyy atau pilih" width={176}>
            <DateInput value={f().date} onChange={(v) => set({ date: v })} placeholder="05/05/2026" testID="garden-date" />
          </Field>
          <Field label="Kebun / rekanan" flex={1}>
            <Picker value={f().partnerId} options={partnerOptions()} onChange={(v) => set({ partnerId: v })} placeholder="Pilih kebun" testID="garden-partner" title="Pilih kebun / rekanan" />
          </Field>
        </View>
        <Field label="Pengumpul / pencatat">
          <TInput value={f().collector} onChange={(v) => set({ collector: v })} placeholder="Nama pengumpul (opsional)" testID="garden-collector" />
        </Field>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Tonase (kg)" flex={1}>
            <TInput value={f().tonnage} onChange={(v) => set({ tonnage: v })} placeholder="0" mono numeric align="right" testID="garden-tonnage" />
          </Field>
          <Field label="Harga (Rp/kg)" flex={1}>
            <TInput value={f().price} onChange={(v) => set({ price: v })} placeholder="0" mono numeric align="right" testID="garden-price" />
          </Field>
          <Field label="Lansir (Rp/kg)" flex={1}>
            <TInput value={f().lansirRate} onChange={(v) => set({ lansirRate: v })} placeholder="0" mono numeric align="right" testID="garden-lansir-rate" />
          </Field>
        </View>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional" testID="garden-note" />
        </Field>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 4 }}>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Bruto</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(gross())}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Lansir</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(lansir())}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, fontWeight: "600", color: C.ink() }}>Neto dibayar unit</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12.5, fontWeight: "600", color: C.ink() }}>{fmtRp(gross() - lansir())}</Text>
          </View>
        </View>
      </Modal>
    </If>
  );
}

function makeDailyColumns(sheet: UnitSheet): Column<DayRow>[] {
  const cols: Column<DayRow>[] = [
    { key: "date", label: "Tanggal", width: 84, mono: true, render: (r) => fmtDate(r.date) },
  ];
  sheet.columns.forEach((sc, idx) => {
    cols.push({
      key: `cat-${sc.id}`,
      label: sc.name,
      width: 86,
      align: "right",
      mono: true,
      render: (r) => {
        const v = r.amounts[idx] ?? 0;
        return v === 0 ? "-" : fmtRp(v);
      },
    });
  });
  cols.push(
    { key: "kg", label: "Berat kg", width: 72, align: "right", mono: true, render: (r) => (r.kg === 0 ? "-" : fmtNum(r.kg, 2)) },
    { key: "price", label: "Harga", width: 86, align: "right", mono: true, render: (r) => (r.price === 0 ? "-" : fmtRp(r.price)) },
    { key: "purchase", label: "Pembelian", width: 104, align: "right", mono: true, render: (r) => moneyDash(r.purchase) },
    { key: "expenseTotal", label: "Biaya", width: 94, align: "right", mono: true, render: (r) => moneyDash(r.expenseTotal) },
    { key: "uangMasuk", label: "Uang Masuk", width: 104, align: "right", mono: true, render: (r) => moneyDash(r.uangMasuk) },
    { key: "harian", label: "Harian", width: 104, align: "right", mono: true, render: (r) => moneyDash(r.harian) },
    {
      key: "saldo",
      label: "Saldo",
      width: 112,
      align: "right",
      render: (r) => (
        <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: r.hasEntry ? "600" : "normal", textAlign: "right", color: r.saldo < 0 ? C.accent() : C.ink() }}>
          {fmtRp(r.saldo)}
        </Text>
      ),
    },
    { key: "note", label: "Catatan", width: 130, tone: "muted", wrap: false, render: (r) => r.note || "-" },
  );
  cols.push({
    key: "aksi",
    label: "Aksi",
    width: 138,
    render: (r) => {
      if (sheet.closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
      if (!r.hasEntry) {
        return (
          <View style={{ flexDirection: "row" }}>
            <Btn label="Isi" small kind="secondary" testID={`daily-fill-${r.date}`} onPress={() => openDailyNew(sheet, r.date)} />
          </View>
        );
      }
      return (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`daily-edit-${r.date}`} onPress={() => openDailyEdit(sheet, r)} />
          <Btn label="Hapus" small kind="danger" testID={`daily-delete-${r.date}`} onPress={() => deleteDaily(r)} />
        </View>
      );
    },
  });
  return cols;
}

function makeGardenColumns(list: GardenList): Column<GardenRow>[] {
  return [
    { key: "date", label: "Tanggal", width: 84, mono: true, render: (r) => fmtDate(r.date) },
    { key: "partner", label: "Kebun / Rekanan", width: 150, render: (r) => r.partnerName || "-" },
    { key: "collector", label: "Pengumpul", width: 110, tone: "muted", render: (r) => r.collector || "-" },
    { key: "tonnage", label: "Tonase (kg)", width: 86, align: "right", mono: true, render: (r) => fmtNum(r.tonnage, 2) },
    { key: "price", label: "Harga", width: 86, align: "right", mono: true, render: (r) => fmtRp(r.price) },
    { key: "gross", label: "Bruto", width: 110, align: "right", mono: true, render: (r) => fmtRp(r.gross) },
    { key: "lansirRate", label: "Lansir/kg", width: 80, align: "right", mono: true, render: (r) => fmtRp(r.lansirRate) },
    { key: "lansir", label: "Lansir", width: 100, align: "right", mono: true, render: (r) => fmtRp(r.lansir) },
    { key: "net", label: "Neto", width: 110, align: "right", mono: true, strong: true, render: (r) => fmtRp(r.net) },
    { key: "note", label: "Catatan", width: 120, tone: "muted", render: (r) => r.note || "-" },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => {
        if (list.closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
        return (
          <View style={{ flexDirection: "row", gap: 4 }}>
            <Btn label="Ubah" small kind="secondary" testID={`garden-edit-${r.id}`} onPress={() => openGardenEdit(r)} />
            <Btn label="Hapus" small kind="danger" testID={`garden-delete-${r.id}`} onPress={() => deleteGarden(r)} />
          </View>
        );
      },
    },
  ];
}

export default function Timbangan() {
  const unitId = () => {
    const b = boot();
    const cur = unitSel();
    if (b && cur && b.units.some((u) => u.id === cur)) return cur;
    return b && b.units.length > 0 ? b.units[0].id : 0;
  };
  const sheetQ = query(
    () => [unitId(), period()],
    () => (unitId() > 0 ? call<UnitSheet>("/daily/sheet", { unitId: unitId(), period: period() }) : Promise.resolve(null)),
  );
  const gardenQ = query(
    () => [unitId(), period()],
    () => call<GardenList>("/garden/list", { period: period(), unitId: unitId() }),
  );

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Buku harian"
        title="Buku Kas Timbangan"
        subtitle="Kas harian per unit: pembelian TBS, biaya operasional, uang masuk, dan saldo berjalan."
        actions={
          <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>
            <Btn
              label="Ekspor CSV"
              kind="secondary"
              testID="export-timbangan-csv"
              onPress={() => runExport("timbangan", "csv", { unitId: unitId() }, `Buku kas timbangan ${sheetQ.data()?.unit.name || ""}`)}
            />
            <Btn
              label="Ekspor PDF"
              kind="secondary"
              testID="export-timbangan-pdf"
              onPress={() => runExport("timbangan", "pdf", { unitId: unitId() }, `Buku kas timbangan ${sheetQ.data()?.unit.name || ""}`)}
            />
            <Btn
              label="Saldo awal"
              kind="secondary"
              testID="daily-opening"
              onPress={() => {
                const s = sheetQ.data();
                if (!s) return;
                openingTarget.set({ kind: "unit", refId: s.unit.id, unitName: s.unit.name, opening: s.opening, openingPeriod: s.openingPeriod, openingExplicit: s.openingExplicit });
              }}
            />
            <Btn
              label="Isi transaksi"
              kind="primary"
              testID="daily-add"
              disabled={sheetQ.data()?.closed || false}
              onPress={() => {
                const s = sheetQ.data();
                if (s) openDailyNew(s, nextFreeDate(s));
              }}
            />
          </View>
        }
      />
      <View style={{ flexDirection: "row", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
        <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>Unit</Text>
        <Segmented value={String(unitId())} options={unitTabs()} onChange={(v) => unitSel.set(parseInt(v, 10) || null)} testIDPrefix="unit-tab" />
      </View>

      <If when={sheetQ.error()}>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat buku kas: {sheetQ.error()}</Text>
      </If>
      <If
        when={sheetQ.data()}
        else={
          <If when={sheetQ.loading()} else={<Empty title="Belum ada unit timbangan" hint="Tambahkan unit di menu Master Data untuk mulai mengisi buku kas." />}>
            <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat buku kas..."}</Text>
          </If>
        }
      >
        {(data) => (
          <If when={data().unit.id > 0} else={<Empty title="Belum ada unit timbangan" hint="Tambahkan unit di menu Master Data untuk mulai mengisi buku kas." />}>
            <View style={{ gap: 14 }}>
              <If when={data().closed}>
                <View style={{ backgroundColor: C.secondary(), borderLeftWidth: 3, borderLeftColor: C.accent(), borderRadius: R() + 1, paddingHorizontal: 12, paddingVertical: 9 }}>
                  <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>
                    Periode {periodLabel(data().period)} sudah ditutup. Transaksi bulan ini terkunci; buka kembali lewat menu Tutup Buku untuk mengubah.
                  </Text>
                </View>
              </If>
              <StatRow>
                <Stat label="Saldo Awal" value={fmtRp(data().opening)} hint={data().openingExplicit ? "Saldo awal tersimpan untuk periode ini" : data().openingPeriod ? `Berjalan dari titik ${data().openingPeriod}` : "Dihitung dari nol"} testID="daily-opening-val" />
                <Stat label="Berat Masuk" value={fmtNum(data().totalKg, 2) + " kg"} hint={`${data().unit.name} · ${data().unit.location || "GAS JAYA"}`} testID="daily-total-kg" />
                <Stat label="Pembelian TBS" value={fmtRp(data().totalPurchase)} hint="Berat x harga beli" />
                <Stat label="Biaya Harian" value={fmtRp(data().totalExpenses)} hint="Seluruh kategori biaya unit" />
                <Stat label="Uang Masuk" value={fmtRp(data().totalUangMasuk)} hint="Setoran penjualan TBS" />
                <Stat label="Saldo Akhir" value={fmtRp(data().closing)} hint={`Harian ${fmtRp(data().totalHarian)}`} tone={data().closing < 0 ? "accent" : "default"} testID="daily-closing" />
              </StatRow>
              <Card
                title={`Buku kas harian: ${data().unit.name}`}
                subtitle={`${periodLabel(data().period)} · ${data().unit.code}${data().unit.location ? " · " + data().unit.location : ""} · saldo berjalan dihitung dari saldo awal ditambah uang masuk dikurangi harian.`}
              >
                <DataTable columns={makeDailyColumns(data())} rows={data().rows} rowKey={(r) => r.date} testID="daily-table" />
              </Card>
            </View>
          </If>
        )}
      </If>

      <Card
        title="Pembelian buah kebun"
        subtitle={gardenQ.data() ? `${gardenQ.data()!.rows.length} transaksi · ${fmtNum(gardenQ.data()!.totalTonnage, 2)} kg · bruto ${fmtRp(gardenQ.data()!.totalGross)} · lansir ${fmtRp(gardenQ.data()!.totalLansir)} · neto ${fmtRp(gardenQ.data()!.totalNet)}` : "Buah kebun yang dibeli unit ini, dengan lansir per kg."}
        actions={
          <Btn
            label="Tambah buah kebun"
            kind="primary"
            small
            testID="garden-add"
            disabled={gardenQ.data()?.closed || unitId() === 0}
            onPress={() => openGardenNew(unitId())}
          />
        }
      >
        <If when={gardenQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat buah kebun: {gardenQ.error()}</Text>
        </If>
        <If when={gardenQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat buah kebun..."}</Text>}>
          {(g) => <DataTable columns={makeGardenColumns(g())} rows={g().rows} rowKey={(r) => r.id} empty="Belum ada pembelian buah kebun bulan ini." testID="garden-table" />}
        </If>
      </Card>

      <DailyModal />
      <GardenModal />
      <If when={openingTarget()}>{(t) => <OpeningModal target={t()} onClose={() => openingTarget.set(null)} />}</If>
    </View>
  );
}
