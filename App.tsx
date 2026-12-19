// Buku: shell with sidebar navigation, period bar and the active page.
import { mount, Scroll, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "nsh/base";
import { call, type Bootstrap, type PeriodsList } from "./src/api";
import { ALL_FONTS, SANS } from "./src/fonts";
import {
  applyScheme,
  boot,
  initScheme,
  page,
  period,
  query,
  scheme,
  toast,
  type PageId,
} from "./src/state";
import { addMonths, fmtDate, periodLabel } from "./src/fmt";
import { Btn, C, ConfirmHost, Pill, R } from "./src/ui";
import Dashboard from "./src/pages/Dashboard";
import Timbangan from "./src/pages/Timbangan";
import Penjualan from "./src/pages/Penjualan";
import Kas from "./src/pages/Kas";
import Gaji from "./src/pages/Gaji";
import Laporan from "./src/pages/Laporan";
import TutupBuku from "./src/pages/TutupBuku";
import Master from "./src/pages/Master";

void ALL_FONTS;

const bootError = signal("");
const loading = signal(true);

async function loadBoot() {
  loading.set(true);
  bootError.set("");
  try {
    const b = await call<Bootstrap>("/bootstrap");
    initScheme(b.theme);
    period.set(b.defaultPeriod);
    boot.set(b);
  } catch (e: any) {
    bootError.set(e && e.message ? e.message : String(e));
  } finally {
    loading.set(false);
  }
}

interface NavItem {
  id: PageId;
  label: string;
}
interface NavSection {
  title: string;
  items: NavItem[];
}

const NAV: NavSection[] = [
  {
    title: "Buku harian",
    items: [
      { id: "ringkasan", label: "Ringkasan" },
      { id: "timbangan", label: "Timbangan" },
      { id: "penjualan", label: "Penjualan TBS" },
      { id: "kas", label: "Kas Pusat" },
      { id: "gaji", label: "Gaji & Panjar" },
    ],
  },
  {
    title: "Laporan",
    items: [
      { id: "laporan", label: "Laporan & Ekspor" },
      { id: "tutup", label: "Tutup Buku" },
    ],
  },
  {
    title: "Data",
    items: [{ id: "master", label: "Master Data" }],
  },
];

function navItemStyle(active: boolean): any {
  return {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    flex: 1,
    paddingVertical: 7,
    paddingLeft: 4,
    paddingRight: 8,
    borderRadius: R(),
    backgroundColor: active ? C.sidebarAccent() : "transparent",
  };
}

function Sidebar() {
  return (
    <View
      style={{
        width: 222,
        backgroundColor: C.sidebar(),
        borderRightWidth: 1,
        borderRightColor: C.sidebarBorder(),
        paddingVertical: 16,
        paddingHorizontal: 12,
        gap: 12,
      }}
    >
      <View style={{ paddingHorizontal: 8, gap: 1 }}>
        <Text style={{ fontFamily: SANS, fontSize: 23, fontWeight: "700", letterSpacing: 2, color: C.ink() }}>BUKU</Text>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, fontWeight: "600", color: C.ink() }}>{boot()?.companyName || "GAS JAYA"}</Text>
        <Text style={{ fontFamily: SANS, fontSize: 11, color: C.mutedInk() }}>Kas dan laporan bulanan</Text>
      </View>
      <View style={{ height: 1, backgroundColor: C.sidebarBorder() }} />
      <Scroll style={{ flex: 1 }} contentStyle={{ gap: 12 }}>
        <Each of={NAV} key={(sec) => sec.title}>
          {(sec) => (
            <View style={{ gap: 2 }}>
              <Text style={{ fontFamily: SANS, fontSize: 10, fontWeight: "600", letterSpacing: 0.9, textTransform: "uppercase", color: C.mutedInk(), paddingHorizontal: 8, paddingBottom: 3 }}>
                {sec().title}
              </Text>
              <Each of={sec().items} key={(it) => it.id}>
                {(it) => (
                  <Button
                    onPress={() => page.set(it().id)}
                    testID={`nav-${it().id}`}
                    selected={page() === it().id}
                    accessibilityLabel={it().label}
                    style={navItemStyle(page() === it().id)}
                    hoverStyle={{ opacity: 0.82 }}
                    activeStyle={{ opacity: 0.68 }}
                    focusVisibleStyle={{ outlineWidth: 2, outlineColor: C.accent(), outlineOffset: 1 }}
                  >
                    <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flex: 1 }}>
                      <View style={{ width: 3, height: 15, borderRadius: 2, backgroundColor: page() === it().id ? C.accent() : "transparent" }} />
                      <Text style={{ fontFamily: SANS, fontSize: 13, fontWeight: page() === it().id ? "600" : "normal", color: page() === it().id ? C.ink() : C.mutedInk() }}>
                        {it().label}
                      </Text>
                    </View>
                  </Button>
                )}
              </Each>
            </View>
          )}
        </Each>
      </Scroll>
      <View style={{ height: 1, backgroundColor: C.sidebarBorder() }} />
      <View style={{ gap: 6, paddingHorizontal: 4 }}>
        <Btn
          label={scheme() === "dark" ? "Mode terang" : "Mode gelap"}
          small
          kind="secondary"
          testID="theme-toggle"
          onPress={() => applyScheme(scheme() === "dark" ? "light" : "dark")}
        />
        <Text style={{ fontFamily: SANS, fontSize: 10.5, lineHeight: 14, color: C.mutedInk() }}>Data tersimpan lokal di komputer ini. Cadangan otomatis harian aktif.</Text>
      </View>
    </View>
  );
}

function TopBar() {
  const closedRows = query(
    () => null,
    () => call<PeriodsList>("/periods/list"),
  );
  return (
    <View
      style={{
        height: 54,
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "space-between",
        paddingHorizontal: 20,
        borderBottomWidth: 1,
        borderBottomColor: C.border(),
        backgroundColor: C.bg(),
        gap: 12,
      }}
    >
      <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
        <Btn label={"\u2039"} small kind="secondary" onPress={() => period.set(addMonths(period(), -1))} testID="period-prev" accessibilityLabel="Bulan sebelumnya" />
        <Text testID="period-label" style={{ fontFamily: SANS, fontSize: 15.5, fontWeight: "600", color: C.ink(), letterSpacing: -0.1, minWidth: 128, textAlign: "center" }}>
          {periodLabel(period())}
        </Text>
        <Btn label={"\u203A"} small kind="secondary" onPress={() => period.set(addMonths(period(), 1))} testID="period-next" accessibilityLabel="Bulan berikutnya" />
        <If when={boot() && period() !== boot()!.defaultPeriod}>
          <Btn label={`Ke ${periodLabel(boot()!.defaultPeriod)}`} small kind="ghost" onPress={() => period.set(boot()!.defaultPeriod)} testID="period-default" />
        </If>
      </View>
      <View style={{ flexDirection: "row", alignItems: "center", gap: 10 }}>
        <If when={(() => {
          const rows = closedRows.data()?.rows || [];
          const hit = rows.find((r) => r.period === period());
          return hit ? (hit.closed ? "Ditutup" : "Terbuka") : "Terbuka";
        })() === "Ditutup"}>
          <Pill tone="warn" label="Ditutup" testID="period-closed-badge" />
        </If>
        <Text style={{ fontFamily: SANS, fontSize: 11.5, color: C.mutedInk() }}>Hari ini {fmtDate(boot()?.today || "")}</Text>
      </View>
    </View>
  );
}

function ActivePage() {
  return (
    <View style={{ flex: 1, overflow: "hidden" }}>
      <Scroll style={{ flex: 1 }} contentStyle={{ paddingHorizontal: 20, paddingTop: 18, paddingBottom: 44, gap: 16 }}>
        <If when={page() === "ringkasan"}>
          <Dashboard />
        </If>
        <If when={page() === "timbangan"}>
          <Timbangan />
        </If>
        <If when={page() === "penjualan"}>
          <Penjualan />
        </If>
        <If when={page() === "kas"}>
          <Kas />
        </If>
        <If when={page() === "gaji"}>
          <Gaji />
        </If>
        <If when={page() === "laporan"}>
          <Laporan />
        </If>
        <If when={page() === "tutup"}>
          <TutupBuku />
        </If>
        <If when={page() === "master"}>
          <Master />
        </If>
      </Scroll>
    </View>
  );
}

function Shell() {
  return (
    <View style={{ flex: 1, flexDirection: "row" }}>
      <Sidebar />
      <View style={{ flex: 1 }}>
        <TopBar />
        <ActivePage />
      </View>
    </View>
  );
}

function App() {
  return (
    <View style={{ flex: 1, backgroundColor: C.bg() }}>
      <If
        when={boot()}
        else={
          <View style={{ flex: 1, alignItems: "center", justifyContent: "center", gap: 10, padding: 24 }}>
            <Text style={{ fontFamily: SANS, fontSize: 18, fontWeight: "700", letterSpacing: 2, color: C.ink() }}>BUKU</Text>
            <Text style={{ fontFamily: SANS, fontSize: 13, color: C.ink() }}>{loading() ? "Menyiapkan buku..." : "Buku gagal dimuat."}</Text>
            <If when={bootError()}>
              <Text style={{ fontFamily: SANS, fontSize: 12, color: C.accent(), textAlign: "center", maxWidth: 520 }}>{bootError()}</Text>
            </If>
            <If when={!loading()}>
              <Btn label="Coba lagi" kind="primary" onPress={() => loadBoot()} testID="boot-retry" />
            </If>
          </View>
        }
      >
        <Shell />
      </If>
      <ToastView />
      <ConfirmHost />
    </View>
  );
}

function ToastView() {
  return (
    <If when={toast()}>
      {(t) => (
        <View style={{ left: 0, right: 0, bottom: 20, alignItems: "center", paddingHorizontal: 22 }}>
          <View
            testID="toast"
            accessibilityLiveRegion="polite"
            style={{
              maxWidth: 820,
              backgroundColor: t().kind === "err" ? C.destructive() : C.primary(),
              borderRadius: R() + 2,
              paddingHorizontal: 14,
              paddingVertical: 9,
            }}
          >
            <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, fontWeight: "500", color: t().kind === "err" ? C.destructiveInk() : C.primaryInk() }}>{t().text}</Text>
          </View>
        </View>
      )}
    </If>
  );
}

loadBoot();

mount(() => (
  <Window id="main">
    <App />
  </Window>
));
