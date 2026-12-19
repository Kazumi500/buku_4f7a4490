// Kas Pusat: central cashbook with mandatory funding source for cash in, per-pos and per-source summaries.
import { signal, Text, View } from "nsh";
import { call, type Bootstrap, type KasRow, type KasSheet, type NameAmount, type PosSummary } from "../api";
import { defaultEntryDate, fmtDate, fmtRp, numText, parseDateInput, parseMoney, periodLabel } from "../fmt";
import { boot, notify, period, query, run, runExport } from "../state";
import { MONO, SANS } from "../fonts";
import {
  askConfirm,
  Btn,
  C,
  Card,
  DataTable,
  DateInput,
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
import OpeningModal, { type OpeningTarget } from "./OpeningModal";

const openingTarget = signal<OpeningTarget | null>(null);

interface KasForm {
  id: number;
  kind: "masuk" | "keluar";
  date: string;
  person: string;
  description: string;
  amount: string;
  posId: string;
  source: string;
  unitId: string;
}
const kasForm = signal<KasForm | null>(null);

function posOptions(): Option[] {
  const b = boot();
  const out: Option[] = [];
  if (!b) return out;
  for (const p of b.cashPos) if (p.active) out.push({ value: String(p.id), label: p.name });
  return out;
}

function sourceOptions(): Option[] {
  const b = boot();
  return b ? b.kasSources.map((s) => ({ value: s, label: s })) : [];
}

function unitSourceOptions(): Option[] {
  const b = boot();
  const out: Option[] = [{ value: "0", label: "Tanpa unit" }];
  if (!b) return out;
  for (const u of b.units) out.push({ value: String(u.id), label: u.name, hint: u.code });
  return out;
}

function openKasNew(kind: "masuk" | "keluar") {
  const b = boot();
  const pos = b ? b.cashPos.find((p) => p.active) : null;
  kasForm.set({
    id: 0,
    kind,
    date: fmtDate(defaultEntryDate(period())),
    person: "",
    description: "",
    amount: "",
    posId: pos ? String(pos.id) : "",
    source: kind === "masuk" ? "" : "",
    unitId: "0",
  });
}

function openKasEdit(r: KasRow) {
  const b = boot();
  kasForm.set({
    id: r.id,
    kind: r.kind === "masuk" ? "masuk" : "keluar",
    date: fmtDate(r.date),
    person: r.person,
    description: r.description,
    amount: numText(r.amount),
    posId: String(r.posId),
    source: r.source,
    unitId: r.unitId ? String(r.unitId) : "0",
  });
  // Keep the stored source selectable even when it is no longer in the suggestions list.
  if (r.source && b && !b.kasSources.some((s) => s.toLowerCase() === r.source.toLowerCase())) {
    boot.set({ ...b, kasSources: [...b.kasSources, r.source] });
  }
}

function deleteKas(r: KasRow) {
  askConfirm({
    title: "Hapus transaksi kas pusat?",
    message: `Transaksi ${r.kind === "masuk" ? "dana masuk" : "pengeluaran"} tanggal ${fmtDate(r.date)} sebesar ${fmtRp(r.amount)} (${r.description}) akan dihapus beserta jurnalnya.`,
    okLabel: "Hapus transaksi",
    danger: true,
    run: () => {
      run(() => call("/kas/delete", { id: r.id }), "Transaksi kas pusat dihapus.");
    },
  });
}

function makeKasCols(closed: boolean, positions: PosSummary[]): Column<KasRow>[] {
  const cols: Column<KasRow>[] = [
    { key: "date", label: "Tanggal", width: 84, mono: true, render: (r) => fmtDate(r.date) },
    { key: "person", label: "Nama", width: 112, render: (r) => r.person || "-" },
    {
      key: "desc",
      label: "Keterangan",
      width: 220,
      render: (r) => (
        <View style={{ gap: 2 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, color: C.ink() }}>{r.description}</Text>
          <If when={r.kind === "masuk"}>
            <Text style={{ fontFamily: SANS, fontSize: 10.5, lineHeight: 14, color: C.mutedInk() }}>{`Pos dana masuk: ${r.posName}`}</Text>
          </If>
        </View>
      ),
    },
    { key: "source", label: "Sumber", width: 122, tone: "muted", render: (r) => r.source || "-" },
    { key: "unit", label: "Unit", width: 96, tone: "muted", render: (r) => r.unitName || "-" },
    // Debet is one column for money in; kredit is split into one column per cash position.
    { key: "debet", label: "Debet", width: 122, align: "right", mono: true, render: (r) => (r.kind === "masuk" ? fmtRp(r.amount) : "-") },
  ];
  for (const p of positions) {
    cols.push({
      key: `kredit-${p.posId}`,
      label: p.name,
      width: 118,
      align: "right",
      mono: true,
      render: (r) => (r.kind === "keluar" && r.posId === p.posId ? fmtRp(r.amount) : "-"),
    });
  }
  cols.push({
    key: "saldo",
    label: "Saldo",
    width: 120,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.saldo < 0 ? C.accent() : C.ink() }}>{fmtRp(r.saldo)}</Text>
    ),
  });
  cols.push({
    key: "aksi",
    label: "Aksi",
    width: 126,
    render: (r) => {
      if (closed) return <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Terkunci</Text>;
      return (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`kas-edit-${r.id}`} onPress={() => openKasEdit(r)} />
          <Btn label="Hapus" small kind="danger" testID={`kas-delete-${r.id}`} onPress={() => deleteKas(r)} />
        </View>
      );
    },
  });
  return cols;
}

const posCols: Column<PosSummary>[] = [
  { key: "name", label: "Pos Kas", width: 170, strong: true, render: (r) => r.name },
  { key: "masuk", label: "Dana Masuk", width: 128, align: "right", mono: true, render: (r) => (r.masuk === 0 ? "-" : fmtRp(r.masuk)) },
  { key: "keluar", label: "Pengeluaran", width: 128, align: "right", mono: true, render: (r) => (r.keluar === 0 ? "-" : fmtRp(r.keluar)) },
  {
    key: "neto",
    label: "Neto",
    width: 128,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.masuk - r.keluar < 0 ? C.accent() : C.ink() }}>{fmtRp(r.masuk - r.keluar)}</Text>
    ),
  },
];

function NameAmountList(props: { items: NameAmount[]; empty: string }) {
  return (
    <If when={props.items.length > 0} else={<Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>{props.empty}</Text>}>
      <View>
        <Each of={props.items} key={(it, i) => `${it.name}:${i}`}>
          {(it) => (
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 10, paddingVertical: 5, borderBottomWidth: 1, borderBottomColor: C.border() }}>
              <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.ink(), flex: 1 }}>{it().name || "(tanpa nama)"}</Text>
              <Text style={{ fontFamily: MONO, fontSize: 12.5, fontWeight: "500", color: C.ink() }}>{fmtRp(it().amount)}</Text>
            </View>
          )}
        </Each>
      </View>
    </If>
  );
}

function KasModal() {
  const saving = signal(false);
  const f = () => kasForm()!;
  const set = (patch: Partial<KasForm>) => kasForm.update((old) => (old ? { ...old, ...patch } : old));

  const save = async () => {
    if (!kasForm()) return;
    const iso = parseDateInput(f().date);
    if (!iso) {
      notify("Tanggal harus format dd/mm/yyyy, misalnya 07/05/2026.", "err");
      return;
    }
    if (!f().description.trim()) {
      notify("Keterangan transaksi kas wajib diisi.", "err");
      return;
    }
    if (parseMoney(f().amount) <= 0) {
      notify("Nilai kas harus lebih dari nol.", "err");
      return;
    }
    if (f().kind === "masuk" && !f().source.trim()) {
      notify("Sumber dana masuk wajib dipilih.", "err");
      return;
    }
    const posId = parseInt(f().posId || "0", 10) || 0;
    if (posId <= 0) {
      notify("Pilih pos kas.", "err");
      return;
    }
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/kas/save", {
          id: f().id,
          date: iso,
          kind: f().kind,
          person: f().person,
          description: f().description,
          amount: parseMoney(f().amount),
          posId,
          source: f().kind === "masuk" ? f().source : "",
          unitId: parseInt(f().unitId || "0", 10) || 0,
        }),
      "Transaksi kas pusat tersimpan.",
    );
    saving.set(false);
    if (res) kasForm.set(null);
  };

  return (
    <If when={kasForm()}>
      <Modal
        title={f().id > 0 ? "Ubah transaksi kas pusat" : "Catat transaksi kas pusat"}
        subtitle="Dana masuk wajib menyebut sumbernya (setoran unit, modal, pinjaman, lain-lain). Pengeluaran dicatat per pos kas."
        onClose={() => kasForm.set(null)}
        width={640}
        testID="kas-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => kasForm.set(null)} testID="kas-cancel" />
            <Btn label="Simpan transaksi" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="kas-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10, alignItems: "flex-end" }}>
          <Field label="Jenis transaksi" flex={1}>
            <View style={{ flexDirection: "row", gap: 6 }}>
              <Btn label="Dana masuk" kind={f().kind === "masuk" ? "primary" : "secondary"} selected={f().kind === "masuk"} onPress={() => set({ kind: "masuk" })} testID="kas-kind-masuk" />
              <Btn label="Pengeluaran" kind={f().kind === "keluar" ? "primary" : "secondary"} selected={f().kind === "keluar"} onPress={() => set({ kind: "keluar", source: "" })} testID="kas-kind-keluar" />
            </View>
          </Field>
          <Field label="Tanggal" hint="dd/mm/yyyy atau pilih" width={176}>
            <DateInput value={f().date} onChange={(v) => set({ date: v })} placeholder="07/05/2026" testID="kas-date" />
          </Field>
          <Field label="Nilai (Rp)" flex={1}>
            <TInput value={f().amount} onChange={(v) => set({ amount: v })} placeholder="0" mono numeric format="money" align="right" testID="kas-amount" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Pos kas" flex={1}>
            <Picker value={f().posId} options={posOptions()} onChange={(v) => set({ posId: v })} placeholder="Pilih pos kas" title="Pilih pos kas" testID="kas-pos" />
          </Field>
          <If when={f().kind === "masuk"} else={<View style={{ flex: 1 }} />}>
            <Field label="Sumber dana masuk" hint="Wajib untuk dana masuk." flex={1}>
              <Picker value={f().source || null} options={sourceOptions()} onChange={(v) => set({ source: v })} placeholder="Pilih sumber dana" title="Pilih sumber dana masuk" testID="kas-source" />
            </Field>
          </If>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Nama orang / pengirim" flex={1}>
            <TInput value={f().person} onChange={(v) => set({ person: v })} placeholder="Contoh: HARIATI" testID="kas-person" />
          </Field>
          <If when={f().kind === "masuk"}>
            <Field label="Unit asal (opsional)" flex={1}>
              <Picker value={f().unitId} options={unitSourceOptions()} onChange={(v) => set({ unitId: v })} placeholder="Tanpa unit" title="Pilih unit asal dana" testID="kas-unit" />
            </Field>
          </If>
        </View>
        <Field label="Keterangan">
          <TInput value={f().description} onChange={(v) => set({ description: v })} placeholder="Contoh: Setoran penjualan KM 6 tahap 1" testID="kas-description" />
        </Field>
        <If when={f().kind === "masuk" && !f().source}>
          <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.accent() }}>Sumber dana masuk belum dipilih. Transaksi belum bisa disimpan sebelum sumbernya diisi.</Text>
        </If>
      </Modal>
    </If>
  );
}

export default function Kas() {
  const kasQ = query(
    () => period(),
    () => call<KasSheet>("/kas/sheet", { period: period() }),
  );

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Buku harian"
        title="Kas Pusat"
        subtitle="Kas perusahaan di luar unit: debet untuk dana masuk dengan sumber wajib, kredit per pos kas untuk pengeluaran, dan saldo berjalan."
        actions={
          <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>
            <Btn label="Ekspor CSV" kind="secondary" testID="export-kas-csv" onPress={() => runExport("kas", "csv", {}, "Buku kas pusat")} />
            <Btn label="Ekspor PDF" kind="secondary" testID="export-kas-pdf" onPress={() => runExport("kas", "pdf", {}, "Buku kas pusat")} />
            <Btn
              label="Saldo awal"
              kind="secondary"
              testID="kas-opening"
              onPress={() => {
                const s = kasQ.data();
                if (!s) return;
                openingTarget.set({ kind: "cash", refId: 0, unitName: "Kas Pusat", opening: s.opening, openingPeriod: s.openingPeriod, openingExplicit: s.openingExplicit });
              }}
            />
            <Btn label="Catat transaksi" kind="primary" testID="kas-add" disabled={kasQ.data()?.closed || false} onPress={() => openKasNew("masuk")} />
          </View>
        }
      />

      <If when={kasQ.error()}>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat kas pusat: {kasQ.error()}</Text>
      </If>

      <If when={kasQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat kas pusat..."}</Text>}>
        {(s) => (
          <View style={{ gap: 14 }}>
            <If when={s().closed}>
              <View style={{ backgroundColor: C.secondary(), borderLeftWidth: 3, borderLeftColor: C.accent(), borderRadius: R() + 1, paddingHorizontal: 12, paddingVertical: 9 }}>
                <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>
                  Periode {periodLabel(s().period)} sudah ditutup. Transaksi kas pusat terkunci; buka kembali lewat menu Tutup Buku untuk mengubah.
                </Text>
              </View>
            </If>

            <StatRow>
              <Stat label="Saldo Awal" value={fmtRp(s().opening)} hint={s().openingExplicit ? "Saldo awal tersimpan untuk periode ini" : s().openingPeriod ? `Berjalan dari titik ${s().openingPeriod}` : "Dihitung dari nol"} testID="kas-opening-val" />
              <Stat label="Dana Masuk" value={fmtRp(s().totalMasuk)} hint={`${s().sources.length} sumber dana`} testID="kas-total-masuk" />
              <Stat label="Pengeluaran" value={fmtRp(s().totalKeluar)} hint={`${s().byPersonOut.length} nama pengaju`} testID="kas-total-keluar" />
              <Stat label="Saldo Akhir" value={fmtRp(s().closing)} hint={`${s().rows.length} transaksi pada ${periodLabel(s().period)}`} tone={s().closing < 0 ? "accent" : "primary"} testID="kas-closing" />
            </StatRow>

            <Card title="Buku kas pusat" subtitle={`${periodLabel(s().period)} · debet untuk dana masuk, kredit per pos kas untuk pengeluaran, saldo berjalan dari saldo awal ditambah dana masuk dikurangi pengeluaran.`}>
              <DataTable columns={makeKasCols(s().closed, s().pos)} rows={s().rows} rowKey={(r) => r.id} empty="Belum ada transaksi kas pusat pada periode ini." testID="kas-table" />
            </Card>

            <View style={{ flexDirection: "row", gap: 14, flexWrap: "wrap", alignItems: "flex-start" }}>
              <View style={{ flex: 2, minWidth: 460 }}>
                <Card title="Ringkasan per pos kas" subtitle="Dana masuk dan pengeluaran dikelompokkan menurut pos kas.">
                  <DataTable columns={posCols} rows={s().pos} rowKey={(r) => r.posId} empty="Belum ada pos kas." testID="kas-pos-table" />
                </Card>
              </View>
              <View style={{ flex: 1, minWidth: 260 }}>
                <Card title="Sumber dana masuk" subtitle={`Total ${fmtRp(s().totalMasuk)}`}>
                  <NameAmountList items={s().sources} empty="Belum ada dana masuk pada periode ini." />
                </Card>
              </View>
              <View style={{ flex: 1, minWidth: 260 }}>
                <Card title="Pengeluaran per nama" subtitle={`Total ${fmtRp(s().totalKeluar)}`}>
                  <NameAmountList items={s().byPersonOut} empty="Belum ada pengeluaran pada periode ini." />
                </Card>
              </View>
            </View>
          </View>
        )}
      </If>

      <KasModal />
      <If when={openingTarget()}>{(t) => <OpeningModal target={t()} onClose={() => openingTarget.set(null)} />}</If>
    </View>
  );
}
