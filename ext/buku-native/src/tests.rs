use crate::api;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static SEQ: AtomicU32 = AtomicU32::new(0);

struct Env {
    data: PathBuf,
    export: PathBuf,
}

impl Env {
    fn new() -> Self {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!("buku-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let data = base.join("data");
        let export = base.join("export");
        std::fs::create_dir_all(&data).unwrap();
        Env { data, export }
    }
    fn call(&self, route: &str, body: Value) -> Result<Value, String> {
        let s = api::handle_in(route, &body.to_string(), &self.data, &self.export)?;
        serde_json::from_str(&s).map_err(|e| e.to_string())
    }
    fn ok(&self, route: &str, body: Value) -> Value {
        self.call(route, body).unwrap_or_else(|e| panic!("{route} gagal: {e}"))
    }
    fn id_of(&self, name: &str) -> i64 {
        let boot = self.ok("/bootstrap", json!({}));
        boot["units"].as_array().unwrap().iter().find(|u| u["code"] == name).map(|u| u["id"].as_i64().unwrap()).unwrap_or_else(|| panic!("unit {name} tidak ada"))
    }
    fn cat(&self, name: &str) -> i64 {
        let boot = self.ok("/bootstrap", json!({}));
        boot["categories"].as_array().unwrap().iter().find(|c| c["name"] == name).map(|c| c["id"].as_i64().unwrap()).unwrap_or_else(|| panic!("kategori {name} tidak ada"))
    }
    fn pos(&self, name: &str) -> i64 {
        let boot = self.ok("/bootstrap", json!({}));
        boot["cashPos"].as_array().unwrap().iter().find(|p| p["name"] == name).map(|p| p["id"].as_i64().unwrap()).unwrap_or_else(|| panic!("pos {name} tidak ada"))
    }
    fn group(&self, name: &str) -> i64 {
        let boot = self.ok("/bootstrap", json!({}));
        boot["groups"].as_array().unwrap().iter().find(|g| g["name"] == name).map(|g| g["id"].as_i64().unwrap()).unwrap_or_else(|| panic!("grup {name} tidak ada"))
    }
    fn ledger(&self, period: &str) -> Value {
        self.ok("/ledger/summary", json!({"period": period}))
    }
    fn balance(&self, period: &str, code: &str) -> i64 {
        let l = self.ledger(period);
        l["rows"].as_array().unwrap().iter().find(|r| r["code"] == code).and_then(|r| r["balance"].as_i64()).unwrap_or(0)
    }
}

#[test]
fn seeds_company_masters_and_template_accounts() {
    let e = Env::new();
    let boot = e.ok("/bootstrap", json!({}));
    assert_eq!(boot["companyName"], "GAS JAYA");
    assert_eq!(boot["units"].as_array().unwrap().len(), 4);
    let codes: Vec<&str> = boot["units"].as_array().unwrap().iter().map(|u| u["code"].as_str().unwrap()).collect();
    assert_eq!(codes, vec!["KM6", "KPB", "SBC", "DRD"]);
    assert_eq!(boot["groups"][0]["name"], "SBR C + KP. BONE");
    assert_eq!(boot["groups"][0]["unitIds"].as_array().unwrap().len(), 2);
    assert_eq!(boot["cashPos"].as_array().unwrap().len(), 5);
    // KM 6 follows the workbook columns; D. REDAN has its own set.
    let cats = boot["categories"].as_array().unwrap();
    let loding = cats.iter().find(|c| c["name"] == "LODING").unwrap();
    let km6 = e.id_of("KM6");
    assert!(loding["unitIds"].as_array().unwrap().contains(&json!(km6)));
    let sewa = cats.iter().find(|c| c["name"] == "SEWA MOBIL").unwrap();
    assert_eq!(sewa["unitIds"].as_array().unwrap(), &vec![json!(e.id_of("DRD"))]);
    // Starting from zero: no transaction rows before any input.
    let dash = e.ok("/dashboard", json!({"period": "2026-05"}));
    assert_eq!(dash["revenue"], 0);
    assert_eq!(dash["profit"], 0);
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["closing"], 0);
    assert_eq!(sheet["openingExplicit"], false);
    assert_eq!(sheet["rows"].as_array().unwrap().len(), 31);
}

#[test]
fn daily_cashbook_running_balance_and_journals() {
    let e = Env::new();
    let km6 = e.id_of("KM6");
    let loding = e.cat("LODING");
    let bongkar = e.cat("BONGKAR");

    e.ok("/opening/save", json!({"kind": "unit", "refId": km6, "period": "2026-05", "amount": -7_227_020}));
    e.ok("/daily/save", json!({
        "unitId": km6, "date": "2026-05-01", "kg": 1000, "price": 7000, "uangMasuk": 10_000_000,
        "expenses": [{"categoryId": loding, "amount": 200_000}, {"categoryId": bongkar, "amount": 50_000}]
    }));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["opening"], -7_227_020);
    assert_eq!(sheet["openingExplicit"], true);
    let r0 = &sheet["rows"][0];
    assert_eq!(r0["kg"], 1000.0);
    assert_eq!(r0["purchase"], 7_000_000);
    assert_eq!(r0["expenseTotal"], 250_000);
    assert_eq!(r0["harian"], 7_250_000);
    assert_eq!(r0["saldo"], -4_477_020);
    assert_eq!(r0["uangMasuk"], 10_000_000);
    // Days without entries carry the balance forward.
    assert_eq!(sheet["rows"][1]["hasEntry"], false);
    assert_eq!(sheet["rows"][1]["saldo"], -4_477_020);

    // Editing the same date replaces the row instead of adding a second one.
    e.ok("/daily/save", json!({
        "unitId": km6, "date": "2026-05-01", "kg": 1000, "price": 7000, "uangMasuk": 10_000_000,
        "expenses": [{"categoryId": loding, "amount": 200_000}, {"categoryId": bongkar, "amount": 50_000}]
    }));
    // Second day: buy on credit with no money in.
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-05-02", "kg": 500, "price": 7000, "uangMasuk": 0, "expenses": []}));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["totalKg"], 1500.0);
    assert_eq!(sheet["totalPurchase"], 10_500_000);
    assert_eq!(sheet["closing"], -7_977_020);
    assert_eq!(sheet["rows"][1]["saldo"], -7_977_020);

    // Journals: balanced, and Kas Timbangan equals the cashbook closing.
    let l = e.ledger("2026-05");
    assert_eq!(l["balanced"], true);
    assert_eq!(l["totalDebit"], l["totalCredit"]);
    assert_eq!(e.balance("2026-05", "1101"), -7_977_020);
    assert_eq!(e.balance("2026-05", "5101"), 10_500_000);
    assert_eq!(e.balance("2026-05", "6101"), 200_000);
    assert_eq!(e.balance("2026-05", "6102"), 50_000);
    assert_eq!(e.balance("2026-05", "1201"), -10_000_000);
    assert_eq!(e.balance("2026-05", "3101"), -7_227_020);

    // Next month carries the closing balance without re-entering it.
    let june = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-06"}));
    assert_eq!(june["opening"], -7_977_020);
    assert_eq!(june["openingExplicit"], false);
}

#[test]
fn deleting_daily_entry_rolls_back_the_balance() {
    let e = Env::new();
    let km6 = e.id_of("KM6");
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-05-03", "kg": 100, "price": 7000, "uangMasuk": 0, "expenses": []}));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["closing"], -700_000);
    // Find the entry id through the ledger entry list, then delete via the sheet date.
    let conn = crate::db::open_at(&e.data.join("buku.db")).unwrap();
    let id: i64 = conn.query_row("SELECT id FROM daily_entries WHERE unit_id = ?1 AND date = '2026-05-03'", rusqlite::params![km6], |r| r.get(0)).unwrap();
    e.ok("/daily/delete", json!({"id": id}));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["closing"], 0);
    let l = e.ledger("2026-05");
    assert_eq!(l["entries"], 0);
    // Invalid input is rejected with a readable message.
    let err = e.call("/daily/save", json!({"unitId": km6, "date": "2026-02-31", "kg": 1, "price": 1})).unwrap_err();
    assert!(err.contains("Tanggal"), "{err}");
    let err = e.call("/daily/save", json!({"unitId": km6, "date": "2026-05-04", "kg": 100, "price": 7000, "expenses": [{"categoryId": e.cat("SEWA MOBIL"), "amount": 1000}]})).unwrap_err();
    assert!(err.contains("tidak aktif"), "{err}");
}

#[test]
fn garden_fruit_nets_lansir_cost_and_posts_journal() {
    let e = Env::new();
    let sbc = e.id_of("SBC");
    let kebun = e.ok("/master/partner/save", json!({"name": "KEBUN WALET", "isKebun": true}));
    let pid = kebun["id"].as_i64().unwrap();
    e.ok("/garden/save", json!({"unitId": sbc, "date": "2026-05-10", "partnerId": pid, "collector": "JUMA", "tonnage": 5000, "price": 3000, "lansirRate": 500}));
    let list = e.ok("/garden/list", json!({"period": "2026-05"}));
    let row = &list["rows"][0];
    assert_eq!(row["gross"], 15_000_000);
    assert_eq!(row["lansir"], 2_500_000);
    assert_eq!(row["net"], 12_500_000);
    assert_eq!(row["partnerName"], "KEBUN WALET");
    assert_eq!(list["totalTonnage"], 5000.0);
    assert_eq!(list["totalNet"], 12_500_000);
    // Invalid target produces a net loss on the fruit; keep it accepted but negative net is visible.
    assert_eq!(e.balance("2026-05", "5102"), 12_500_000);
    assert_eq!(e.balance("2026-05", "2101"), 12_500_000);
    assert_eq!(e.ledger("2026-05")["balanced"], true);
    // Cashbook saldo does not move for garden purchases (as in the workbook).
    let sheet = e.ok("/daily/sheet", json!({"unitId": sbc, "period": "2026-05"}));
    assert_eq!(sheet["closing"], 0);
}

#[test]
fn sales_scope_rules_and_group_profit() {
    let e = Env::new();
    let km6 = e.id_of("KM6");
    let kpb = e.id_of("KPB");
    let sbc = e.id_of("SBC");
    let gid = e.group("SBR C + KP. BONE");
    let driver = e.ok("/master/driver/save", json!({"name": "DANDI"}))["id"].as_i64().unwrap();
    let buyer = e.ok("/master/partner/save", json!({"name": "SUAN", "isPembeli": true}))["id"].as_i64().unwrap();

    // A unit inside a group cannot be sold as a standalone unit.
    let err = e.call("/sales/save", json!({"scopeType": "unit", "scopeId": kpb, "date": "2026-05-05", "kg": 8000, "price": 3400, "lodingRam": "KP.BONE"})).unwrap_err();
    assert!(err.contains("grup"), "{err}");
    // Loding ram is required.
    let err = e.call("/sales/save", json!({"scopeType": "group", "scopeId": gid, "date": "2026-05-05", "kg": 8000, "price": 3400})).unwrap_err();
    assert!(err.contains("loding"), "{err}");

    e.ok("/daily/save", json!({"unitId": kpb, "date": "2026-05-02", "kg": 5000, "price": 3000, "uangMasuk": 20_000_000}));
    e.ok("/daily/save", json!({"unitId": kpb, "date": "2026-05-03", "kg": 2000, "price": 3000, "uangMasuk": 0, "expenses": [{"categoryId": e.cat("LODING"), "amount": 400_000}]}));
    e.ok("/daily/save", json!({"unitId": sbc, "date": "2026-05-04", "kg": 4000, "price": 2900, "uangMasuk": 0}));
    e.ok("/garden/save", json!({"unitId": sbc, "date": "2026-05-04", "collector": "JUMA", "tonnage": 1000, "price": 3000, "lansirRate": 500}));
    e.ok("/monthly/save", json!({"period": "2026-05", "unitId": kpb, "categoryId": e.cat("GAJI ADMIN"), "name": "Gaji Admin", "amount": 2_500_000}));
    e.ok("/sales/save", json!({"scopeType": "group", "scopeId": gid, "date": "2026-05-06", "driverId": driver, "partnerId": buyer, "kg": 12000, "price": 3500, "lodingRam": "KP.BONE, SBR C"}));
    // A standalone unit sale.
    e.ok("/sales/save", json!({"scopeType": "unit", "scopeId": km6, "date": "2026-05-07", "kg": 3000, "price": 3600, "lodingRam": "KM 6"}));

    let list = e.ok("/sales/list", json!({"period": "2026-05"}));
    assert_eq!(list["rows"].as_array().unwrap().len(), 2);
    assert_eq!(list["totalAmount"], 12_000 * 3500 + 3000 * 3600);

    let scopes = e.ok("/reports/scopes", json!({"period": "2026-05"}));
    let rows = scopes["rows"].as_array().unwrap();
    // Group first, then the two standalone units.
    assert_eq!(rows.len(), 3);
    let g = rows.iter().find(|r| r["scopeType"] == "group").unwrap();
    assert_eq!(g["name"], "SBR C + KP. BONE");
    assert_eq!(g["members"], json!(["KP. BONE", "SAMBERA C"]));
    assert_eq!(g["revenue"], 42_000_000);
    assert_eq!(g["salesCount"], 1);
    assert_eq!(g["kgKeluar"], 12000.0);
    assert_eq!(g["dailyKg"], 11000.0);
    assert_eq!(g["gardenKg"], 1000.0);
    assert_eq!(g["kgMasuk"], 12000.0);
    assert_eq!(g["selisihKg"], 0.0);
    assert_eq!(g["purchaseTbs"], 7_000 * 3000 + 4_000 * 2900);
    assert_eq!(g["gardenGross"], 3_000_000);
    assert_eq!(g["gardenLansir"], 500_000);
    assert_eq!(g["gardenNet"], 2_500_000);
    assert_eq!(g["dailyExpenses"], 400_000);
    assert_eq!(g["monthlyTotal"], 2_500_000);
    let expected_cost = 32_600_000 + 2_500_000 + 400_000 + 2_500_000;
    assert_eq!(g["totalCost"], expected_cost);
    assert_eq!(g["profit"], 42_000_000 - expected_cost);
    assert_eq!(g["uangMasuk"], 20_000_000);
    let km = rows.iter().find(|r| r["name"] == "KM 6").unwrap();
    assert_eq!(km["revenue"], 10_800_000);
    assert_eq!(km["profit"], 10_800_000);
    assert_eq!(km["selisihKg"], 3000.0);

    // Dashboard totals agree with the scope rows.
    let dash = e.ok("/dashboard", json!({"period": "2026-05"}));
    let total_revenue: i64 = rows.iter().map(|r| r["revenue"].as_i64().unwrap()).sum();
    let total_profit: i64 = rows.iter().map(|r| r["profit"].as_i64().unwrap()).sum();
    assert_eq!(dash["revenue"], total_revenue);
    assert_eq!(dash["profit"], total_profit);
    // Monthly cost is a profit cost, not a cashbook movement.
    let kpb_sheet = e.ok("/daily/sheet", json!({"unitId": kpb, "period": "2026-05"}));
    assert_eq!(kpb_sheet["closing"], 20_000_000 - 15_000_000 - 6_000_000 - 400_000);
    // Ledger carries the sale and monthly cost.
    assert_eq!(e.balance("2026-05", "4101"), 52_800_000);
    assert_eq!(e.balance("2026-05", "2102"), 2_500_000);
    assert_eq!(e.ledger("2026-05")["balanced"], true);

    // A group that still has sales cannot be deleted.
    let err = e.call("/master/group/delete", json!({"id": gid})).unwrap_err();
    assert!(err.contains("penjualan"), "{err}");

    // Deleting the group sale empties the group revenue but keeps costs.
    let sale_id = list["rows"].as_array().unwrap().iter().find(|r| r["scopeType"] == "group").unwrap()["id"].as_i64().unwrap();
    e.ok("/sales/delete", json!({"id": sale_id}));
    let scopes = e.ok("/reports/scopes", json!({"period": "2026-05"}));
    let g = scopes["rows"].as_array().unwrap().iter().find(|r| r["scopeType"] == "group").unwrap().clone();
    assert_eq!(g["revenue"], 0);
    assert_eq!(g["salesCount"], 0);
    assert_eq!(g["profit"], -expected_cost);
    // With no sales left the group can be removed.
    e.ok("/master/group/delete", json!({"id": gid}));
    assert_eq!(e.ok("/bootstrap", json!({}))["groups"].as_array().unwrap().len(), 0);
    let _ = (sbc, gid);
}

#[test]
fn central_cash_requires_source_and_summarises_positions() {
    let e = Env::new();
    let pabrik = e.pos("PABRIK GAS");
    let timbangan = e.pos("TIMBANGAN");
    e.ok("/opening/save", json!({"kind": "cash", "period": "2026-05", "amount": 1_003_109}));

    let err = e.call("/kas/save", json!({"date": "2026-05-02", "kind": "masuk", "description": "Setoran", "amount": 5_000_000, "posId": pabrik})).unwrap_err();
    assert!(err.contains("Sumber"), "{err}");
    e.ok("/kas/save", json!({"date": "2026-05-02", "kind": "masuk", "person": "HARIATI", "description": "Setoran unit", "source": "Setoran Unit", "amount": 5_000_000, "posId": pabrik}));
    e.ok("/kas/save", json!({"date": "2026-05-03", "kind": "keluar", "person": "HERY", "description": "Solar", "amount": 1_250_000, "posId": timbangan}));

    let s = e.ok("/kas/sheet", json!({"period": "2026-05"}));
    assert_eq!(s["opening"], 1_003_109);
    assert_eq!(s["totalMasuk"], 5_000_000);
    assert_eq!(s["totalKeluar"], 1_250_000);
    assert_eq!(s["closing"], 4_753_109);
    assert_eq!(s["rows"][0]["saldo"], 6_003_109);
    assert_eq!(s["rows"][1]["saldo"], 4_753_109);
    let pabrik_row = s["pos"].as_array().unwrap().iter().find(|p| p["posId"] == pabrik).unwrap();
    assert_eq!(pabrik_row["masuk"], 5_000_000);
    assert_eq!(pabrik_row["keluar"], 0);
    assert_eq!(s["sources"][0]["name"], "Setoran Unit");
    assert_eq!(s["sources"][0]["amount"], 5_000_000);
    // Ledger: Kas Pusat equals closing, clearing and expense accounts carry the flow.
    assert_eq!(e.balance("2026-05", "1102"), 4_753_109);
    assert_eq!(e.balance("2026-05", "3201"), 5_000_000);
    assert_eq!(e.balance("2026-05", "6901"), 1_250_000);
    assert_eq!(e.ledger("2026-05")["balanced"], true);
    // Next month carries closing.
    let june = e.ok("/kas/sheet", json!({"period": "2026-06"}));
    assert_eq!(june["opening"], 4_753_109);
    assert_eq!(june["openingExplicit"], false);
    // A negative opening is allowed.
    e.ok("/opening/save", json!({"kind": "cash", "period": "2026-05", "amount": -500_000}));
    let s = e.ok("/kas/sheet", json!({"period": "2026-05"}));
    assert_eq!(s["opening"], -500_000);
    assert_eq!(s["closing"], -500_000 + 5_000_000 - 1_250_000);
    assert_eq!(e.balance("2026-05", "1102"), s["closing"].as_i64().unwrap());
    assert_eq!(e.ledger("2026-05")["balanced"], true);
}

#[test]
fn payroll_recap_computes_gross_net_and_categories() {
    let e = Env::new();
    let yudi = e.ok("/master/employee/save", json!({"name": "YUDI", "position": "Operator", "category": "OPERATOR"}));
    let dandi = e.ok("/master/employee/save", json!({"name": "DANDI", "position": "Operator", "category": "OPERATOR"}));
    e.ok("/payroll/save", json!({"period": "2026-05", "employeeId": yudi["id"], "name": "YUDI", "position": "Operator", "category": "operator", "base": 3_200_000, "allowance": 0, "hours": 117, "rate": 20_000, "panjar": 0}));
    e.ok("/payroll/save", json!({"period": "2026-05", "employeeId": dandi["id"], "name": "DANDI", "position": "Operator", "category": "OPERATOR", "base": 1_500_000, "allowance": 1_200_000, "hours": 135, "rate": 20_000, "panjar": 1_000_000, "note": "Panjar mingguan"}));
    e.ok("/payroll/save", json!({"period": "2026-05", "name": "HERI", "position": "Koordinator lapangan", "category": "TIMBANGAN", "base": 4_500_000}));
    // Invalid entries rejected.
    let err = e.call("/payroll/save", json!({"period": "2026-05", "name": "X", "category": "SUPIR", "base": -1})).unwrap_err();
    assert!(err.contains("negatif"), "{err}");

    let s = e.ok("/payroll/sheet", json!({"period": "2026-05"}));
    let rows = s["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    // YUDI: 3,200,000 + 117 * 20,000 = 5,540,000.
    assert_eq!(rows[0]["gross"], 5_540_000);
    assert_eq!(rows[0]["net"], 5_540_000);
    assert_eq!(rows[0]["category"], "OPERATOR");
    // DANDI: 1,500,000 + 1,200,000 + 2,700,000 = 5,400,000; net 4,400,000.
    assert_eq!(rows[1]["gross"], 5_400_000);
    assert_eq!(rows[1]["net"], 4_400_000);
    assert_eq!(s["totalGross"], 5_540_000 + 5_400_000 + 4_500_000);
    assert_eq!(s["totalPanjar"], 1_000_000);
    assert_eq!(s["totalNet"], 5_540_000 + 4_400_000 + 4_500_000);
    let op = s["summary"].as_array().unwrap().iter().find(|c| c["name"] == "OPERATOR").unwrap();
    assert_eq!(op["count"], 2);
    assert_eq!(op["gross"], 10_940_000);
    assert_eq!(op["panjar"], 1_000_000);
    assert_eq!(op["net"], 9_940_000);
    // Payroll is a memo in R1: no ledger rows invented for it.
    assert_eq!(e.ledger("2026-05")["entries"], 0);
    // Deleting a row.
    let id = rows[2]["id"].as_i64().unwrap();
    e.ok("/payroll/delete", json!({"id": id}));
    let s = e.ok("/payroll/sheet", json!({"period": "2026-05"}));
    assert_eq!(s["rows"].as_array().unwrap().len(), 2);
}

#[test]
fn closing_a_month_locks_writes_until_reopened() {
    let e = Env::new();
    let km6 = e.id_of("KM6");
    let pabrik = e.pos("PABRIK GAS");
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-05-05", "kg": 100, "price": 7000, "uangMasuk": 0}));
    let periods = e.ok("/periods/list", json!({}));
    let may = periods["rows"].as_array().unwrap().iter().find(|p| p["period"] == "2026-05").unwrap();
    assert_eq!(may["closed"], false);

    e.ok("/period/close", json!({"period": "2026-05"}));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["closed"], true);
    for (route, body) in [
        ("/daily/save", json!({"unitId": km6, "date": "2026-05-06", "kg": 1, "price": 1})),
        ("/sales/save", json!({"scopeType": "unit", "scopeId": km6, "date": "2026-05-06", "kg": 1, "price": 1, "lodingRam": "KM 6"})),
        ("/kas/save", json!({"date": "2026-05-06", "kind": "masuk", "description": "x", "source": "Modal", "amount": 1, "posId": pabrik})),
        ("/garden/save", json!({"unitId": e.id_of("SBC"), "date": "2026-05-06", "tonnage": 1, "price": 1})),
        ("/monthly/save", json!({"period": "2026-05", "unitId": km6, "categoryId": e.cat("GAJI ADMIN"), "amount": 1})),
        ("/payroll/save", json!({"period": "2026-05", "name": "X", "category": "SUPIR", "base": 1})),
        ("/opening/save", json!({"kind": "unit", "refId": km6, "period": "2026-05", "amount": 5})),
    ] {
        let err = e.call(route, body).unwrap_err();
        assert!(err.contains("ditutup"), "{route}: {err}");
    }
    // Cash workbook sheet also refuses to load? No: reads stay available.
    assert_eq!(e.ok("/kas/sheet", json!({"period": "2026-05"}))["closed"], true);
    // Another month is untouched by the close.
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-06-01", "kg": 100, "price": 7000, "uangMasuk": 0}));
    // Reopen lets edits through again.
    e.ok("/period/reopen", json!({"period": "2026-05"}));
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-05-06", "kg": 200, "price": 7000, "uangMasuk": 0}));
    let sheet = e.ok("/daily/sheet", json!({"unitId": km6, "period": "2026-05"}));
    assert_eq!(sheet["totalKg"], 300.0);
    assert_eq!(sheet["closed"], false);
}

#[test]
fn master_data_crud_and_unit_categories() {
    let e = Env::new();
    // Categories: create with selected units, rename, restrict.
    let created = e.ok("/master/category/create", json!({"name": "timbang ulang", "unitIds": [e.id_of("KM6")]}));
    let cid = created["id"].as_i64().unwrap();
    let boot = e.ok("/bootstrap", json!({}));
    let cat = boot["categories"].as_array().unwrap().iter().find(|c| c["id"] == cid).unwrap().clone();
    assert_eq!(cat["name"], "TIMBANG ULANG");
    assert_eq!(cat["unitIds"], json!([e.id_of("KM6")]));
    let err = e.call("/master/category/create", json!({"name": "TIMBANG ULANG", "unitIds": []})).unwrap_err();
    assert!(err.contains("sudah ada"), "{err}");
    e.ok("/master/category/rename", json!({"id": cid, "name": "Timbang Ulang"}));
    // Use it in a daily entry, then it can no longer be removed from KM 6.
    e.ok("/daily/save", json!({"unitId": e.id_of("KM6"), "date": "2026-05-08", "kg": 100, "price": 7000, "expenses": [{"categoryId": cid, "amount": 50_000}]}));
    let err = e.call("/master/category/unit-set", json!({"unitId": e.id_of("KM6"), "categoryIds": [e.cat("LODING")]})).unwrap_err();
    assert!(err.contains("sudah dipakai"), "{err}");
    // Removing another unused category from a unit works.
    e.ok("/master/category/unit-set", json!({"unitId": e.id_of("DRD"), "categoryIds": [e.cat("LODING"), e.cat("LAIN-LAIN")]}));
    let err = e.call("/daily/save", json!({"unitId": e.id_of("DRD"), "date": "2026-05-08", "kg": 100, "price": 7000, "expenses": [{"categoryId": e.cat("BONGKAR"), "amount": 1}]})).unwrap_err();
    assert!(err.contains("tidak aktif"), "{err}");
    // Unused category can be deleted.
    let unused = e.ok("/master/category/create", json!({"name": "SEMENTARA", "unitIds": []}));
    e.ok("/master/category/delete", json!({"id": unused["id"]}));

    // Units: add one, duplicate code rejected, in-use unit cannot be deleted.
    let new_unit = e.ok("/master/unit/save", json!({"code": "tlg", "name": "TELAGA", "location": "Timbangan Telaga", "sort": 5}));
    assert_eq!(new_unit["id"].as_i64().is_some(), true);
    let err = e.call("/master/unit/save", json!({"code": "KM6", "name": "Lain"})).unwrap_err();
    assert!(err.contains("sudah dipakai"), "{err}");
    let err = e.call("/master/unit/delete", json!({"id": e.id_of("KM6")})).unwrap_err();
    assert!(err.contains("sudah dipakai"), "{err}");
    e.ok("/master/unit/delete", json!({"id": new_unit["id"]}));

    // Groups: a unit already in one group cannot join a second; unit with unit sales cannot join.
    let err = e.call("/master/group/save", json!({"name": "Grup Dua", "unitIds": [e.id_of("KPB"), e.id_of("KM6")]})).unwrap_err();
    assert!(err.contains("sudah tergabung"), "{err}");
    e.ok("/sales/save", json!({"scopeType": "unit", "scopeId": e.id_of("DRD"), "date": "2026-05-09", "kg": 100, "price": 3500, "lodingRam": "D. REDAN"}));
    let err = e.call("/master/group/save", json!({"name": "Grup Tiga", "unitIds": [e.id_of("DRD")]})).unwrap_err();
    assert!(err.contains("penjualan satuan"), "{err}");
    // Create a new group for KM 6 and D. REDAN? D. REDAN has unit sales, so use only a fresh unit.
    let u2 = e.ok("/master/unit/save", json!({"code": "BLG", "name": "BALING", "sort": 6}));
    let g = e.ok("/master/group/save", json!({"name": "KM 6 + BLG", "unitIds": [e.id_of("KM6"), u2["id"]]}));
    assert!(g["id"].as_i64().is_some());
    let boot = e.ok("/bootstrap", json!({}));
    assert_eq!(boot["groups"].as_array().unwrap().len(), 2);

    // Partners, drivers, employees.
    let p = e.ok("/master/partner/save", json!({"name": "CGS", "isPembeli": true, "note": "Pembeli tetap"}));
    e.ok("/master/partner/save", json!({"id": p["id"], "name": "CGS", "isPembeli": true, "isSupplier": true}));
    let d = e.ok("/master/driver/save", json!({"name": "FAJAR"}));
    e.ok("/master/driver/save", json!({"id": d["id"], "name": "FAJAR", "note": "Truk 2"}));
    let err = e.call("/master/partner/save", json!({"name": "KOSONG"})).unwrap_err();
    assert!(err.contains("peran"), "{err}");
    let emp = e.ok("/master/employee/save", json!({"name": "RATNA", "position": "Admin KP. BONE", "category": "TIMBANGAN"}));
    e.ok("/master/employee/save", json!({"id": emp["id"], "name": "RATNA", "position": "Admin KP. BONE", "category": "TIMBANGAN", "active": false}));
    e.ok("/master/employee/delete", json!({"id": emp["id"]}));
    // Company name is editable.
    e.ok("/master/company", json!({"name": "GAS JAYA"}));
    let boot = e.ok("/bootstrap", json!({}));
    assert_eq!(boot["payrollCategories"].as_array().unwrap().len() >= 6, true);
}

#[test]
fn exports_write_csv_and_pdf_files() {
    let e = Env::new();
    let km6 = e.id_of("KM6");
    let pabrik = e.pos("PABRIK GAS");
    e.ok("/daily/save", json!({"unitId": km6, "date": "2026-05-05", "kg": 4200, "price": 7100, "uangMasuk": 30_000_000, "expenses": [{"categoryId": e.cat("LODING"), "amount": 250_000}]}));
    e.ok("/sales/save", json!({"scopeType": "unit", "scopeId": km6, "date": "2026-05-06", "kg": 4000, "price": 7300, "lodingRam": "KM 6", "partnerName": "x"}));
    e.ok("/kas/save", json!({"date": "2026-05-07", "kind": "masuk", "person": "HARIATI", "description": "Setoran unit; tahap 1", "source": "Setoran Unit", "amount": 5_000_000, "posId": pabrik}));
    e.ok("/payroll/save", json!({"period": "2026-05", "name": "YUDI", "position": "Operator", "category": "OPERATOR", "base": 3_200_000, "hours": 117, "rate": 20_000}));
    e.ok("/monthly/save", json!({"period": "2026-05", "unitId": km6, "categoryId": e.cat("GAJI ADMIN"), "name": "Ibu dan Pak Sultan", "amount": 6_000_000}));

    let csv = e.ok("/laporan/export", json!({"kind": "timbangan", "period": "2026-05", "unitId": km6, "format": "csv"}));
    let path = std::path::PathBuf::from(csv["path"].as_str().unwrap());
    assert!(path.exists(), "{}", path.display());
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.starts_with('\u{feff}'));
    assert!(content.contains("Tanggal;Berat (kg);Harga;Jumlah;LODING;BONGKAR;UANG JALAN;LANSIR;RUMAH & PLN;LAIN-LAIN;Uang Masuk;Harian;Saldo"));
    assert!(content.contains("2026-05-05;4200;7100;29820000;250000;0;0;0;0;0;30000000;30070000;"), "{content}");
    assert!(content.contains("TOTAL;4200;;29820000;250000;0;0;0;0;0;30000000;30070000;"));
    let pdf = e.ok("/laporan/export", json!({"kind": "timbangan", "period": "2026-05", "unitId": km6, "format": "pdf"}));
    let ppath = std::path::PathBuf::from(pdf["path"].as_str().unwrap());
    let bytes = std::fs::read(&ppath).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert!(bytes.ends_with(b"%%EOF\n"));
    assert!(ppath.extension().unwrap() == "pdf");
    assert!(ppath.file_name().unwrap().to_string_lossy().contains("KM-6"));

    let mut kas_csv = String::new();
    for kind in ["penjualan", "kas", "gaji", "laba", "jurnal"] {
        for format in ["csv", "pdf"] {
            let r = e.ok("/laporan/export", json!({"kind": kind, "period": "2026-05", "format": format}));
            let p = std::path::PathBuf::from(r["path"].as_str().unwrap());
            assert!(p.exists(), "{kind} {format}: {}", p.display());
            assert!(p.metadata().unwrap().len() > 100);
            assert_eq!(r["format"], format);
            if kind == "kas" && format == "csv" {
                kas_csv = std::fs::read_to_string(&p).unwrap();
            }
        }
    }
    // Kas pusat: one debet column and one kredit column per pos kas.
    assert!(kas_csv.contains("Tanggal;Nama;Keterangan;Sumber;Unit;Debet;Kredit PABRIK GAS;Kredit CV. AZKA;Kredit KEBUN & EXA;Kredit TIMBANGAN;Kredit LAIN-LAIN;Saldo"), "{kas_csv}");
    assert!(kas_csv.contains("2026-05-07;HARIATI;\"Setoran unit; tahap 1\";Setoran Unit;;5000000;;;;;;5000000"), "{kas_csv}");
    // A CSV from an empty month still has a header and totals.
    let empty = e.ok("/laporan/export", json!({"kind": "laba", "period": "2026-07", "format": "csv"}));
    let c = std::fs::read_to_string(empty["path"].as_str().unwrap()).unwrap();
    assert!(c.contains("Lingkup;Unit;Penjualan TBS"));
    // Unknown report or format.
    assert!(e.call("/laporan/export", json!({"kind": "x", "period": "2026-05", "format": "csv"})).is_err());
    assert!(e.call("/laporan/export", json!({"kind": "kas", "period": "2026-05", "format": "xls"})).is_err());
}

#[test]
fn backup_and_app_info() {
    let e = Env::new();
    let info = e.ok("/app/info", json!({}));
    assert_eq!(info["theme"], "light");
    assert!(info["dbPath"].as_str().unwrap().ends_with("buku.db"));
    let b = e.ok("/backup/now", json!({}));
    let path = std::path::PathBuf::from(b["path"].as_str().unwrap());
    assert!(path.exists());
    // The backup is a readable SQLite database with the seeded masters.
    let conn = rusqlite::Connection::open(&path).unwrap();
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM units", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 4);
    // Daily auto backup happened on first request.
    let info = e.ok("/app/info", json!({}));
    assert!(info["backupCount"].as_i64().unwrap() >= 2);
    // Theme preference persists.
    e.ok("/pref/save", json!({"theme": "dark"}));
    assert_eq!(e.ok("/app/info", json!({}))["theme"], "dark");
    assert_eq!(e.ok("/bootstrap", json!({}))["theme"], "dark");
    e.ok("/pref/save", json!({"theme": "light"}));
}
