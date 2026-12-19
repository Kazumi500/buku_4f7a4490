// Ringkasan: kas, penjualan, laba per lingkup, tren 12 bulan dan aktivitas terbaru.
import { Text, View, type JSX } from "nsh";
import { call, type Activity, type Dashboard as Dash, type ScopeRow, type SeriesPoint } from "../api";
import { fmtKg, fmtRp, fmtRpShort, fmtDate, pct, periodLabel, periodShort } from "../fmt";
import { page, period, query } from "../state";
import { MONO, SANS } from "../fonts";
import { Btn, C, Card, DataTable, Empty, PageTitle, Pill, Stat, StatRow, type Column } from "../ui";

function maxAbsProfit(series: SeriesPoint[]): number {
  let m = 0;
  for (const s of series) {
    const a = Math.abs(s.profit);
    if (a > m) m = a;
  }
  return m;
}

function barPct(v: number, max: number): number {
  if (max <= 0 || v === 0) return 0;
  return Math.max(4, Math.round((Math.abs(v) / max) * 100));
}

function profitText(v: number): JSX.Element {
  return (
    <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "600", textAlign: "right", color: v < 0 ? C.accent() : C.ink() }}>
      {fmtRp(v)}
    </Text>
  );
}

const scopeCols: Column<ScopeRow>[] = [
  { key: "name", label: "Lingkup", width: 170, render: (r) => r.name },
  { key: "kgKeluar", label: "Kg Keluar", width: 84, align: "right", mono: true, render: (r) => fmtKg(r.kgKeluar) },
  { key: "revenue", label: "Penjualan", width: 122, align: "right", mono: true, render: (r) => fmtRp(r.revenue) },
  { key: "cost", label: "Total Biaya", width: 118, align: "right", mono: true, render: (r) => fmtRp(r.totalCost) },
  { key: "profit", label: "Laba", width: 122, align: "right", render: (r) => profitText(r.profit) },
  { key: "margin", label: "Margin", width: 70, align: "right", mono: true, tone: "muted", render: (r) => pct(r.margin) },
];

const activityCols: Column<Activity>[] = [
  { key: "date", label: "Tanggal", width: 86, mono: true, render: (r) => fmtDate(r.date) },
  { key: "title", label: "Kegiatan", width: 190, render: (r) => r.title },
  { key: "detail", label: "Rincian", width: 250, tone: "muted", wrap: true, render: (r) => r.detail },
  {
    key: "amount",
    label: "Nilai",
    width: 124,
    align: "right",
    render: (r) => (
      <Text style={{ fontFamily: MONO, fontSize: 12, lineHeight: 17, fontWeight: "500", textAlign: "right", color: r.amount < 0 ? C.accent() : C.ink() }}>{fmtRp(r.amount)}</Text>
    ),
  },
];

export default function Dashboard() {
  const q = query(
    () => period(),
    () => call<Dash>("/dashboard", { period: period() }),
  );
  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Ringkasan bulanan"
        title="Ringkasan"
        subtitle="Posisi kas, penjualan TBS, dan laba per lingkup pada periode terpilih."
        actions={
          <View style={{ flexDirection: "row", gap: 8, flexWrap: "wrap", justifyContent: "flex-end" }}>
            <Btn label="Buku timbangan" kind="primary" onPress={() => page.set("timbangan")} testID="go-timbangan" />
            <Btn label="Catat penjualan" kind="secondary" onPress={() => page.set("penjualan")} testID="go-penjualan" />
            <Btn label="Kas pusat" kind="secondary" onPress={() => page.set("kas")} testID="go-kas" />
          </View>
        }
      />
      <If when={q.error()}>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat ringkasan: {q.error()}</Text>
      </If>
      <If when={q.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat ringkasan..."}</Text>}>
        {(d) => (
          <View style={{ gap: 14 }}>
            <StatRow>
              <Stat label="Kas Timbangan" value={fmtRp(d().kasUnit)} hint="Total saldo semua unit" testID="dash-kas-unit" />
              <Stat label="Kas Pusat" value={fmtRp(d().kasPusat)} hint="Saldo akhir kas pusat" testID="dash-kas-pusat" />
              <Stat label="Penjualan TBS" value={fmtRp(d().revenue)} hint={`${fmtKg(d().kgKeluar)} terjual`} tone="primary" testID="dash-revenue" />
              <Stat label="Laba Bersih" value={fmtRp(d().profit)} hint={`Margin ${pct(d().margin)}`} tone={d().profit < 0 ? "accent" : "primary"} testID="dash-profit" />
              <Stat label="Selisih Kg" value={fmtKg(d().selisihKg)} hint={`Buah masuk ${fmtKg(d().kgMasuk)}`} tone={Math.abs(d().selisihKg) > 0.0001 ? "accent" : "default"} testID="dash-selisih" />
            </StatRow>
            <View style={{ flexDirection: "row", gap: 14, alignItems: "flex-start", flexWrap: "wrap" }}>
              <View style={{ flex: 2, minWidth: 600, gap: 14 }}>
                <Card
                  title="Laba per lingkup"
                  subtitle="Pendapatan dikurangi pembelian TBS, buah kebun neto, biaya harian, dan biaya bulanan."
                  actions={<Pill tone={d().closed ? "warn" : "ok"} label={d().closed ? `${periodLabel(d().period)} ditutup` : `${periodLabel(d().period)} terbuka`} />}
                >
                  <DataTable columns={scopeCols} rows={d().scopes} rowKey={(r) => `${r.scopeType}:${r.scopeId}`} empty="Belum ada lingkup penjualan." testID="dash-scopes" />
                </Card>
                <Card title="Aktivitas terbaru" subtitle="Transaksi timbangan, penjualan, dan kas pusat pada periode ini.">
                  <DataTable columns={activityCols} rows={d().activity} rowKey={(r, i) => `${r.kind}:${r.date}:${r.title}:${r.detail}:${r.amount}:${i}`} empty="Belum ada aktivitas pada periode ini." testID="dash-activity" />
                </Card>
              </View>
              <View style={{ flex: 1, minWidth: 300, gap: 14 }}>
                <Card title="Saldo kas unit" subtitle="Saldo akhir per unit setelah semua transaksi bulan ini.">
                  <If when={d().unitSaldos.length > 0} else={<Empty title="Belum ada unit." hint="Tambahkan unit di Master Data." />}>
                    <View>
                      <Each of={d().unitSaldos} key={(u) => u.name}>
                        {(u) => (
                          <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", paddingVertical: 6, borderBottomWidth: 1, borderBottomColor: C.border() }}>
                            <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.ink() }}>{u().name}</Text>
                            <Text style={{ fontFamily: MONO, fontSize: 12.5, fontWeight: "500", color: u().amount < 0 ? C.accent() : C.ink() }}>{fmtRp(u().amount)}</Text>
                          </View>
                        )}
                      </Each>
                      <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", paddingTop: 8 }}>
                        <Text style={{ fontFamily: SANS, fontSize: 12, fontWeight: "600", color: C.mutedInk() }}>Total kas unit</Text>
                        <Text style={{ fontFamily: MONO, fontSize: 13, fontWeight: "600", color: C.ink() }}>{fmtRp(d().kasUnit)}</Text>
                      </View>
                    </View>
                  </If>
                </Card>
                <Card title="Laba 12 bulan" subtitle="Laba bersih per bulan hingga periode terpilih.">
                  <If when={maxAbsProfit(d().series) > 0} else={<Empty title="Belum ada laba tercatat" hint="Grafik terisi setelah transaksi beberapa bulan tercatat." />}>
                    <View style={{ gap: 7 }}>
                      <Each of={d().series} key={(s) => s.period}>
                        {(s) => (
                          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
                            <Text style={{ width: 56, fontFamily: MONO, fontSize: 10.5, color: C.mutedInk() }}>{periodShort(s().period)}</Text>
                            <View style={{ flex: 1, height: 8, backgroundColor: C.muted(), borderRadius: 2, flexDirection: "row", overflow: "hidden" }}>
                              <View style={{ width: `${barPct(s().profit, maxAbsProfit(d().series))}%`, height: 8, borderRadius: 2, backgroundColor: s().profit < 0 ? C.accent() : C.primary() }} />
                            </View>
                            <Text style={{ width: 86, textAlign: "right", fontFamily: MONO, fontSize: 10.5, color: s().profit < 0 ? C.accent() : C.ink() }}>
                              {s().profit === 0 ? "-" : fmtRpShort(s().profit)}
                            </Text>
                          </View>
                        )}
                      </Each>
                    </View>
                  </If>
                </Card>
              </View>
            </View>
          </View>
        )}
      </If>
    </View>
  );
}
