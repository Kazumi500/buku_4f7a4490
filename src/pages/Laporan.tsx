// Laporan & Ekspor: CSV/PDF exports for every report, ledger trial balance, and stored opening balances.
import { signal, Text, View } from "nsh";
import { call, type Bootstrap, type LedgerRow, type LedgerSummary, type OpeningRow } from "../api";
import { fmtRp, periodLabel } from "../fmt";
import { boot, exports, notify, period, query, runExport } from "../state";
import { MONO, SANS } from "../fonts";
import {
  Btn,
  C,
  Card,
  DataTable,
  Empty,
  PageTitle,
  Picker,
  Pill,
  R,
  Stat,
  StatRow,
  type Column,
  type Option,
} from "../ui";

interface OpeningList {
  rows: OpeningRow[];
}

const lapUnit = signal("");
const lapScope = signal("");

function parseScope(v: string): { scopeType: string; scopeId: number } {
  const parts = v.split(":");
  return { scopeType: parts[0] || "", scopeId: parseInt(parts[1] || "0", 10) || 0 };
}

function unitOptions(): Option[] {
  const b = boot();
  return b ? b.units.map((u) => ({ value: String(u.id), label: u.name, hint: u.code })) : [];
}

function scopeOptions(): Option[] {
  const b: Bootstrap | null = boot();
  const out: Option[] = [{ value: "", label: "Semua lingkup", hint: "Seluruh unit dan grup" }];
  if (!b) return out;
  const inGroup = new Set<number>();
  for (const g of b.groups) {
    for (const id of g.unitIds) inGroup.add(id);
    out.push({ value: `group:${g.id}`, label: g.name, hint: "Grup" });
  }
  for (const u of b.units) if (!inGroup.has(u.id)) out.push({ value: `unit:${u.id}`, label: u.name, hint: "Unit tunggal" });
  return out;
}

function typeLabel(t: string): string {
  if (t === "aset") return "Aset";
  if (t === "kewajiban" || t === "liabilitas") return "Liabilitas";
  if (t === "ekuitas") return "Ekuitas";
  if (t === "pendapatan") return "Pendapatan";
  if (t === "beban") return "Beban";
  return t;
}

const ledgerCols: Column<LedgerRow>[] = [
  { key: "code", label: "Kode", width: 74, mono: true, strong: true, render: (r) => r.code },
  { key: "name", label: "Nama Akun", width: 220, render: (r) => r.name },
  { key: "type", label: "Tipe", width: 96, tone: "muted", render: (r) => typeLabel(r.type) },
  { key: "debit", label: "Debit", width: 130, align: "right", mono: true, render: (r) => (r.debit === 0 ? "-" : fmtRp(r.debit)) },
  { key: "credit", label: "Kredit", width: 130, align: "right", mono: true, render: (r) => (r.credit === 0 ? "-" : fmtRp(r.credit)) },
  {
    key: "balance",
    label: "Saldo",
    width: 136,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.balance < 0 ? C.accent() : C.ink() }}>{fmtRp(r.balance)}</Text>
    ),
  },
];

const openingCols: Column<OpeningRow>[] = [
  { key: "kind", label: "Jenis", width: 100, render: (r) => (r.kind === "cash" ? "Kas Pusat" : "Unit") },
  { key: "name", label: "Nama", width: 180, strong: true, render: (r) => r.name || "-" },
  { key: "period", label: "Mulai Periode", width: 110, mono: true, render: (r) => r.period },
  {
    key: "amount",
    label: "Saldo Awal",
    width: 140,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: r.amount < 0 ? C.accent() : C.ink() }}>{fmtRp(r.amount)}</Text>
    ),
  },
];

function ExportRow(props: { title: string; desc: string; kind: string; extra?: any; onCheck?: () => boolean; children?: any }) {
  return (
    <View style={{ flexDirection: "row", alignItems: "center", gap: 12, paddingVertical: 10, borderBottomWidth: 1, borderBottomColor: C.border(), flexWrap: "wrap" }}>
      <View style={{ flex: 2, minWidth: 240, gap: 2 }}>
        <Text style={{ fontFamily: SANS, fontSize: 13, fontWeight: "600", color: C.ink() }}>{props.title}</Text>
        <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 16, color: C.mutedInk() }}>{props.desc}</Text>
      </View>
      <If when={props.children}>
        <View style={{ width: 220 }}>{props.children}</View>
      </If>
      <View style={{ flexDirection: "row", gap: 6 }}>
        <Btn
          label="CSV"
          small
          kind="secondary"
          testID={`lap-${props.kind}-csv`}
          accessibilityLabel={`Ekspor ${props.title} ke CSV`}
          onPress={() => {
            if (props.onCheck && !props.onCheck()) return;
            runExport(props.kind, "csv", props.extra || {}, props.title);
          }}
        />
        <Btn
          label="PDF"
          small
          kind="primary"
          testID={`lap-${props.kind}-pdf`}
          accessibilityLabel={`Ekspor ${props.title} ke PDF`}
          onPress={() => {
            if (props.onCheck && !props.onCheck()) return;
            runExport(props.kind, "pdf", props.extra || {}, props.title);
          }}
        />
      </View>
    </View>
  );
}

export default function Laporan() {
  const ledgerQ = query(
    () => period(),
    () => call<LedgerSummary>("/ledger/summary", { period: period() }),
  );
  const openingQ = query(
    () => [period()],
    () => call<OpeningList>("/opening/list", {}),
  );

  const chosenUnit = () => {
    const b = boot();
    const cur = parseInt(lapUnit() || "0", 10) || 0;
    if (b && cur > 0 && b.units.some((u) => u.id === cur)) return cur;
    return b && b.units.length > 0 ? b.units[0].id : 0;
  };

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Laporan"
        title="Laporan & Ekspor"
        subtitle={`Unduh laporan ${periodLabel(period())} sebagai CSV (pemisah titik koma, desimal titik) atau PDF siap cetak.`}
      />

      <Card
        title="Ekspor laporan"
        subtitle="Berkas tersimpan di folder ekspor aplikasi. Setiap berkas memuat periode dan cap waktu pembuatan."
      >
        <ExportRow
          title="Buku kas timbangan"
          desc="Kas harian satu unit: pembelian TBS, biaya per kategori, uang masuk, dan saldo berjalan."
          kind="timbangan"
          extra={{ unitId: chosenUnit() }}
          onCheck={() => {
            if (chosenUnit() <= 0) {
              notify("Belum ada unit untuk diekspor. Tambahkan unit di Master Data.", "err");
              return false;
            }
            return true;
          }}
        >
          <Picker
            value={chosenUnit() > 0 ? String(chosenUnit()) : null}
            options={unitOptions()}
            onChange={(v) => lapUnit.set(v)}
            placeholder="Pilih unit"
            title="Pilih unit timbangan"
            testID="lap-unit"
          />
        </ExportRow>
        <ExportRow
          title="Penjualan TBS"
          desc="Daftar penjualan per lingkup: supir, pembeli, berat, harga, jumlah, dan loding ram."
          kind="penjualan"
          extra={parseScope(lapScope())}
        >
          <Picker
            value={lapScope()}
            options={scopeOptions()}
            onChange={(v) => lapScope.set(v)}
            placeholder="Semua lingkup"
            title="Pilih lingkup penjualan"
            testID="lap-scope"
          />
        </ExportRow>
        <ExportRow title="Buku kas pusat" desc="Transaksi kas pusat dengan pos, sumber dana, ringkasan per pos, dan saldo berjalan." kind="kas" />
        <ExportRow title="Rekap gaji & panjar" desc="Gaji per karyawan dan rekap per kategori: bruto, panjar, dan terima bersih." kind="gaji" />
        <ExportRow title="Laba per unit dan grup" desc="Penjualan, pembelian TBS, buah kebun neto, biaya harian dan bulanan, laba, margin, serta rincian biaya." kind="laba" />
        <ExportRow title="Jurnal umum otomatis" desc="Seluruh baris jurnal akuntansi yang terbentuk otomatis dari transaksi periode ini." kind="jurnal" />

        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 5, marginTop: 4 }}>
          <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>Ekspor terakhir</Text>
          <If when={exports().length > 0} else={<Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Belum ada ekspor pada sesi ini. Tombol CSV atau PDF di atas akan menyimpan berkas dan menampilkan lokasinya di sini.</Text>}>
            <View style={{ gap: 4 }}>
              <Each of={exports()} key={(e) => e.id}>
                {(e) => (
                  <View style={{ flexDirection: "row", gap: 8, alignItems: "baseline", flexWrap: "wrap" }}>
                    <Text style={{ fontFamily: SANS, fontSize: 11.5, fontWeight: "600", color: C.ink() }}>{e().label}</Text>
                    <Text style={{ fontFamily: MONO, fontSize: 11, color: C.mutedInk(), userSelect: "text" }}>{e().path}</Text>
                  </View>
                )}
              </Each>
            </View>
          </If>
        </View>
      </Card>

      <Card
        title="Buku besar & neraca saldo"
        subtitle={`Ringkasan jurnal otomatis periode ${periodLabel(period())}: total debit harus sama dengan total kredit.`}
        actions={
          <If when={ledgerQ.data()}>
            <Pill tone={ledgerQ.data()!.balanced ? "ok" : "warn"} label={ledgerQ.data()!.balanced ? "Seimbang" : "Tidak seimbang"} testID="ledger-balance-pill" />
          </If>
        }
      >
        <If when={ledgerQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat buku besar: {ledgerQ.error()}</Text>
        </If>
        <If when={ledgerQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat buku besar..."}</Text>}>
          {(l) => (
            <View style={{ gap: 10 }}>
              <StatRow>
                <Stat label="Entri jurnal" value={String(l().entries)} hint="Satu entri otomatis per transaksi" />
                <Stat label="Total Debit" value={fmtRp(l().totalDebit)} hint="Termasuk saldo awal" testID="ledger-debit" />
                <Stat label="Total Kredit" value={fmtRp(l().totalCredit)} hint="Harus sama dengan total debit" testID="ledger-credit" />
                <Stat label="Selisih" value={fmtRp(l().totalDebit - l().totalCredit)} hint={l().balanced ? "Jurnal seimbang" : "Periksa jurnal"} tone={l().balanced ? "primary" : "accent"} />
              </StatRow>
              <DataTable columns={ledgerCols} rows={l().rows} rowKey={(r) => r.code} empty="Belum ada jurnal pada periode ini. Jurnal terbentuk otomatis setelah transaksi disimpan." testID="ledger-table" />
              <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>
                Akun 11xx kas, 12xx piutang, 21xx utang, 31xx saldo awal, 32xx dana masuk pusat, 41xx penjualan, 51xx pembelian, 61xx kategori biaya, 69xx biaya operasional pusat.
              </Text>
            </View>
          )}
        </If>
      </Card>

      <Card
        title="Saldo awal tersimpan"
        subtitle="Titik awal perhitungan saldo berjalan untuk tiap unit timbangan dan kas pusat. Ubah lewat tombol Saldo awal di halaman Timbangan atau Kas Pusat."
      >
        <If when={openingQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat saldo awal: {openingQ.error()}</Text>
        </If>
        <If when={openingQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat saldo awal..."}</Text>}>
          <DataTable columns={openingCols} rows={openingQ.data()!.rows} rowKey={(r) => r.id} empty="Belum ada saldo awal tersimpan. Saldo berjalan dihitung dari nol sampai saldo awal diisi." testID="opening-table" />
        </If>
      </Card>

      <If when={ledgerQ.data() && ledgerQ.data()!.entries === 0}>
        <Empty title="Jurnal otomatis belum terbentuk" hint="Simpan transaksi timbangan, buah kebun, penjualan, biaya bulanan, kas pusat, atau saldo awal. Jurnal berpasangan debit-kredit akan muncul di sini dan siap diekspor." />
      </If>
    </View>
  );
}
