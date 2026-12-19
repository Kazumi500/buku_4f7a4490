// Headless smoke tests for the Buku desktop UI: boot, navigation and one full cashbook round trip.
import { expect, open, test } from "nsh/test";

test("aplikasi terbuka dan semua halaman utama dapat dibuka", async () => {
  const app = await open("./App.tsx", { width: 1920, height: 1000 });
  await app.waitFor("id:nav-timbangan");
  const texts = app.texts();
  expect(texts).toContain("BUKU");
  expect(texts).toContain("Ringkasan");
  expect(texts).toContain("Master Data");
  await app.waitFor("id:dash-scopes");

  await app.press("id:nav-timbangan");
  await app.waitFor("id:daily-table");
  expect(app.texts()).toContain("Buku Kas Timbangan");
  expect(app.texts()).toContain("KM 6");

  await app.press("id:nav-penjualan");
  await app.waitFor("id:sales-table");
  await app.waitFor("text:SBR C + KP. BONE");
  expect(app.texts()).toContain("Penjualan TBS");

  await app.press("id:nav-kas");
  await app.waitFor("id:kas-table");
  expect(app.texts()).toContain("Kas Pusat");

  await app.press("id:nav-gaji");
  await app.waitFor("id:payroll-table");
  expect(app.texts()).toContain("Gaji & Panjar");

  await app.press("id:nav-laporan");
  await app.waitFor("id:ledger-table");
  await app.waitFor("id:opening-table");
  expect(app.texts()).toContain("Laporan & Ekspor");

  await app.press("id:nav-tutup");
  await app.waitFor("id:periods-table");
  expect(app.texts()).toContain("Tutup Buku");

  await app.press("id:nav-master");
  await app.waitFor("id:company-name");
  await app.press("id:master-tab-unit");
  await app.waitFor("id:unit-table");
  await app.press("id:master-tab-kategori");
  await app.waitFor("id:cat-add");

  await app.press("id:nav-ringkasan");
  await app.waitFor("id:dash-scopes");
});

test("saldo awal, transaksi harian timbangan tersimpan, dan bisa dihapus", async () => {
  const app = await open("./App.tsx", { width: 1920, height: 1000 });
  await app.waitFor("id:nav-timbangan");
  await app.press("id:nav-timbangan");
  await app.waitFor("id:daily-table");

  // Opening balance for the first unit and the running period.
  await app.press("id:daily-opening");
  await app.waitFor("id:opening-modal");
  await app.clear("id:opening-amount");
  await app.type("id:opening-amount", "1000000");
  await app.press("id:opening-save");
  await app.waitFor("id:opening-modal", { state: "gone" });
  await app.waitFor("text:Rp1.000.000");

  // One daily entry: 100 kg x Rp2.000 = Rp200.000 purchase, Rp500.000 cash in.
  await app.press("id:daily-add");
  await app.waitFor("id:daily-modal");
  await app.type("id:daily-kg", "100");
  await app.type("id:daily-price", "2000");
  await app.type("id:daily-uangmasuk", "500000");
  expect(app.texts()).toContain("Rp200.000");
  await app.press("id:daily-save");
  await app.waitFor("id:daily-modal", { state: "gone" });
  await app.waitFor("text:Rp1.300.000");

  // Leave the page and come back: values are read again from the backend.
  await app.press("id:nav-ringkasan");
  await app.waitFor("id:dash-scopes");
  await app.press("id:nav-timbangan");
  await app.waitFor("text:Rp1.300.000");

  // Delete the daily entry through the confirmation dialog.
  await app.press("text:Hapus");
  await app.waitFor("id:confirm-modal");
  await app.press("id:confirm-ok");
  await app.waitFor("text:Rp1.300.000", { state: "gone" });
  await app.waitFor("id:daily-table");
});

test("tanggal bisa dipilih lewat kalender atau diketik, dan angka dikelompokkan ribuan", async () => {
  const app = await open("./App.tsx", { width: 1920, height: 1000 });
  await app.waitFor("id:nav-timbangan");
  await app.press("id:nav-timbangan");
  await app.waitFor("id:daily-table");
  await app.press("id:daily-add");
  await app.waitFor("id:daily-modal");

  // The date field is a text input paired with a calendar button.
  expect(app.value("id:daily-date")).not.toBeNull();
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  const ym = `${now.getFullYear()}-${pad(now.getMonth() + 1)}`;
  await app.press("id:daily-date-picker");
  await app.waitFor("id:daily-date-panel");
  await app.waitFor("id:daily-date-month");
  await app.press("id:daily-date-prev");
  await app.press("id:daily-date-next");
  await app.press(`id:daily-date-day-${ym}-15`);
  await app.waitFor("id:daily-date-panel", { state: "gone" });
  expect(app.value("id:daily-date")).toBe(`15/${pad(now.getMonth() + 1)}/${now.getFullYear()}`);

  // Typing a date by hand still works.
  await app.clear("id:daily-date");
  await app.type("id:daily-date", "05/05/2026");
  expect(app.value("id:daily-date")).toBe("05/05/2026");

  // Numeric fields group thousands with dots and keep a comma decimal.
  await app.type("id:daily-kg", "1234567");
  expect(app.value("id:daily-kg")).toBe("1.234.567");
  await app.clear("id:daily-kg");
  await app.type("id:daily-kg", "1234,5");
  expect(app.value("id:daily-kg")).toBe("1.234,5");
  await app.type("id:daily-price", "2000");
  expect(app.value("id:daily-price")).toBe("2.000");
  expect(app.texts()).toContain("Rp2.469.000");
  await app.type("id:daily-uangmasuk", "500000");
  expect(app.value("id:daily-uangmasuk")).toBe("500.000");

  await app.press("id:daily-cancel");
  await app.waitFor("id:daily-modal", { state: "gone" });
});
