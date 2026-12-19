// Typed access to the Rust engine through `buku-native`.
import { Api } from "buku-native";

export async function call<T = any>(route: string, body: any = {}): Promise<T> {
  let raw: string;
  try {
    raw = await Api.request(route, JSON.stringify(body));
  } catch (e: any) {
    throw new Error(typeof e === "string" ? e : e && e.message ? e.message : String(e));
  }
  return JSON.parse(raw) as T;
}

export interface Unit {
  id: number;
  code: string;
  name: string;
  location: string;
  sort: number;
  active: boolean;
}
export interface GroupInfo {
  id: number;
  name: string;
  unitIds: number[];
}
export interface CashPos {
  id: number;
  name: string;
  sort: number;
  active: boolean;
}
export interface Category {
  id: number;
  name: string;
  sort: number;
  active: boolean;
  unitIds: number[];
}
export interface Partner {
  id: number;
  name: string;
  isSupplier: boolean;
  isPembeli: boolean;
  isKebun: boolean;
  note: string;
  active: boolean;
}
export interface Driver {
  id: number;
  name: string;
  note: string;
  active: boolean;
}
export interface Employee {
  id: number;
  name: string;
  position: string;
  category: string;
  base: number;
  allowance: number;
  rate: number;
  sort: number;
  active: boolean;
}
export interface Bootstrap {
  companyName: string;
  theme: string;
  today: string;
  currentPeriod: string;
  defaultPeriod: string;
  units: Unit[];
  groups: GroupInfo[];
  cashPos: CashPos[];
  categories: Category[];
  partners: Partner[];
  drivers: Driver[];
  employees: Employee[];
  payrollCategories: string[];
  kasSources: string[];
}
export interface AppInfo {
  version: string;
  dataDir: string;
  dbPath: string;
  backupDir: string;
  backupCount: number;
  exportDir: string;
  theme: string;
  companyName: string;
}

export interface Col {
  id: number;
  name: string;
}
export interface DayRow {
  entryId: number | null;
  date: string;
  day: number;
  kg: number;
  price: number;
  purchase: number;
  amounts: number[];
  expenseTotal: number;
  uangMasuk: number;
  harian: number;
  saldo: number;
  hasEntry: boolean;
  note: string;
}
export interface Sheet {
  period: string;
  unit: { id: number; code: string; name: string; location: string };
  columns: Col[];
  rows: DayRow[];
  opening: number;
  openingPeriod: string | null;
  openingExplicit: boolean;
  totalKg: number;
  totalPurchase: number;
  totalExpenses: number;
  totalUangMasuk: number;
  totalHarian: number;
  closing: number;
  closed: boolean;
}

export interface GardenRow {
  id: number;
  unitId: number;
  unitName: string;
  date: string;
  partnerId: number;
  partnerName: string;
  collector: string;
  tonnage: number;
  price: number;
  gross: number;
  lansirRate: number;
  lansir: number;
  net: number;
  note: string;
}
export interface GardenList {
  period: string;
  rows: GardenRow[];
  totalTonnage: number;
  totalGross: number;
  totalLansir: number;
  totalNet: number;
  closed: boolean;
}

export interface SaleRow {
  id: number;
  date: string;
  scopeType: "unit" | "group";
  scopeId: number;
  scopeName: string;
  kg: number;
  price: number;
  amount: number;
  driverName: string;
  partnerName: string;
  lodingRam: string;
  note: string;
}
export interface SalesList {
  period: string;
  rows: SaleRow[];
  totalKg: number;
  totalAmount: number;
  closed: boolean;
}

export interface MonthlyRow {
  id: number;
  period: string;
  unitId: number;
  unitName: string;
  categoryId: number;
  categoryName: string;
  name: string;
  amount: number;
  note: string;
}
export interface MonthlyList {
  period: string;
  rows: MonthlyRow[];
  total: number;
  closed: boolean;
}

export interface NameAmount {
  name: string;
  amount: number;
}
export interface MonthlyLine {
  name: string;
  category: string;
  unit: string;
  amount: number;
  note: string;
}
export interface ScopeRow {
  scopeType: "unit" | "group";
  scopeId: number;
  name: string;
  memberIds: number[];
  members: string[];
  hasSales: boolean;
  salesCount: number;
  kgKeluar: number;
  revenue: number;
  kgMasuk: number;
  dailyKg: number;
  gardenKg: number;
  selisihKg: number;
  purchaseTbs: number;
  gardenGross: number;
  gardenLansir: number;
  gardenNet: number;
  dailyExpenseLines: NameAmount[];
  dailyExpenses: number;
  monthlyLines: MonthlyLine[];
  monthlyTotal: number;
  totalCost: number;
  profit: number;
  margin: number | null;
  uangMasuk: number;
}
export interface ScopesResponse {
  rows: ScopeRow[];
  closed: boolean;
}

export interface KasRow {
  id: number;
  date: string;
  person: string;
  description: string;
  kind: "masuk" | "keluar";
  amount: number;
  posId: number;
  posName: string;
  source: string;
  unitId: number | null;
  unitName: string;
  saldo: number;
}
export interface PosSummary {
  posId: number;
  name: string;
  masuk: number;
  keluar: number;
}
export interface KasSheet {
  period: string;
  opening: number;
  openingPeriod: string | null;
  openingExplicit: boolean;
  rows: KasRow[];
  pos: PosSummary[];
  totalMasuk: number;
  totalKeluar: number;
  closing: number;
  closed: boolean;
  sources: NameAmount[];
  byPersonOut: NameAmount[];
}

export interface PayrollRow {
  id: number;
  period: string;
  employeeId: number;
  name: string;
  position: string;
  category: string;
  base: number;
  allowance: number;
  hours: number;
  rate: number;
  gross: number;
  panjar: number;
  net: number;
  note: string;
}
export interface PayrollSummary {
  name: string;
  count: number;
  gross: number;
  panjar: number;
  net: number;
}
export interface PayrollSheet {
  period: string;
  rows: PayrollRow[];
  summary: PayrollSummary[];
  totalGross: number;
  totalPanjar: number;
  totalNet: number;
  closed: boolean;
}

export interface OpeningRow {
  id: number;
  kind: "unit" | "cash";
  refId: number;
  period: string;
  amount: number;
  name: string;
}

export interface PeriodRow {
  period: string;
  label: string;
  closed: boolean;
  current: boolean;
}
export interface PeriodsList {
  rows: PeriodRow[];
}

export interface SeriesPoint {
  period: string;
  label: string;
  revenue: number;
  profit: number;
}
export interface Activity {
  date: string;
  kind: string;
  title: string;
  detail: string;
  amount: number;
}
export interface Dashboard {
  period: string;
  periodLabel: string;
  kasUnit: number;
  kasPusat: number;
  revenue: number;
  profit: number;
  margin: number | null;
  kgMasuk: number;
  kgKeluar: number;
  selisihKg: number;
  purchaseTbs: number;
  totalCost: number;
  unitSaldos: NameAmount[];
  scopes: ScopeRow[];
  series: SeriesPoint[];
  activity: Activity[];
  closed: boolean;
}

export interface LedgerRow {
  code: string;
  name: string;
  type: string;
  debit: number;
  credit: number;
  balance: number;
}
export interface LedgerSummary {
  period: string;
  rows: LedgerRow[];
  totalDebit: number;
  totalCredit: number;
  entries: number;
  balanced: boolean;
}

export interface ExportResult {
  path: string;
  rows: number;
  format: string;
  kind: string;
  period: string;
}
