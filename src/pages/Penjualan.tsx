// Penjualan TBS: sales per unit or group, profit per scope, and monthly unit costs.
import { signal, Text, View } from "nsh";
import {
  call,
  type Bootstrap,
  type MonthlyList,
  type MonthlyRow,
  type SaleRow,
  type SalesList,
  type ScopeRow,
  type ScopesResponse,
} from "../api";
import {
  defaultEntryDate,
  fmtDate,
  fmtKg,
  fmtNum,
  fmtRp,
  numText,
  parseDateInput,
  parseNum,
  periodLabel,
  pct,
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
  Stat,
  StatRow,
  TInput,
  type Column,
  type Option,
} from "../ui";

const scopeFilter = signal("");

interface SaleForm {
  id: number;
  scope: string;
  date: string;
  driverId: string;
  partnerId: string;
  kg: string;
  price: string;
  lodingRam: string;
  note: string;
}
const saleForm = signal<SaleForm | null>(null);

interface MonthlyForm {
  id: number;
  unitId: string;
  categoryId: string;
  name: string;
  amount: string;
  note: string;
}
const monthlyForm = signal<MonthlyForm | null>(null);

function parseScope(v: string): { scopeType: string; scopeId: number } {
  const parts = v.split(":");
  return { scopeType: parts[0] || "", scopeId: parseInt(parts[1] || "0", 10) || 0 };
}

/** Sellable scopes: every sales group, plus units that are not inside any group. */
function eligibleScopes(): Option[] {
  const b: Bootstrap | null = boot();
  if (!b) return [];
  const out: Option[] = [];
  const inGroup = new Set<number>();
  for (const g of b.groups) {
    const names: string[] = [];
    for (const id of g.unitIds) {
      inGroup.add(id);
      const u = b.units.find((x) => x.id === id);
      if (u) names.push(u.name);
    }
    out.push({ value: `group:${g.id}`, label: g.name, hint: `Grup · ${names.join(" + ")}` });
  }
  for (const u of b.units) {
    if (!inGroup.has(u.id)) out.push({ value: `unit:${u.id}`, label: u.name, hint: `Unit tunggal · ${u.code}` });
  }
  return out;
}

function filterOptions(): Option[] {
  return [{ value: "", label: "Semua lingkup", hint: "Tampilkan penjualan semua unit dan grup" }, ...eligibleScopes()];
}

function driverOptions(): Option[] {
  const b = boot();
  const out: Option[] = [{ value: "0", label: "Tanpa supir" }];
  if (!b) return out;
  for (const d of b.drivers) if (d.active) out.push({ value: String(d.id), label: d.name, hint: d.note || "" });
  return out;
}

function buyerOptions(): Option[] {
  const b = boot();
  const out: Option[] = [{ value: "0", label: "Tanpa pembeli" }];
  if (!b) return out;
  for (const p of b.partners) if (p.active && p.isPembeli) out.push({ value: String(p.id), label: p.name, hint: p.note || "" });
  return out;
}

function unitOptions(): Option[] {
  const b = boot();
  return b ? b.units.map((u) => ({ value: String(u.id), label: u.name, hint: u.code })) : [];
}

function categoryOptions(): Option[] {
  const b = boot();
  return b ? b.categories.map((c) => ({ value: String(c.id), label: c.name })) : [];
}

function openSaleNew() {
  const opts = eligibleScopes();
  const current = scopeFilter() || (opts.length > 0 ? opts[0].value : "");
  saleForm.set({
    id: 0,
    scope: current,
    date: fmtDate(defaultEntryDate(period())),
    driverId: "0",
    partnerId: "0",
    kg: "",
    price: "",
    lodingRam: "",
    note: "",
  });
}

function openSaleEdit(r: SaleRow) {
  saleForm.set({
    id: r.id,
    scope: `${r.scopeType}:${r.scopeId}`,
    date: fmtDate(r.date),
    driverId: "0",
    partnerId: "0",
    kg: numText(r.kg),
    price: numText(r.price),
    lodingRam: r.lodingRam,
    note: r.note,
  });
  // Pickers were recorded by name; resolve them back to ids from master data.
  const b = boot();
  if (b) {
    const d = b.drivers.find((x) => x.name === r.driverName);
    const p = b.partners.find((x) => x.name === r.partnerName);
    saleForm.update((old) => (old ? { ...old, driverId: d ? String(d.id) : "0", partnerId: p ? String(p.id) : "0" } : old));
  }
}

function deleteSale(r: SaleRow) {
  askConfirm({
    title: "Hapus penjualan TBS?",
    message: `Penjualan ${r.scopeName} tanggal ${fmtDate(r.date)} (${fmtNum(r.kg, 2)} kg) senilai ${fmtRp(r.amount)} akan dihapus beserta jurnalnya.`,
    okLabel: "Hapus penjualan",
    danger: true,
    run: () => {
      run(() => call("/sales/delete", { id: r.id }), "Penjualan dihapus.");
    },
  });
}

function openMonthlyNew() {
  const b = boot();
  monthlyForm.set({
    id: 0,
    unitId: b && b.units.length > 0 ? String(b.units[0].id) : "",
    categoryId: b && b.categories.length > 0 ? String(b.categories[0].id) : "",
    name: "",
    amount: "",
    note: "",
  });
}

function openMonthlyEdit(r: MonthlyRow) {
  monthlyForm.set({
    id: r.id,
    unitId: String(r.unitId),
    categoryId: String(r.categoryId),
    name: r.name,
    amount: numText(r.amount),
    note: r.note,
  });
}

function deleteMonthly(r: MonthlyRow) {
  askConfirm({
    title: "Hapus biaya bulanan?",
    message: `Biaya ${r.name || r.categoryName} untuk ${r.unitName} sebesar ${fmtRp(r.amount)} pada ${periodLabel(r.period)} akan dihapus beserta jurnalnya.`,
    okLabel: "Hapus biaya",
    danger: true,
    run: () => {
      run(() => call("/monthly/delete", { id: r.id }), "Biaya bulanan dihapus.");
    },
  });
}

function moneyText(v: number): string {
  return v === 0 ? "-" : fmtRp(v);
}

function minusText(v: number): string {
  return v === 0 ? "-" : fmtNum(v, 2);
}

const scopeCols: Column<ScopeRow>[] = [
  {
    key: "name",
    label: "Lingkup",
    width: 154,
    render: (r) => (
      <View style={{ gap: 1 }}>
        <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, fontWeight: "600", color: C.ink(), numberOfLines: 1 }}>{r.name}</Text>
        <Text style={{ fontFamily: SANS, fontSize: 10.5, lineHeight: 14, color: C.mutedInk(), numberOfLines: 1 }}>
          {r.scopeType === "group" ? `Grup · ${r.members.join(" + ")}` : "Unit tunggal"}
        </Text>
      </View>
    ),
  },
  { key: "kgKeluar", label: "Kg Keluar", width: 82, align: "right", mono: true, render: (r) => fmtNum(r.kgKeluar, 2) },
  {
    key: "selisih",
    label: "Selisih kg",
    width: 82,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, textAlign: "right", color: Math.abs(r.selisihKg) > 0.0001 ? C.accent() : C.mutedInk() }}>
        {minusText(r.selisihKg)}
      </Text>
    ),
  },
  { key: "revenue", label: "Penjualan", width: 116, align: "right", mono: true, render: (r) => fmtRp(r.revenue) },
  { key: "purchase", label: "Pembelian TBS", width: 116, align: "right", mono: true, render: (r) => moneyText(r.purchaseTbs) },
  { key: "garden", label: "Buah Kebun", width: 100, align: "right", mono: true, render: (r) => moneyText(r.gardenNet) },
  { key: "daily", label: "Biaya Harian", width: 100, align: "right", mono: true, render: (r) => moneyText(r.dailyExpenses) },
  { key: "monthly", label: "Biaya Bulanan", width: 100, align: "right", mono: true, render: (r) => moneyText(r.monthlyTotal) },
  { key: "cost", label: "Total Biaya", width: 116, align: "right", mono: true, render: (r) => fmtRp(r.totalCost) },
  {
    key: "profit",
    label: "Laba",
    width: 118,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.profit < 0 ? C.accent() : C.ink() }}>
        {fmtRp(r.profit)}
      </Text>
    ),
  },
  { key: "margin", label: "Margin", width: 64, align: "right", mono: true, tone: "muted", render: (r) => pct(r.margin) },
];

function makeSaleCols(closed: boolean): Column<SaleRow>[] {
  return [
  { key: "date", label: "Tanggal", width: 84, mono: true, render: (r) => fmtDate(r.date) },
  { key: "scope", label: "Lingkup", width: 152, strong: true, render: (r) => r.scopeName },
  { key: "driver", label: "Supir", width: 104, tone: "muted", render: (r) => r.driverName || "-" },
  { key: "partner", label: "Pembeli (SPB)", width: 112, tone: "muted", render: (r) => r.partnerName || "-" },
  { key: "kg", label: "Berat (kg)", width: 80, align: "right", mono: true, render: (r) => fmtNum(r.kg, 2) },
  { key: "price", label: "Harga", width: 84, align: "right", mono: true, render: (r) => fmtRp(r.price) },
  { key: "amount", label: "Jumlah", width: 118, align: "right", mono: true, strong: true, render: (r) => fmtRp(r.amount) },
  { key: "loding", label: "Loding Ram", width: 140, render: (r) => r.lodingRam },
  { key: "note", label: "Catatan", width: 120, tone: "muted", render: (r) => r.note || "-" },
  {
    key: "aksi",
    label: "Aksi",
    width: 128,
    render: (r) => {
      if (closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
      return (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`sale-edit-${r.id}`} onPress={() => openSaleEdit(r)} />
          <Btn label="Hapus" small kind="danger" testID={`sale-delete-${r.id}`} onPress={() => deleteSale(r)} />
        </View>
      );
    },
  },
];
}

function makeMonthlyCols(closed: boolean): Column<MonthlyRow>[] {
  return [
  { key: "unit", label: "Unit", width: 116, strong: true, render: (r) => r.unitName },
  { key: "cat", label: "Kategori", width: 140, tone: "muted", render: (r) => r.categoryName },
  { key: "name", label: "Uraian", width: 200, render: (r) => r.name || "-" },
  { key: "note", label: "Catatan", width: 150, tone: "muted", render: (r) => r.note || "-" },
  { key: "amount", label: "Jumlah", width: 124, align: "right", mono: true, strong: true, render: (r) => fmtRp(r.amount) },
  {
    key: "aksi",
    label: "Aksi",
    width: 128,
    render: (r) => {
      if (closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
      return (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`monthly-edit-${r.id}`} onPress={() => openMonthlyEdit(r)} />
          <Btn label="Hapus" small kind="danger" testID={`monthly-delete-${r.id}`} onPress={() => deleteMonthly(r)} />
        </View>
      );
    },
  },
];
}

function SaleModal() {
  const saving = signal(false);
  const f = () => saleForm()!;
  const set = (patch: Partial<SaleForm>) => saleForm.update((old) => (old ? { ...old, ...patch } : old));
  const amount = () => Math.round(parseNum(f().kg) * parseNum(f().price));

  const save = async () => {
    if (!saleForm()) return;
    const iso = parseDateInput(f().date);
    if (!iso) {
      notify("Tanggal harus format dd/mm/yyyy, misalnya 06/05/2026.", "err");
      return;
    }
    const sc = parseScope(f().scope);
    if (!sc.scopeType || sc.scopeId <= 0) {
      notify("Pilih unit atau grup penjualan.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/sales/save", {
          id: f().id,
          scopeType: sc.scopeType,
          scopeId: sc.scopeId,
          date: iso,
          driverId: parseInt(f().driverId || "0", 10) || 0,
          partnerId: parseInt(f().partnerId || "0", 10) || 0,
          kg: parseNum(f().kg),
          price: parseNum(f().price),
          lodingRam: f().lodingRam,
          note: f().note,
        }),
      "Penjualan tersimpan.",
    );
    saving.set(false);
    if (res) saleForm.set(null);
  };

  return (
    <If when={saleForm()}>
      <Modal
        title={f().id > 0 ? "Ubah penjualan TBS" : "Catat penjualan TBS"}
        subtitle="Penjualan dicatat per unit tunggal atau per grup. Jumlah = berat x harga; loding ram wajib diisi."
        onClose={() => saleForm.set(null)}
        width={640}
        testID="sale-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => saleForm.set(null)} testID="sale-cancel" />
            <Btn label="Simpan penjualan" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="sale-save" />
          </View>
        }
      >
        <If when={eligibleScopes().length > 0} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.accent() }}>Belum ada lingkup penjualan yang bisa dipilih. Tambahkan unit atau grup di Master Data.</Text>}>
          <Field label="Unit / grup penjualan" hint="Unit yang sudah tergabung dalam grup harus dijual lewat grupnya.">
            <Picker value={f().scope} options={eligibleScopes()} onChange={(v) => set({ scope: v })} placeholder="Pilih unit atau grup" title="Pilih lingkup penjualan" testID="sale-scope" />
          </Field>
        </If>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Tanggal" hint="dd/mm/yyyy atau pilih" width={176}>
            <DateInput value={f().date} onChange={(v) => set({ date: v })} placeholder="06/05/2026" testID="sale-date" />
          </Field>
          <Field label="Berat TBS (kg)" flex={1}>
            <TInput value={f().kg} onChange={(v) => set({ kg: v })} placeholder="0" mono numeric align="right" testID="sale-kg" />
          </Field>
          <Field label="Harga jual (Rp/kg)" flex={1}>
            <TInput value={f().price} onChange={(v) => set({ price: v })} placeholder="0" mono numeric align="right" testID="sale-price" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Supir" flex={1}>
            <Picker value={f().driverId} options={driverOptions()} onChange={(v) => set({ driverId: v })} placeholder="Pilih supir" title="Pilih supir" testID="sale-driver" />
          </Field>
          <Field label="Pembeli (SPB)" flex={1}>
            <Picker value={f().partnerId} options={buyerOptions()} onChange={(v) => set({ partnerId: v })} placeholder="Pilih pembeli" title="Pilih pembeli" testID="sale-buyer" />
          </Field>
        </View>
        <Field label="Loding ram (asal muat)" hint="Wajib, contoh: KP.BONE, SBR C atau KM 6.">
          <TInput value={f().lodingRam} onChange={(v) => set({ lodingRam: v })} placeholder="Asal muat truk" testID="sale-loding" />
        </Field>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional" testID="sale-note" />
        </Field>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, flexDirection: "row", justifyContent: "space-between", alignItems: "center" }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Jumlah penjualan</Text>
          <Text style={{ fontFamily: MONO, fontSize: 14, fontWeight: "600", color: C.ink() }}>{fmtRp(amount())}</Text>
        </View>
      </Modal>
    </If>
  );
}

function MonthlyModal() {
  const saving = signal(false);
  const f = () => monthlyForm()!;
  const set = (patch: Partial<MonthlyForm>) => monthlyForm.update((old) => (old ? { ...old, ...patch } : old));

  const save = async () => {
    if (!monthlyForm()) return;
    const unitId = parseInt(f().unitId || "0", 10) || 0;
    const categoryId = parseInt(f().categoryId || "0", 10) || 0;
    if (unitId <= 0) {
      notify("Pilih unit untuk biaya bulanan.", "err");
      return;
    }
    if (categoryId <= 0) {
      notify("Pilih kategori biaya bulanan.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/monthly/save", {
          id: f().id,
          period: period(),
          unitId,
          categoryId,
          name: f().name,
          amount: parseNum(f().amount),
          note: f().note,
        }),
      "Biaya bulanan tersimpan.",
    );
    saving.set(false);
    if (res) monthlyForm.set(null);
  };

  return (
    <If when={monthlyForm()}>
      <Modal
        title={f().id > 0 ? "Ubah biaya bulanan unit" : "Tambah biaya bulanan unit"}
        subtitle={`Biaya rutin bulan ${periodLabel(period())} yang dibebankan ke laba unit, tanpa mengurangi saldo kas timbangan. Otomatis dijurnal di akhir bulan.`}
        onClose={() => monthlyForm.set(null)}
        width={600}
        testID="monthly-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => monthlyForm.set(null)} testID="monthly-cancel" />
            <Btn label="Simpan biaya" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="monthly-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Unit" flex={1}>
            <Picker value={f().unitId} options={unitOptions()} onChange={(v) => set({ unitId: v })} placeholder="Pilih unit" title="Pilih unit" testID="monthly-unit" />
          </Field>
          <Field label="Kategori" flex={1}>
            <Picker value={f().categoryId} options={categoryOptions()} onChange={(v) => set({ categoryId: v })} placeholder="Pilih kategori" title="Pilih kategori biaya" testID="monthly-category" />
          </Field>
        </View>
        <Field label="Uraian biaya" hint="Contoh: Gaji admin, sewa mobil, listrik.">
          <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama biaya" testID="monthly-name" />
        </Field>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Jumlah (Rp)" flex={1}>
            <TInput value={f().amount} onChange={(v) => set({ amount: v })} placeholder="0" mono numeric format="money" align="right" testID="monthly-amount" onSubmit={save} />
          </Field>
          <Field label="Catatan" flex={1}>
            <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional" testID="monthly-note" />
          </Field>
        </View>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, flexDirection: "row", justifyContent: "space-between", alignItems: "center" }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Jumlah biaya bulanan</Text>
          <Text style={{ fontFamily: MONO, fontSize: 14, fontWeight: "600", color: C.ink() }}>{fmtRp(parseNum(f().amount))}</Text>
        </View>
      </Modal>
    </If>
  );
}

export default function Penjualan() {
  const scopesQ = query(
    () => period(),
    () => call<ScopesResponse>("/reports/scopes", { period: period() }),
  );
  const salesQ = query(
    () => [period(), scopeFilter()],
    () => {
      const sc = parseScope(scopeFilter());
      return call<SalesList>("/sales/list", { period: period(), scopeType: sc.scopeType, scopeId: sc.scopeId });
    },
  );
  const monthlyQ = query(
    () => period(),
    () => call<MonthlyList>("/monthly/list", { period: period() }),
  );

  const closed = () => scopesQ.data()?.closed || false;

  const exportExtra = () => {
    const sc = parseScope(scopeFilter());
    return { scopeType: sc.scopeType || "", scopeId: sc.scopeId || 0 };
  };
  const exportLabel = () => {
    const hit = filterOptions().find((o) => o.value === scopeFilter());
    return `Penjualan TBS ${hit && scopeFilter() ? hit.label : "semua lingkup"}`;
  };

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Buku harian"
        title="Penjualan TBS"
        subtitle="Penjualan per unit dan grup dengan loding ram, lalu laba tiap lingkup setelah pembelian TBS, buah kebun, dan biaya."
        actions={
          <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>
            <Btn label="Ekspor CSV" kind="secondary" testID="export-penjualan-csv" onPress={() => runExport("penjualan", "csv", exportExtra(), exportLabel())} />
            <Btn label="Ekspor PDF" kind="secondary" testID="export-penjualan-pdf" onPress={() => runExport("penjualan", "pdf", exportExtra(), exportLabel())} />
            <Btn label="Catat penjualan" kind="primary" testID="sale-add" disabled={closed() || eligibleScopes().length === 0} onPress={() => openSaleNew()} />
          </View>
        }
      />

      <If when={closed()}>
        <View style={{ backgroundColor: C.secondary(), borderLeftWidth: 3, borderLeftColor: C.accent(), borderRadius: R() + 1, paddingHorizontal: 12, paddingVertical: 9 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>
            Periode {periodLabel(period())} sudah ditutup. Penjualan dan biaya bulanan terkunci; buka kembali lewat menu Tutup Buku untuk mengubah.
          </Text>
        </View>
      </If>

      <If when={salesQ.data()}>
        {(s) => (
          <StatRow>
            <Stat label="Transaksi penjualan" value={String(s().rows.length)} hint={scopeFilter() ? "Sesuai lingkup terpilih" : "Semua lingkup"} />
            <Stat label="Berat terjual" value={fmtKg(s().totalKg)} hint="Total kg keluar" testID="sales-total-kg" />
            <Stat label="Nilai penjualan" value={fmtRp(s().totalAmount)} hint={s().totalKg > 0 ? `Rata-rata ${fmtRp(s().totalAmount / s().totalKg)} per kg` : "Belum ada penjualan"} tone="primary" testID="sales-total-amount" />
          </StatRow>
        )}
      </If>

      <Card
        title="Penjualan TBS"
        subtitle={`${periodLabel(period())}${salesQ.data() ? ` · ${salesQ.data()!.rows.length} transaksi · ${fmtKg(salesQ.data()!.totalKg)} · ${fmtRp(salesQ.data()!.totalAmount)}` : ""}`}
        actions={
          <View style={{ width: 250 }}>
            <Picker value={scopeFilter()} options={filterOptions()} onChange={(v) => scopeFilter.set(v)} placeholder="Semua lingkup" title="Saring lingkup penjualan" testID="sales-filter" />
          </View>
        }
      >
        <If when={salesQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat penjualan: {salesQ.error()}</Text>
        </If>
        <If when={salesQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat penjualan..."}</Text>}>
          <DataTable columns={makeSaleCols(salesQ.data()!.closed)} rows={salesQ.data()!.rows} rowKey={(r) => r.id} empty="Belum ada penjualan TBS pada lingkup dan periode ini." testID="sales-table" />
        </If>
      </Card>

      <Card
        title="Laba per lingkup"
        subtitle="Penjualan dikurangi pembelian TBS, buah kebun neto, biaya harian unit, dan biaya bulanan unit. Selisih kg = kg terjual dikurangi kg masuk (timbangan + buah kebun)."
      >
        <If when={scopesQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat laba lingkup: {scopesQ.error()}</Text>
        </If>
        <If when={scopesQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat laba lingkup..."}</Text>}>
          <DataTable columns={scopeCols} rows={scopesQ.data()!.rows} rowKey={(r) => `${r.scopeType}:${r.scopeId}`} empty="Belum ada unit atau grup untuk dihitung." testID="scopes-table" />
        </If>
      </Card>

      <Card
        title="Biaya bulanan unit"
        subtitle={`Biaya rutin per unit pada ${periodLabel(period())}${monthlyQ.data() ? ` · ${monthlyQ.data()!.rows.length} baris · total ${fmtRp(monthlyQ.data()!.total)}` : ""}`}
        actions={<Btn label="Tambah biaya" kind="primary" small testID="monthly-add" disabled={monthlyQ.data()?.closed || false} onPress={() => openMonthlyNew()} />}
      >
        <If when={monthlyQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat biaya bulanan: {monthlyQ.error()}</Text>
        </If>
        <If when={monthlyQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat biaya bulanan..."}</Text>}>
          <DataTable columns={makeMonthlyCols(monthlyQ.data()!.closed)} rows={monthlyQ.data()!.rows} rowKey={(r) => r.id} empty="Belum ada biaya bulanan pada periode ini." testID="monthly-table" />
        </If>
      </Card>

      <SaleModal />
      <MonthlyModal />
    </View>
  );
}
