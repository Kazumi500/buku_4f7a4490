# Buku - Kas & Laporan Bulanan GAS JAYA

Aplikasi desktop Windows untuk kas dan laporan bulanan usaha timbangan TBS **GAS JAYA**. Buku ini menggantikan berkas kerja Excel `5 MEI.xlsx`: buku kas harian tiap unit timbangan, pembelian buah kebun, penjualan TBS per unit atau grup, kas pusat, rekap gaji dan panjar, laporan laba per lingkup, ekspor CSV/PDF, tutup buku, serta cadangan otomatis. Semua data tersimpan lokal di komputer ini.

Tampilan sepenuhnya berbahasa Indonesia dengan format `Rp1.234.567` dan tanggal `dd/mm/yyyy`. Semua isian tanggal bisa diketik atau dipilih lewat kalender (tombol panah di samping kotak tanggal), dan semua isian angka mengelompokkan ribuan dengan titik otomatis saat diketik, misalnya `1.234.567` atau `1.234,5`.

## Menjalankan

Prasyarat: NSH CLI (`nsh`) dan toolchain Rust (edition yang dipakai NSH) dengan `cargo` tersedia di `PATH`. Di mesin ini `nsh` ada di `C:\Users\Administrator\AppData\Local\nsh\bin` dan `cargo` di `C:\Users\Administrator\.cargo\bin`.

```sh
nsh run        # menjalankan aplikasi desktop
nsh check      # pemeriksaan tipe TSX terhadap deklarasi modul native
nsh test       # uji antarmuka headless (App.test.tsx)
cd ext/buku-native && cargo test   # uji integrasi backend Rust
```

Variabel lingkungan opsional:

| Variabel | Arti | Bawaan |
|---|---|---|
| `BUKU_DATA_DIR` | folder basis data dan cadangan | `%APPDATA%\Buku` |
| `BUKU_EXPORT_DIR` | folder hasil ekspor CSV/PDF | `%USERPROFILE%\Documents\Buku\Ekspor` |

Berkas utama: `<BUKU_DATA_DIR>\buku.db` (SQLite, mode WAL). Cadangan harian otomatis ada di `<BUKU_DATA_DIR>\backups`.

## Build lewat GitHub Actions

Seluruh pemeriksaan dan paket Windows bisa dibuat di GitHub, tanpa membangun di komputer ini. Berkas alurnya ada di `.github/workflows/build.yml`.

Alur kerja berjalan pada:

- push ke `main`: menjalankan `nsh check`, `nsh test`, lalu `nsh package --target windows`;
- pull request: hanya `nsh check` dan `nsh test`;
- tombol **Run workflow** di tab Actions untuk menjalankannya kapan saja;
- tag `v*` (misalnya `v1.0.0`): paket juga diunggah sebagai rilis GitHub.

Hasil setiap jalur tersedia sebagai artifact **Buku-Windows-<nomor jalur>** di halaman jalur Actions: `Buku.zip`, skrip `Buku.iss`, dan `Buku-setup.exe` bila Inno Setup tersedia (alur kerja memeriksa dan memasangnya lebih dulu). Runner GitHub memakai Windows, Rust, dan NSH 0.10.1 yang sama dengan pengembangan lokal.

### Mengunggah proyek ke GitHub

Folder `C:\Users\Administrator\buku` belum berupa repositori Git. Buat repositori kosong di GitHub (disarankan privat), lalu di PowerShell:

```powershell
cd C:\Users\Administrator\buku
git init -b main
git add .
git commit -m "Buku 1.0.0"
git remote add origin https://github.com/<akun>/buku.git
git push -u origin main
```

Untuk membuat rilis dari sebuah tag:

```powershell
git tag v1.0.0
git push origin v1.0.0
```

## Cakupan R1

Satu perusahaan (nama bisa diubah di Master Data, bawaan GAS JAYA), tanpa login, tanpa data contoh. Semua layar menampilkan keadaan kosong yang jelas sampai transaksi nyata dicatat.

### Master Data

- **Perusahaan**: nama perusahaan yang tampil di sidebar dan judul laporan.
- **Unit**: kode unik, nama, lokasi, urutan, status aktif. Bawaan: KM 6 (KM6), KP. BONE (KPB), SAMBERA C (SBC), D. REDAN (DRD). Unit yang sudah dipakai tidak bisa dihapus; nonaktifkan saja.
- **Grup penjualan**: gabungan beberapa unit sebagai satu lingkup penjualan dan laba. Bawaan: `SBR C + KP. BONE` berisi KP. BONE dan SAMBERA C. Satu unit hanya boleh berada di satu grup.
- **Pos kas**: pengelompokan kas pusat. Bawaan: PABRIK GAS, CV. AZKA, KEBUN & EXA, TIMBANGAN, LAIN-LAIN. Pos yang sudah dipakai transaksi tidak bisa dihapus.
- **Kategori biaya**: tiap kategori punya akun beban `61xx` sendiri dan dipetakan per unit. Bawaan 10 kategori: LODING, BONGKAR, UANG JALAN, LANSIR, RUMAH & PLN, SEWA MOBIL, BENSIN / BRI LINK, LAIN-LAIN, GAJI ADMIN, BIAYA BULANAN LAIN. Pemetaan ke unit diatur dengan tombol unit di baris kategori. Kategori yang sudah dipakai data sebuah unit tidak bisa dilepas dari unit itu, dan kategori yang sudah dipakai transaksi tidak bisa dihapus.
- **Rekanan**: bisa berperan Supplier, Pembeli (SPB), Kebun, atau lebih dari satu. Rekanan yang sudah dipakai penjualan atau buah kebun tidak bisa dihapus; nonaktifkan saja.
- **Supir**: nama dan catatan; yang sudah dipakai penjualan tidak bisa dihapus.
- **Karyawan**: nama, jabatan, kategori gaji, gaji pokok, tunjangan, upah per jam, urutan, status. Menjadi pilihan cepat saat mengisi rekap gaji.

Pilihan kategori gaji (TIMBANGAN, SUPIR, SUPIR KEBUN, SUPI AJI, NARI, OPERATOR) dan saran sumber dana kas pusat (Setoran Unit, Modal Pemilik, Pinjaman, Lain-lain) tersimpan sebagai saran; nilai baru dari data yang sudah ada ikut ditambahkan.

### Buku Kas Timbangan

- Satu transaksi per unit per tanggal, untuk semua hari dalam bulan terpilih (hari kosong tetap tampil sebagai baris saldo berjalan).
- Isian: berat TBS (kg), harga beli (Rp/kg), uang masuk, biaya per kategori yang aktif untuk unit itu, catatan.
- **Pembelian TBS** = berat x harga. **Harian** = pembelian + seluruh biaya. **Saldo berjalan** = saldo awal + uang masuk - harian.
- **Saldo awal** disimpan per unit dan mulai berlaku dari periode yang dipilih; nilai baru menggantikan titik awal sebelumnya untuk unit itu. Tanpa saldo awal, perhitungan dimulai dari nol.
- **Buah kebun**: tonase (kg), harga (Rp/kg), lansir (Rp/kg), rekanan/kebun, pengumpul. Bruto = round(tonase x harga), lansir = round(tonase x tarif), neto = bruto - lansir. Neto menjadi biaya unit dan tonase menambah kg masuk lingkup.

### Penjualan TBS

- Dicatat per **unit tunggal** (unit yang tidak tergabung di grup) atau per **grup penjualan**. Unit yang sudah masuk grup harus dijual lewat grupnya; unit yang sudah punya penjualan satuan tidak bisa dimasukkan ke grup; grup yang masih punya penjualan tidak bisa dihapus.
- Isian: tanggal, lingkup, supir, pembeli (SPB), berat (kg), harga jual (Rp/kg), **loding ram wajib**, catatan. Jumlah = berat x harga.
- **Laba per lingkup** = penjualan - (pembelian TBS + neto buah kebun + biaya harian unit + biaya bulanan unit). Margin = laba / penjualan. **Selisih kg** = kg keluar (terjual) - kg masuk (timbangan + buah kebun).
- **Biaya bulanan unit**: biaya rutin per unit per periode (unit, kategori, uraian, jumlah, catatan). Tidak mengurangi saldo kas timbangan, tetapi mengurangi laba unit dan dijurnal di akhir bulan.

### Kas Pusat

- Transaksi **dana masuk** dan **pengeluaran** dengan tanggal, nama orang/pengirim, keterangan wajib, nilai, dan pos kas.
- **Sumber dana masuk wajib dipilih** untuk dana masuk; pengeluaran mengosongkan sumber. Unit asal boleh diisi untuk dana masuk.
- Tabel kas pusat mengikuti lembar KAS berkas kerja: satu kolom **Debet** untuk dana masuk dan kolom **Kredit** terpisah untuk setiap pos kas (hanya kolom pos yang dipilih yang berisi nilai pengeluaran). Ekspor CSV/PDF memakai susunan kolom yang sama, ditambah baris saldo awal dan total.
- Ringkasan per pos kas, per sumber dana, per nama pada pengeluaran, serta saldo awal dan saldo berjalan kas pusat. Saldo awal kas pusat memakai mekanisme saldo awal yang sama.

### Gaji & Panjar

- Rekap bulanan per karyawan (boleh ambil dari master karyawan) dan ringkasan per kategori.
- Bruto = gaji pokok + tunjangan + round(jam kerja x upah per jam). Terima bersih = bruto - panjar.
- Pada R1 rekap gaji bersifat memo operasional dan belum membentuk jurnal.

### Laporan & Ekspor

- Ekspor **CSV** (UTF-8 dengan BOM, pemisah titik koma `;`, akhir baris CRLF, desimal titik) dan **PDF** (A4 mendatar, Helvetica, halaman lanjutan, nomor halaman, cap waktu) untuk: buku kas timbangan (per unit), penjualan TBS (bisa semua lingkup atau satu lingkup), kas pusat, rekap gaji, laba per unit dan grup, serta jurnal umum.
- Nama berkas: `<Jenis>_<periode>[_<rincian>]_<YYYYMMDD-HHMMSS>.<ext>` di folder ekspor. Lokasi berkas terakhir tampil di halaman Laporan.
- **Buku besar & neraca saldo**: daftar saldo tiap akun (debit, kredit, saldo), total debit dan kredit, status seimbang, serta jumlah entri jurnal.
- **Saldo awal tersimpan**: daftar semua titik saldo awal unit dan kas pusat.

### Tutup Buku

- Menutup buku mengunci seluruh penulisan (transaksi harian, buah kebun, penjualan, biaya bulanan, kas pusat, gaji, saldo awal) pada bulan tersebut. Membaca dan mengekspor tetap bisa. Bulan bisa dibuka kembali bila ada koreksi.
- **Cadangan**: otomatis sekali sehari saat aplikasi dipakai (menyimpan tujuh berkas harian terakhir) dan manual lewat tombol "Cadangkan sekarang". Cadangan manual tidak ikut rotasi otomatis. Halaman ini juga menampilkan lokasi basis data, folder cadangan, folder ekspor, dan jumlah berkas cadangan.
- Untuk memulihkan data: tutup aplikasi, lalu ganti `buku.db` dengan berkas dari folder cadangan.

## Jurnal otomatis (double-entry)

Setiap transaksi membentuk tepat satu entri jurnal berpasangan. Entri ditulis ulang saat transaksi disimpan dan dihapus saat transaksi dihapus. Jurnal tidak terlihat di layar pencatatan, tetapi tersedia di halaman Laporan dan ekspor.

| Sumber | Debit | Kredit | Tanggal | Catatan |
|---|---|---|---|---|
| Buku kas harian: pembelian TBS | 5101 Pembelian TBS | 1101 Kas Timbangan | tanggal transaksi | per unit |
| Buku kas harian: biaya per kategori | 61xx kategori | 1101 Kas Timbangan | tanggal transaksi | satu baris per kategori |
| Buku kas harian: uang masuk | 1101 Kas Timbangan | 1201 Piutang Penjualan TBS | tanggal transaksi | |
| Buah kebun | 5102 Pembelian Buah Kebun (neto) | 2101 Utang Pembelian Buah Kebun (neto) | tanggal transaksi | neto = bruto - lansir |
| Penjualan TBS | 1201 Piutang Penjualan TBS | 4101 Penjualan TBS | tanggal transaksi | memo loding ram dan lingkup |
| Biaya bulanan unit | 61xx kategori | 2102 Utang Biaya Operasional | hari terakhir bulan | |
| Kas pusat: dana masuk | 1102 Kas Pusat | 3201 Dana Masuk Pusat | tanggal transaksi | memo memuat sumber dana |
| Kas pusat: pengeluaran | 6901 Biaya Operasional Pusat | 1102 Kas Pusat | tanggal transaksi | |
| Saldo awal unit / kas pusat | 1101 / 1102 | 3101 Saldo Awal | tanggal 1 periode saldo awal | nilai negatif dijurnal sebagai debit/kredit negatif |

Akun: `11xx` kas, `1201` piutang, `2101`/`2102` utang, `3101` saldo awal, `3201` dana masuk pusat, `4101` penjualan, `5101`/`5102` pembelian, `61xx` beban per kategori, `6901` beban operasional pusat. Tipe akun mengikuti format `aset`, `liabilitas`, `ekuitas`, `pendapatan`, `beban`.

## Arsitektur

```text
App.tsx                      kerangka aplikasi: sidebar, bilah periode, halaman aktif
theme.json                   token warna tipografi terang/gelap
src/
  api.ts                     tipe data dan call<T>(route, body) ke modul native
  state.ts                   sinyal halaman, periode, bootstrap, toast, ekspor, query()
  fmt.ts                     format rupiah, angka, tanggal, periode, pengelompokan ribuan
  ui.tsx                     komponen bersama: tombol, kartu, tabel, modal, picker, pemilih tanggal, konfirmasi
  fonts.ts                   keluarga font IBM Plex Sans dan Mono
  pages/
    Dashboard.tsx            Ringkasan
    Timbangan.tsx            Buku Kas Timbangan dan buah kebun
    Penjualan.tsx            Penjualan TBS, laba per lingkup, biaya bulanan
    Kas.tsx                  Kas Pusat
    Gaji.tsx                 Gaji & Panjar
    Laporan.tsx              Laporan & Ekspor, buku besar, saldo awal
    TutupBuku.tsx            Tutup Buku, cadangan, info aplikasi
    OpeningModal.tsx         modal saldo awal bersama
    Master.tsx               Master Data
ext/buku-native/
  src/lib.rs                 modul native: Api.request(route, body) JSON masuk/keluar
  src/api.rs                 dispatcher rute, cadangan otomatis dan manual, info aplikasi
  src/db.rs                  skema SQLite, akun template, data awal master
  src/master.rs              rute master data dan /bootstrap
  src/ops.rs                 rute harian, buah kebun, penjualan, biaya bulanan, kas, gaji, saldo awal, periode
  src/ledger.rs              posting jurnal otomatis tiap sumber
  src/reports.rs             perhitungan buku kas, laba lingkup, kas pusat, gaji, ringkasan, jurnal
  src/export.rs              pembentuk laporan CSV/PDF
  src/pdf.rs                 penulis PDF minimal
  src/util.rs                format dan utilitas tanggal/angka
  src/tests.rs               uji integrasi backend
App.test.tsx                 uji antarmuka headless
```

Seluruh komunikasi antarmuka dan backend lewat satu fungsi Rust `Api.request(route: String, body: String)`; TSX memanggilnya melalui `call<T>(route, body)` di `src/api.ts`.

## Pengujian

- `cd ext/buku-native && cargo test`: 11 uji integrasi yang mencakup data awal master, CRUD master dan pemetaan kategori unit, saldo berjalan timbangan dan jurnalnya, penghapusan transaksi, buah kebun dan lansir, aturan lingkup penjualan dan laba grup, kas pusat dan kewajiban sumber dana, rekap gaji, tutup/buka kembali periode, cadangan dan info aplikasi, serta ekspor CSV/PDF.
- `nsh test`: 3 uji antarmuka headless (ditambah 11 uji backend yang ikut berjalan): pembukaan aplikasi dan navigasi ke semua halaman; putaran lengkap saldo awal, transaksi harian, muat ulang, dan penghapusan dengan konfirmasi; serta pemilihan tanggal lewat kalender, pengetikan tanggal manual, dan pengelompokan ribuan pada isian angka. Jalankan dengan `BUKU_DATA_DIR` ke folder sementara bila menginginkan basis data bersih:

```powershell
$env:BUKU_DATA_DIR = "$env:TEMP\buku-test"; nsh test
```

## Rencana R2+

R1 sengaja dibatasi pada penggantian buku kerja Excel dengan jurnal otomatis yang tersembunyi. Rencana berikutnya:

- Laporan keuangan formal (neraca, laba rugi, arus kas) dari jurnal yang sudah ada.
- Piutang dan utang usaha, persediaan, penggajian penuh dengan pajak dan BPJS.
- Proyek/kebun sebagai pusat biaya, pembuat formulir, dan login pengguna.
