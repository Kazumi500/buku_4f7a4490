// Tutup Buku: close or reopen a month, list every period with data, and manage backups.
import { signal, Text, View } from "nsh";
import { call, type AppInfo, type PeriodRow, type PeriodsList } from "../api";
import { periodLabel } from "../fmt";
import { notify, page, period, query, refresh, run } from "../state";
import { MONO, SANS } from "../fonts";
import {
  askConfirm,
  Btn,
  C,
  Card,
  DataTable,
  Field,
  PageTitle,
  Pill,
  R,
  Stat,
  StatRow,
  type Column,
} from "../ui";

const backupPath = signal("");

function closePeriod(p: string) {
  askConfirm({
    title: `Tutup buku ${periodLabel(p)}?`,
    message: `Setelah ditutup, seluruh transaksi, biaya, gaji, penjualan, dan saldo awal pada ${periodLabel(p)} dikunci dan tidak bisa diubah atau dihapus. Laporan dan ekspor tetap bisa dibuka. Periode bisa dibuka kembali bila perlu.`,
    okLabel: "Tutup buku",
    run: () => {
      run(() => call("/period/close", { period: p }), `Buku ${periodLabel(p)} ditutup.`);
    },
  });
}

function reopenPeriod(p: string) {
  askConfirm({
    title: `Buka kembali ${periodLabel(p)}?`,
    message: `Membuka kembali ${periodLabel(p)} membuat transaksi bulan tersebut bisa diubah lagi. Jurnal otomatis akan dihitung ulang saat ada perubahan.`,
    okLabel: "Buka kembali",
    run: () => {
      run(() => call("/period/reopen", { period: p }), `Buku ${periodLabel(p)} dibuka kembali.`);
    },
  });
}

function makePeriodCols(): Column<PeriodRow>[] {
  return [
    { key: "period", label: "Periode", width: 100, mono: true, strong: true, render: (r) => r.period },
    {
      key: "label",
      label: "Nama Bulan",
      width: 150,
      render: (r) => (
        <View style={{ flexDirection: "row", alignItems: "center", gap: 6 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, lineHeight: 17, color: C.ink() }}>{r.label}</Text>
          <If when={r.current}>
            <Pill tone="muted" label="Bulan berjalan" />
          </If>
        </View>
      ),
    },
    {
      key: "status",
      label: "Status",
      width: 110,
      render: (r) => <Pill tone={r.closed ? "warn" : "ok"} label={r.closed ? "Ditutup" : "Terbuka"} testID={`period-status-${r.period}`} />,
    },
    {
      key: "aksi",
      label: "Aksi",
      width: 250,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4, flexWrap: "wrap" }}>
          <Btn
            label="Lihat"
            small
            kind="secondary"
            testID={`period-view-${r.period}`}
            onPress={() => {
              period.set(r.period);
              page.set("ringkasan");
            }}
          />
          <If when={r.closed} else={<Btn label="Tutup buku" small kind="primary" testID={`period-close-${r.period}`} onPress={() => closePeriod(r.period)} />}>
            <Btn label="Buka kembali" small kind="secondary" testID={`period-reopen-${r.period}`} onPress={() => reopenPeriod(r.period)} />
          </If>
        </View>
      ),
    },
  ];
}

export default function TutupBuku() {
  const periodsQ = query(
    () => 0,
    () => call<PeriodsList>("/periods/list", {}),
  );
  const infoQ = query(
    () => 0,
    () => call<AppInfo>("/app/info", {}),
  );

  const currentRow = () => {
    const rows = periodsQ.data()?.rows || [];
    return rows.find((r) => r.period === period()) || null;
  };
  const closedCount = () => (periodsQ.data()?.rows || []).filter((r) => r.closed).length;

  const backupNow = async () => {
    try {
      const res = await call<{ path: string }>("/backup/now", {});
      backupPath.set(res.path);
      notify(`Cadangan tersimpan: ${res.path}`, "ok");
      refresh.update((n) => n + 1);
    } catch (e: any) {
      notify(e && e.message ? e.message : String(e), "err");
    }
  };

  return (
    <View style={{ gap: 16 }}>
      <PageTitle
        kicker="Laporan"
        title="Tutup Buku"
        subtitle="Kunci buku per bulan setelah pemeriksaan, buka kembali bila ada koreksi, dan kelola cadangan basis data lokal."
      />

      <If when={periodsQ.data()}>
        {(pl) => (
          <StatRow>
            <Stat label="Periode terpilih" value={periodLabel(period())} hint={currentRow() ? (currentRow()!.closed ? "Status: ditutup" : "Status: terbuka") : "Belum ada data pada periode ini"} tone={currentRow()?.closed ? "accent" : "default"} testID="tutup-selected" />
            <Stat label="Periode ada data" value={String(pl().rows.length)} hint="Berdasarkan transaksi, biaya, gaji, saldo awal, dan penutupan" />
            <Stat label="Periode ditutup" value={String(closedCount())} hint="Terkunci dari perubahan" />
            <Stat label="Cadangan tersimpan" value={String(infoQ.data()?.backupCount ?? 0)} hint="Otomatis harian (7 terakhir) dan manual" testID="tutup-backup-count" />
          </StatRow>
        )}
      </If>

      <Card
        title={`Periode terpilih: ${periodLabel(period())}`}
        subtitle={
          currentRow()
            ? currentRow()!.closed
              ? "Buku bulan ini sudah ditutup. Semua pencatatan terkunci; buka kembali bila ada koreksi."
              : "Buku bulan ini masih terbuka. Tutup setelah seluruh transaksi bulan ini selesai diperiksa."
            : "Belum ada transaksi pada bulan ini. Menutupnya akan mengunci periode ini dari pencatatan."
        }
        actions={
          <If when={periodsQ.data()}>
            <If when={currentRow() && currentRow()!.closed} else={<Btn label={`Tutup buku ${periodLabel(period())}`} kind="primary" testID="tutup-close-btn" onPress={() => closePeriod(period())} />}>
              <Btn label={`Buka kembali ${periodLabel(period())}`} kind="secondary" testID="tutup-reopen-btn" onPress={() => reopenPeriod(period())} />
            </If>
          </If>
        }
      >
        <View style={{ gap: 6 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>
            Menutup buku membekukan transaksi harian timbangan, buah kebun, penjualan TBS, biaya bulanan, kas pusat, rekap gaji, dan saldo awal pada bulan tersebut. Laporan, buku besar, dan ekspor tetap dapat dibuka kapan saja.
          </Text>
          <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>
            Jurnal otomatis tidak dihapus saat penutupan. Bila bulan dibuka kembali dan transaksi diubah, jurnal yang terkait ikut diperbarui.
          </Text>
        </View>
      </Card>

      <Card title="Daftar periode" subtitle="Semua bulan yang memiliki data atau pernah ditutup, termasuk bulan berjalan.">
        <If when={periodsQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat daftar periode: {periodsQ.error()}</Text>
        </If>
        <If when={periodsQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat daftar periode..."}</Text>}>
          <DataTable
            columns={makePeriodCols()}
            rows={periodsQ.data()!.rows.slice().reverse()}
            rowKey={(r) => r.period}
            empty="Belum ada periode."
            testID="periods-table"
            rowTestID={(r) => `period-row-${r.period}`}
          />
        </If>
      </Card>

      <Card
        title="Cadangan & lokasi data"
        subtitle="Data tersimpan di komputer ini sebagai basis data SQLite. Cadangan otomatis dibuat sekali sehari saat aplikasi dibuka dan menyimpan tujuh berkas harian terakhir."
        actions={<Btn label="Cadangkan sekarang" kind="primary" testID="backup-now" onPress={() => backupNow()} />}
      >
        <If when={infoQ.error()}>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.accent() }}>Gagal memuat informasi aplikasi: {infoQ.error()}</Text>
        </If>
        <If when={infoQ.data()} else={<Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.mutedInk() }}>{"Memuat informasi aplikasi..."}</Text>}>
          {(info) => (
            <View style={{ gap: 10 }}>
              <View style={{ flexDirection: "row", gap: 14, flexWrap: "wrap" }}>
                <View style={{ flex: 1, minWidth: 280 }}>
                  <Field label="Basis data" hint="Berkas utama SQLite">
                    <View style={{ backgroundColor: C.secondary(), borderRadius: R(), paddingHorizontal: 8, paddingVertical: 7 }}>
                      <Text style={{ fontFamily: MONO, fontSize: 11.5, color: C.ink(), userSelect: "text" }} testID="info-db-path">{info().dbPath}</Text>
                    </View>
                  </Field>
                </View>
                <View style={{ flex: 1, minWidth: 280 }}>
                  <Field label="Folder cadangan" hint={`${info().backupCount} berkas cadangan tersimpan`}>
                    <View style={{ backgroundColor: C.secondary(), borderRadius: R(), paddingHorizontal: 8, paddingVertical: 7 }}>
                      <Text style={{ fontFamily: MONO, fontSize: 11.5, color: C.ink(), userSelect: "text" }} testID="info-backup-dir">{info().backupDir}</Text>
                    </View>
                  </Field>
                </View>
                <View style={{ flex: 1, minWidth: 280 }}>
                  <Field label="Folder ekspor" hint="Tujuan berkas CSV dan PDF">
                    <View style={{ backgroundColor: C.secondary(), borderRadius: R(), paddingHorizontal: 8, paddingVertical: 7 }}>
                      <Text style={{ fontFamily: MONO, fontSize: 11.5, color: C.ink(), userSelect: "text" }} testID="info-export-dir">{info().exportDir}</Text>
                    </View>
                  </Field>
                </View>
              </View>
              <If when={backupPath()}>
                <View style={{ backgroundColor: C.secondary(), borderLeftWidth: 3, borderLeftColor: C.primary(), borderRadius: R() + 1, paddingHorizontal: 10, paddingVertical: 8 }}>
                  <Text style={{ fontFamily: SANS, fontSize: 11, fontWeight: "600", color: C.mutedInk() }}>Cadangan manual terakhir</Text>
                  <Text style={{ fontFamily: MONO, fontSize: 11.5, color: C.ink(), userSelect: "text" }} testID="backup-last-path">{backupPath()}</Text>
                </View>
              </If>
              <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>
                Versi aplikasi {info().version} · perusahaan {info().companyName}. Salin berkas cadangan ke luar komputer secara berkala untuk pengaman tambahan.
              </Text>
            </View>
          )}
        </If>
      </Card>
    </View>
  );
}
