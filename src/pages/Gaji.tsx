// Gaji & Panjar: monthly payroll recap per employee and per category with panjar deductions.
import { signal, Text, View } from "nsh";
import { call, type PayrollRow, type PayrollSheet, type PayrollSummary } from "../api";
import { fmtNum, fmtRp, numText, parseNum, periodLabel } from "../fmt";
import { boot, notify, period, query, run, runExport } from "../state";
import { MONO, SANS } from "../fonts";
import {
  askConfirm,
  Btn,
  C,
  Card,
  DataTable,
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

interface PayrollForm {
  id: number;
  employeeId: string;
  name: string;
  position: string;
  category: string;
  base: string;
  allowance: string;
  hours: string;
  rate: string;
  panjar: string;
  note: string;
}
const payrollForm = signal<PayrollForm | null>(null);

function employeeOptions(): Option[] {
  const b = boot();
  const out: Option[] = [{ value: "0", label: "Tanpa master karyawan", hint: "Isi nama dan jabatan manual" }];
  if (!b) return out;
  for (const e of b.employees) {
    out.push({ value: String(e.id), label: e.name, hint: [e.position, e.category, e.active ? "" : "nonaktif"].filter(Boolean).join(" · ") });
  }
  return out;
}

function payrollCategoryOptions(): Option[] {
  const b = boot();
  const out: Option[] = [];
  const seen = new Set<string>();
  const add = (raw: string) => {
    const c = (raw || "").trim().toUpperCase();
    if (c && !seen.has(c)) {
      seen.add(c);
      out.push({ value: c, label: c });
    }
  };
  if (b) for (const c of b.payrollCategories) add(c);
  const form = payrollForm();
  if (form) add(form.category);
  return out;
}

function openPayrollNew() {
  const b = boot();
  payrollForm.set({
    id: 0,
    employeeId: "0",
    name: "",
    position: "",
    category: b && b.payrollCategories.length > 0 ? b.payrollCategories[0].toUpperCase() : "",
    base: "",
    allowance: "",
    hours: "",
    rate: "",
    panjar: "",
    note: "",
  });
}

function openPayrollEdit(r: PayrollRow) {
  const b = boot();
  // The master employee may have been deleted since this recap was saved.
  const knownEmployee = r.employeeId > 0 && b && b.employees.some((e) => e.id === r.employeeId);
  payrollForm.set({
    id: r.id,
    employeeId: knownEmployee ? String(r.employeeId) : "0",
    name: r.name,
    position: r.position,
    category: r.category,
    base: numText(r.base),
    allowance: numText(r.allowance),
    hours: numText(r.hours),
    rate: numText(r.rate),
    panjar: numText(r.panjar),
    note: r.note,
  });
}

function deletePayroll(r: PayrollRow) {
  askConfirm({
    title: "Hapus data gaji?",
    message: `Data gaji ${r.name} pada ${periodLabel(r.period)} dengan terima bersih ${fmtRp(r.net)} akan dihapus.`,
    okLabel: "Hapus data gaji",
    danger: true,
    run: () => {
      run(() => call("/payroll/delete", { id: r.id }), "Data gaji dihapus.");
    },
  });
}

function makePayrollCols(closed: boolean): Column<PayrollRow>[] {
  return [
    { key: "name", label: "Nama", width: 128, strong: true, render: (r) => r.name },
    { key: "position", label: "Jabatan", width: 150, tone: "muted", render: (r) => r.position || "-" },
    { key: "category", label: "Kategori", width: 108, render: (r) => r.category || "-" },
    { key: "base", label: "Gaji Pokok", width: 108, align: "right", mono: true, render: (r) => (r.base === 0 ? "-" : fmtRp(r.base)) },
    { key: "allowance", label: "Tunjangan", width: 100, align: "right", mono: true, render: (r) => (r.allowance === 0 ? "-" : fmtRp(r.allowance)) },
    { key: "hours", label: "Jam", width: 60, align: "right", mono: true, render: (r) => (r.hours === 0 ? "-" : fmtNum(r.hours, 1)) },
    { key: "rate", label: "Upah/Jam", width: 86, align: "right", mono: true, render: (r) => (r.rate === 0 ? "-" : fmtRp(r.rate)) },
    { key: "gross", label: "Bruto", width: 112, align: "right", mono: true, render: (r) => fmtRp(r.gross) },
    { key: "panjar", label: "Panjar", width: 104, align: "right", mono: true, render: (r) => (r.panjar === 0 ? "-" : fmtRp(r.panjar)) },
    {
      key: "net",
      label: "Terima Bersih",
      width: 118,
      align: "right",
      render: (r) => (
        <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.net < 0 ? C.accent() : C.ink() }}>{fmtRp(r.net)}</Text>
      ),
    },
    { key: "note", label: "Catatan", width: 120, tone: "muted", render: (r) => r.note || "-" },
    {
      key: "aksi",
      label: "Aksi",
      width: 126,
      render: (r) => {
        if (closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
        return (
          <View style={{ flexDirection: "row", gap: 4 }}>
            <Btn label="Ubah" small kind="secondary" testID={`payroll-edit-${r.id}`} onPress={() => openPayrollEdit(r)} />
            <Btn label="Hapus" small kind="danger" testID={`payroll-delete-${r.id}`} onPress={() => deletePayroll(r)} />
          </View>
        );
      },
    },
  ];
}

const summaryCols: Column<PayrollSummary>[] = [
  { key: "name", label: "Kategori", width: 160, strong: true, render: (r) => r.name },
  { key: "count", label: "Orang", width: 70, align: "right", mono: true, render: (r) => String(r.count) },
  { key: "gross", label: "Bruto", width: 130, align: "right", mono: true, render: (r) => fmtRp(r.gross) },
  { key: "panjar", label: "Panjar", width: 116, align: "right", mono: true, render: (r) => (r.panjar === 0 ? "-" : fmtRp(r.panjar)) },
  { key: "net", label: "Terima Bersih", width: 130, align: "right", mono: true, strong: true, render: (r) => fmtRp(r.net) },
];

function PayrollModal() {
  const saving = signal(false);
  const f = () => payrollForm()!;
  const set = (patch: Partial<PayrollForm>) => payrollForm.update((old) => (old ? { ...old, ...patch } : old));

  const gross = () => parseNum(f().base) + parseNum(f().allowance) + Math.round(parseNum(f().hours) * parseNum(f().rate));
  const net = () => gross() - parseNum(f().panjar);

  const pickEmployee = (id: string) => {
    const b = boot();
    const emp = b ? b.employees.find((e) => String(e.id) === id) : null;
    if (!emp) {
      set({ employeeId: "0" });
      return;
    }
    set({
      employeeId: id,
      name: emp.name,
      position: emp.position,
      category: emp.category || f().category,
      base: emp.base > 0 ? numText(emp.base) : f().base,
      allowance: emp.allowance > 0 ? numText(emp.allowance) : f().allowance,
      rate: emp.rate > 0 ? numText(emp.rate) : f().rate,
    });
  };

  const save = async () => {
    if (!payrollForm()) return;
    if (!f().name.trim()) {
      notify("Nama karyawan wajib diisi.", "err");
      return;
    }
    if (!f().category.trim()) {
      notify("Kategori gaji wajib dipilih.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/payroll/save", {
          id: f().id,
          period: period(),
          employeeId: parseInt(f().employeeId || "0", 10) || 0,
          name: f().name,
          position: f().position,
          category: f().category,
          base: parseNum(f().base),
          allowance: parseNum(f().allowance),
          hours: parseNum(f().hours),
          rate: parseNum(f().rate),
          panjar: parseNum(f().panjar),
          note: f().note,
        }),
      "Data gaji tersimpan.",
    );
    saving.set(false);
    if (res) payrollForm.set(null);
  };

  return (
    <If when={payrollForm()}>
      <Modal
        title={f().id > 0 ? "Ubah data gaji & panjar" : "Tambah data gaji & panjar"}
        subtitle={`Rekap gaji ${periodLabel(period())}. Bruto = gaji pokok + tunjangan + (jam x upah per jam). Terima bersih = bruto - panjar.`}
        onClose={() => payrollForm.set(null)}
        width={660}
        testID="payroll-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => payrollForm.set(null)} testID="payroll-cancel" />
            <Btn label="Simpan data gaji" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="payroll-save" />
          </View>
        }
      >
        <Field label="Ambil dari master karyawan" hint="Pilih karyawan untuk mengisi nama, jabatan, kategori, dan nilai dasar dari Master Data.">
          <Picker value={f().employeeId} options={employeeOptions()} onChange={pickEmployee} placeholder="Tanpa master karyawan" title="Pilih karyawan" testID="payroll-employee" />
        </Field>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Nama karyawan" flex={1}>
            <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama lengkap" testID="payroll-name" />
          </Field>
          <Field label="Jabatan" flex={1}>
            <TInput value={f().position} onChange={(v) => set({ position: v })} placeholder="Contoh: Operator" testID="payroll-position" />
          </Field>
          <Field label="Kategori gaji" width={160}>
            <Picker value={f().category || null} options={payrollCategoryOptions()} onChange={(v) => set({ category: v })} placeholder="Pilih kategori" title="Pilih kategori gaji" testID="payroll-category" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Gaji pokok (Rp)" flex={1}>
            <TInput value={f().base} onChange={(v) => set({ base: v })} placeholder="0" mono numeric format="money" align="right" testID="payroll-base" />
          </Field>
          <Field label="Tunjangan (Rp)" flex={1}>
            <TInput value={f().allowance} onChange={(v) => set({ allowance: v })} placeholder="0" mono numeric format="money" align="right" testID="payroll-allowance" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Jam kerja" flex={1}>
            <TInput value={f().hours} onChange={(v) => set({ hours: v })} placeholder="0" mono numeric align="right" testID="payroll-hours" />
          </Field>
          <Field label="Upah per jam (Rp)" flex={1}>
            <TInput value={f().rate} onChange={(v) => set({ rate: v })} placeholder="0" mono numeric format="money" align="right" testID="payroll-rate" />
          </Field>
          <Field label="Panjar (Rp)" flex={1}>
            <TInput value={f().panjar} onChange={(v) => set({ panjar: v })} placeholder="0" mono numeric format="money" align="right" testID="payroll-panjar" />
          </Field>
        </View>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional, misalnya panjar mingguan" testID="payroll-note" />
        </Field>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 4 }}>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Gaji pokok + tunjangan + upah jam</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(gross())}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Dikurangi panjar</Text>
            <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(parseNum(f().panjar))}</Text>
          </View>
          <View style={{ flexDirection: "row", justifyContent: "space-between" }}>
            <Text style={{ fontFamily: SANS, fontSize: 12, fontWeight: "600", color: C.ink() }}>Terima bersih</Text>
            <Text style={{ fontFamily: MONO, fontSize: 13, fontWeight: "600", color: C.ink() }}>{fmtRp(net())}</Text>
          </View>
        </View>
      </Modal>
    </If>
  );
}

export default function Gaji() {
  const payrollQ = query(
    () => period(),
    () => call<PayrollSheet>("/payroll/sheet", { period: period() }),
  );

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Buku harian"
        title="Gaji & Panjar"
        subtitle="Rekap gaji bulanan per karyawan dan per kategori: gaji pokok, tunjangan, upah per jam, panjar, dan terima bersih."
        actions={
          <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>
            <Btn label="Ekspor CSV" kind="secondary" testID="export-gaji-csv" onPress={() => runExport("gaji", "csv", {}, "Rekap gaji dan panjar")} />
            <Btn label="Ekspor PDF" kind="secondary" testID="export-gaji-pdf" onPress={() => runExport("gaji", "pdf", {}, "Rekap gaji dan panjar")} />
            <Btn label="Tambah karyawan" kind="primary" testID="payroll-add" disabled={payrollQ.data()?.closed || false} onPress={() => openPayrollNew()} />
          </View>
        }
      />

      <If when={payrollQ.error()}>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat gaji: {payrollQ.error()}</Text>
      </If>

      <If when={payrollQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat data gaji..."}</Text>}>
        {(s) => (
          <View style={{ gap: 14 }}>
            <If when={s().closed}>
              <View style={{ backgroundColor: C.secondary(), borderLeftWidth: 3, borderLeftColor: C.accent(), borderRadius: R() + 1, paddingHorizontal: 12, paddingVertical: 9 }}>
                <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>
                  Periode {periodLabel(s().period)} sudah ditutup. Rekap gaji terkunci; buka kembali lewat menu Tutup Buku untuk mengubah.
                </Text>
              </View>
            </If>
            <StatRow>
              <Stat label="Karyawan" value={String(s().rows.length)} hint={`Rekap ${periodLabel(s().period)}`} />
              <Stat label="Total Bruto" value={fmtRp(s().totalGross)} hint="Gaji pokok, tunjangan, dan upah jam" testID="payroll-total-gross" />
              <Stat label="Total Panjar" value={fmtRp(s().totalPanjar)} hint="Potongan panjar yang sudah diambil" testID="payroll-total-panjar" />
              <Stat label="Terima Bersih" value={fmtRp(s().totalNet)} hint="Bruto dikurangi panjar" tone="primary" testID="payroll-total-net" />
            </StatRow>
            <Card
              title="Rekap gaji & panjar"
              subtitle={`${periodLabel(s().period)} · ${s().rows.length} karyawan · bruto ${fmtRp(s().totalGross)} · panjar ${fmtRp(s().totalPanjar)} · terima bersih ${fmtRp(s().totalNet)}. Rekap ini bersifat memo operasional, belum dijurnal.`}
            >
              <DataTable columns={makePayrollCols(s().closed)} rows={s().rows} rowKey={(r) => r.id} empty="Belum ada data gaji pada periode ini." testID="payroll-table" />
            </Card>
            <Card title="Rekap per kategori" subtitle="Jumlah orang, bruto, panjar, dan terima bersih tiap kategori gaji.">
              <DataTable columns={summaryCols} rows={s().summary} rowKey={(r) => r.name} empty="Belum ada kategori gaji yang terpakai." testID="payroll-summary" />
            </Card>
          </View>
        )}
      </If>

      <PayrollModal />
    </View>
  );
}
