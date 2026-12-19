# Penjelasan Fitur Buku - Kas & Laporan Bulanan GAS JAYA

Dokumen ini menjelaskan setiap fitur aplikasi Buku, fungsinya, isian, rumus, aturan validasi, jurnal otomatis, dan hasil ekspor. Semua angka contoh memakai format `Rp1.234.567`, tanggal `dd/mm/yyyy`, dan periode `YYYY-MM`.

## 1. Gambaran besar

Buku adalah aplikasi desktop Windows untuk usaha timbangan TBS GAS JAYA. Aplikasi menggantikan berkas kerja Excel: semua pencatatan dilakukan di layar, sedangkan buku besar akuntansi (jurnal debit-kredit) dibentuk otomatis di belakang layar.

Prinsip yang dipakai di seluruh aplikasi:

- **Satu perusahaan**: identitas perusahaan (`GAS JAYA`) tampil di sidebar dan judul laporan, dapat diubah di Master Data.
- **Periode bulanan**: setiap halaman bekerja pada bulan yang dipilih di bilah atas. Semua transaksi disimpan dengan tanggal, lalu dikelompokkan per bulan.
- **Unit sebagai pusat kas**: setiap unit timbangan (misalnya KM 6, KP. BONE) memiliki buku kas harian sendiri dengan saldo berjalan.
- **Dua jenis lingkup penjualan**: unit tunggal dan grup penjualan (gabungan beberapa unit). Laporan laba dihitung per lingkup agar tidak dobel.
- **Jurnal otomatis**: setiap transaksi operasional memiliki satu entri jurnal berpasangan (debit = kredit) yang ditulis ulang saat transaksi diubah dan dihapus saat transaksi dihapus.
- **Lokal dan offline**: data tersimpan di SQLite di komputer ini, tanpa login dan tanpa server. Berkas CSV/PDF disimpan ke folder ekspor.
- **Bahasa dan format**: seluruh antarmuka berbahasa Indonesia. Angka rupiah memakai titik ribuan, desimal kg memakai koma, tanggal `dd/mm/yyyy`. Semua isian angka mengelompokkan ribuan dengan titik saat diketik, misalnya `1.234.567` atau `1.234,5`.

## 2. Kerangka aplikasi (selalu terlihat)

### 2.1 Sidebar navigasi

- **Identitas**: tulisan BUKU, nama perusahaan, dan keterangan "Kas dan laporan bulanan".
- **Kelompok Buku harian**: Ringkasan, Timbangan, Penjualan TBS, Kas Pusat, Gaji & Panjar.
- **Kelompok Laporan**: Laporan & Ekspor, Tutup Buku.
- **Kelompok Data**: Master Data.
- Item yang sedang dibuka ditandai garis aksen dan warna latar.
- **Tombol mode gelap / mode terang**: mengganti tema tampilan dan menyimpan pilihan ke basis data, sehingga tetap dipakai saat aplikasi dibuka kembali.
- **Catatan penyimpanan**: "Data tersimpan lokal di komputer ini. Cadangan otomatis harian aktif."

### 2.2 Bilah atas (pemilih periode)

- Tombol `‹` dan `›` berpindah satu bulan ke belakang atau ke depan.
- Label bulan terpilih, misalnya "Mei 2026".
- Tombol **Ke <bulan>** muncul bila bulan terpilih bukan bulan bawaan (bulan data terakhir atau bulan berjalan), untuk kembali cepat.
- Pil status periode: **Ditutup** (kuning) bila bulan terpilih sudah ditutup, atau tidak tampil bila masih terbuka.
- Teks "Hari ini dd/mm/yyyy" menunjukkan tanggal hari ini menurut jam komputer.

### 2.3 Notifikasi dan konfirmasi

- Setiap simpan, hapus, atau ekspor yang berhasil menampilkan notifikasi singkat di bawah layar. Kesalahan validasi juga tampil sebagai notifikasi, misalnya "Tanggal harus format dd/mm/yyyy".
- Tindakan hapus dan tutup buku selalu meminta konfirmasi lewat dialog dengan tombol Batal dan tombol aksi (merah untuk hapus).
- Selama penyimpanan, tombol simpan berstatus sibuk dan tidak bisa ditekan dua kali.

### 2.4 Halaman tidak bisa dimuat

Bila basis data gagal dibuka, aplikasi menampilkan pesan kesalahan dan tombol **Coba lagi**.

### 2.5 Isian tanggal dan angka

- **Tanggal**: setiap isian tanggal (transaksi harian, buah kebun, penjualan, kas pusat) berupa kotak teks `dd/mm/yyyy` dengan tombol kalender kecil di sebelah kanannya. Tanggal bisa diketik langsung atau dipilih dari kalender: klik tombol kalender, panel kalender terbuka pada bulan tanggal yang sedang terisi (atau bulan berjalan bila tanggal masih kosong), lalu klik salah satu tanggal. Tombol panah kiri dan kanan memindahkan bulan, dan tombol **Hari ini** memilih tanggal hari ini. Setelah tanggal dipilih, panel tertutup dan kotak tanggal terisi `dd/mm/yyyy`.
- **Angka**: isian angka mengelompokkan ribuan dengan titik secara langsung saat diketik. Contoh: mengetik `1234567` menjadi `1.234.567`. Isian berat, harga, tonase, jam, dan tarif menerima koma sebagai pemisah desimal dan menampilkannya seperti `1.234,5`. Isian rupiah (uang masuk, biaya, jumlah, gaji, saldo awal) hanya menerima angka bulat tanpa koma dan menampilkan `500.000`. Tanda minus di depan tetap diizinkan untuk saldo awal yang negatif. Saat disimpan, titik ribuan dan koma desimal dibaca kembali menjadi angka biasa.

## 3. Ringkasan (dasbor)

Fungsi: melihat posisi kas, penjualan, laba, selisih berat, dan aktivitas bulan terpilih dalam satu layar.

Tombol pintas di judul halaman: **Buku timbangan**, **Catat penjualan**, **Kas pusat**.

### 3.1 Kartu statistik

| Kartu | Isi | Keterangan |
|---|---|---|
| Kas Timbangan | Total saldo akhir semua unit | Saldo awal tiap unit ditambah seluruh uang masuk dikurangi pembelian dan biaya harian bulan itu |
| Kas Pusat | Saldo akhir kas pusat | Saldo awal kas pusat ditambah dana masuk dikurangi pengeluaran |
| Penjualan TBS | Total nilai penjualan bulan itu | Keterangan menampilkan total kg terjual |
| Laba Bersih | Total laba semua lingkup | Keterangan menampilkan margin laba; warna aksen bila negatif |
| Selisih Kg | Kg terjual dikurangi kg masuk | Kg masuk = berat timbangan ditambah tonase buah kebun; diberi warna aksen bila tidak nol |

### 3.2 Laba per lingkup

Tabel semua lingkup penjualan (setiap grup dan setiap unit yang tidak masuk grup) dengan kolom: Lingkup, Kg Keluar, Penjualan, Total Biaya, Laba, Margin. Judul kartu juga menampilkan pil status bulan: "<bulan> ditutup" atau "<bulan> terbuka". Rumus lengkap ada di bagian 6.4.

### 3.3 Aktivitas terbaru

Menggabungkan tiga sumber bulan terpilih: transaksi buku kas timbangan (6 terbaru), penjualan TBS (6 terbaru), dan transaksi kas pusat (6 terbaru). Digabung, diurutkan dari tanggal terbaru, dan ditampilkan maksimal 10 baris. Kolom: Tanggal, Kegiatan, Rincian, Nilai. Nilai kas keluar dan pembelian tampil negatif dengan warna aksen.

### 3.4 Saldo kas unit

Daftar nama unit dan saldo akhirnya bulan ini, dengan baris total di bawah. Bila belum ada unit, tampil ajakan menambah unit di Master Data.

### 3.5 Laba 12 bulan

Grafik batang sederhana laba bersih 12 bulan yang berakhir pada bulan terpilih (termasuk bulan-bulan tanpa data). Batang hijau untuk laba, merah untuk rugi; angka ditampilkan singkat (misalnya `Rp21,7 jt`). Bila semua bulan nol, tampil keadaan kosong.

## 4. Timbangan (buku kas harian unit)

Fungsi: mencatat kas harian setiap unit timbangan, menghitung saldo berjalan, dan mengelola pembelian buah kebun milik unit tersebut.

Tombol halaman: **Ekspor CSV**, **Ekspor PDF**, **Saldo awal**, **Isi transaksi**.

Pemilih **Unit** berupa tab untuk setiap unit aktif/nonaktif di Master Data.

### 4.1 Kartu ringkasan unit

| Kartu | Rumus / isi |
|---|---|
| Saldo Awal | Saldo awal unit pada awal bulan terpilih. Keterangan menyebut sumbernya: saldo awal tersimpan untuk periode ini, berjalan dari titik periode tertentu, atau dihitung dari nol |
| Berat Masuk | Jumlah kg semua transaksi harian bulan ini, ditambah kode dan lokasi unit |
| Pembelian TBS | Jumlah nilai pembelian (kg x harga beli) |
| Biaya Harian | Jumlah semua biaya kategori unit |
| Uang Masuk | Jumlah setoran penjualan TBS unit |
| Saldo Akhir | Saldo awal + uang masuk - seluruh kas keluar harian (pembelian + biaya) |

### 4.2 Tabel buku kas harian

Satu baris untuk setiap tanggal dalam bulan terpilih, berurutan dari tanggal 1 sampai akhir bulan.

Kolom:
- **Tanggal** (`dd/mm/yyyy`).
- **Kolom kategori biaya unit**: hanya kategori yang dipetakan ke unit tersebut di Master Data. Bila suatu kategori pernah dipakai di bulan itu walau sudah dilepas dari unit, kolomnya tetap ditampilkan agar data lama tidak hilang dan ditambahkan di belakang.
- **Berat kg**, **Harga** (Rp/kg).
- **Pembelian**: kg x harga beli, dibulatkan ke rupiah.
- **Biaya**: jumlah semua biaya kategori hari itu.
- **Uang Masuk**: setoran dari penjualan TBS unit.
- **Harian**: Pembelian + Biaya (total kas keluar hari itu).
- **Saldo**: saldo berjalan. Saldo hari ini = saldo hari sebelumnya + Uang Masuk - Harian. Saldo negatif berwarna aksen.
- **Catatan**.
- **Aksi**: tombol **Isi** untuk hari kosong, atau **Ubah** dan **Hapus** untuk hari yang sudah ada transaksi. Saat periode ditutup, kolom aksi berisi tulisan "Terkunci".

Tanggal tanpa transaksi tetap tampil dengan saldo berjalan dan tombol **Isi**, sehingga saldo terlihat untuk setiap hari.

### 4.3 Form transaksi harian (modal "Isi transaksi timbangan" / "Ubah transaksi timbangan")

Aturan: satu unit hanya boleh punya satu transaksi per tanggal. Menyimpan pada tanggal yang sudah ada akan memperbarui transaksi itu.

Isian:
- **Tanggal** (`dd/mm/yyyy`), bawaan hari ini atau hari kosong pertama pada bulan terpilih. Bisa diketik atau dipilih dari kalender (lihat 2.5).
- **Berat TBS (kg)** dan **Harga beli (Rp/kg)**: berat menerima koma desimal, keduanya menampilkan titik ribuan.
- **Uang masuk (Rp)**: setoran penjualan TBS unit, angka bulat dengan titik ribuan.
- **Biaya harian unit**: satu baris angka (rupiah bulat) untuk setiap kategori yang aktif untuk unit tersebut.
- **Catatan** (opsional).

Pratinjau di bawah form: Pembelian TBS, Total biaya, Kas keluar harian.

Rumus:
- Pembelian TBS = bulat(kg x harga beli).
- Total biaya = jumlah semua isian kategori.
- Kas keluar harian = pembelian + total biaya.
- Saldo = saldo berjalan sebelumnya + uang masuk - kas keluar harian.

Validasi:
- Tanggal harus valid.
- Berat, harga, dan uang masuk tidak boleh negatif.
- Nilai biaya tidak boleh negatif.
- Kategori yang diisi harus aktif (terpetakan) untuk unit itu.
- Minimal satu angka harus diisi (berat, uang masuk, atau biaya); transaksi kosong ditolak.
- Periode tanggal transaksi harus terbuka.

Efek hapus: transaksi, rincian biaya, dan jurnalnya dihapus; saldo hari-hari berikutnya otomatis dihitung ulang.

### 4.4 Jurnal otomatis transaksi harian

Untuk setiap transaksi harian, dengan nomor akun:
- Pembelian TBS (bila lebih dari 0): Debit **5101 Pembelian TBS**, Kredit **1101 Kas Timbangan**.
- Setiap biaya kategori: Debit **61xx** sesuai kategori (LODING 6101, BONGKAR 6102, dan seterusnya), Kredit **1101 Kas Timbangan**.
- Uang masuk (bila lebih dari 0): Debit **1101 Kas Timbangan**, Kredit **1201 Piutang Penjualan TBS**.

Tanggal jurnal sama dengan tanggal transaksi dan membawa identitas unit.

## 5. Pembelian buah kebun

Fungsi: mencatat pembelian buah dari kebun/rekanan oleh satu unit, dengan potongan lansir per kg. Berada di bagian bawah halaman Timbangan dan mengikuti unit yang dipilih.

Tombol: **Tambah buah kebun** (nonaktif bila periode ditutup atau belum ada unit).

### 5.1 Form buah kebun

Isian:
- **Tanggal** (`dd/mm/yyyy`), bisa diketik atau dipilih dari kalender.
- **Kebun / rekanan**: pilihan dari rekanan aktif berperan "Kebun"; bila belum ada rekanan berperan kebun, memakai semua rekanan aktif; tersedia pilihan "Tanpa rekanan".
- **Pengumpul / pencatat** (opsional).
- **Tonase (kg)**.
- **Harga (Rp/kg)**.
- **Lansir (Rp/kg)**.
- **Catatan** (opsional).

Rumus:
- Bruto = bulat(tonase x harga).
- Lansir = bulat(tonase x tarif lansir per kg).
- Neto = Bruto - Lansir. Neto adalah biaya yang dibayar unit.

Validasi:
- Tanggal valid; unit ada.
- Rekanan yang dipilih harus ada.
- Tonase harus lebih dari nol.
- Harga dan tarif lansir tidak boleh negatif.
- Periode harus terbuka.

### 5.2 Tabel dan ringkasan

Kolom: Tanggal, Kebun / Rekanan, Pengumpul, Tonase (kg), Harga, Bruto, Lansir/kg, Lansir, Neto, Catatan, Aksi (Ubah, Hapus; atau "Terkunci").

Subjudul kartu merangkum: jumlah transaksi, total tonase, total bruto, total lansir, total neto.

### 5.3 Jurnal dan pengaruhnya terhadap laba

Jurnal per transaksi buah kebun (tanggal transaksi): Debit **5102 Pembelian Buah Kebun** sebesar neto, Kredit **2101 Utang Pembelian Buah Kebun** sebesar neto. Dana dibayar lewat utang, sehingga transaksi ini tidak mengubah saldo kas timbangan. Neto buah kebun menjadi komponen biaya pada laba lingkup, dan tonasenya menambah kg masuk.

## 6. Penjualan TBS

Fungsi: mencatat penjualan TBS per unit atau per grup, memantau penjualan dengan saring lingkup, menghitung laba setiap lingkup, dan mencatat biaya bulanan unit.

Tombol halaman: **Ekspor CSV**, **Ekspor PDF**, **Catat penjualan** (nonaktif bila periode ditutup atau belum ada lingkup yang bisa dijual).

### 6.1 Aturan lingkup penjualan

- Lingkup yang bisa dijual = semua **grup penjualan** ditambah **unit yang tidak tergabung di grup mana pun** (unit tunggal).
- Unit yang sudah berada dalam grup tidak bisa dijual sebagai unit tunggal; penjualannya harus lewat grup agar tidak terhitung dua kali.
- Grup harus berisi minimal satu unit untuk bisa dipakai menjual.
- Grup yang sudah memiliki penjualan tidak bisa dihapus.
- Unit yang sudah memiliki penjualan satuan tidak bisa dimasukkan ke grup sampai penjualan satuan itu dihapus.

### 6.2 Form penjualan

Isian:
- **Unit / grup penjualan**: daftar lingkup yang memenuhi aturan di atas, dengan keterangan "Grup · anggota" atau "Unit tunggal · kode".
- **Tanggal** (`dd/mm/yyyy`), bisa diketik atau dipilih dari kalender (lihat 2.5).
- **Berat TBS (kg)**.
- **Harga jual (Rp/kg)**.
- **Supir**: dari supir aktif, ada pilihan "Tanpa supir".
- **Pembeli (SPB)**: dari rekanan aktif berperan Pembeli, ada pilihan "Tanpa pembeli".
- **Loding ram (asal muat)**: teks bebas, wajib diisi, contoh "KP.BONE, SBR C" atau "KM 6".
- **Catatan** (opsional).

Pratinjau: Jumlah penjualan = bulat(berat x harga).

Validasi:
- Tanggal harus valid dan periode harus terbuka.
- Lingkup wajib dipilih; grup harus berisi unit; unit dalam grup ditolak dengan pesan yang menyebut nama grupnya.
- Supir dan pembeli yang dipilih harus ada di master.
- Berat harus lebih dari nol.
- Harga tidak boleh negatif.
- Loding ram wajib diisi.

### 6.3 Daftar penjualan

Kartu "Penjualan TBS" berisi saringan lingkup (Semua lingkup, atau satu grup/unit) dan tabel:
Tanggal, Lingkup, Supir, Pembeli (SPB), Berat (kg), Harga, Jumlah, Loding Ram, Catatan, Aksi (Ubah, Hapus; atau "Terkunci").

Saringan lingkup memengaruhi daftar penjualan, ringkasan di atasnya, dan hasil ekspor CSV/PDF penjualan. Kartu laba per lingkup selalu menampilkan semua lingkup.

Kartu statistik:
- **Transaksi penjualan**: jumlah baris yang tampil.
- **Berat terjual**: total kg keluar.
- **Nilai penjualan**: total jumlah, dengan keterangan rata-rata rupiah per kg bila ada penjualan.

Jurnal penjualan (tanggal transaksi): Debit **1201 Piutang Penjualan TBS**, Kredit **4101 Penjualan TBS**. Untuk penjualan unit tunggal, jurnal membawa identitas unit; untuk penjualan grup tidak membawa unit karena mencakup beberapa unit sekaligus.

### 6.4 Laba per lingkup

Tabel laba dihitung untuk setiap grup dan setiap unit yang tidak masuk grup. Kolom dan rumusnya:

| Kolom | Rumus |
|---|---|
| Lingkup | Nama grup (dengan keterangan anggota) atau nama unit (keterangan "Unit tunggal") |
| Kg Keluar | Jumlah kg dari penjualan dengan lingkup itu pada bulan terpilih |
| Selisih kg | Kg Keluar - (kg masuk timbangan unit anggota + tonase buah kebun unit anggota); berwarna aksen bila tidak nol |
| Penjualan | Jumlah nilai penjualan lingkup itu (kg x harga jual) |
| Pembelian TBS | Jumlah nilai pembelian pada transaksi harian semua unit anggota |
| Buah Kebun | Jumlah neto buah kebun semua unit anggota |
| Biaya Harian | Jumlah biaya harian semua unit anggota |
| Biaya Bulanan | Jumlah biaya bulanan semua unit anggota pada bulan itu |
| Total Biaya | Pembelian TBS + Buah Kebun + Biaya Harian + Biaya Bulanan |
| Laba | Penjualan - Total Biaya; negatif berwarna aksen |
| Margin | Laba / Penjualan bila penjualan lebih dari 0, selain itu "-" |

Catatan: laba per lingkup tidak mengurangi gaji (gaji masih memo di R1) dan tidak memakai pergerakan kas pusat.

### 6.5 Biaya bulanan unit

Fungsi: mencatat biaya rutin bulanan per unit (misalnya gaji admin, sewa mobil, listrik) yang mengurangi laba unit tanpa mengurangi saldo kas timbangan.

Tombol: **Tambah biaya** (nonaktif bila periode ditutup).

Isian:
- **Unit**.
- **Kategori**: salah satu kategori biaya (masing-masing punya akun 61xx sendiri).
- **Uraian biaya**: nama singkat, contoh "Gaji admin".
- **Jumlah (Rp)**: wajib lebih dari nol.
- **Catatan** (opsional).

Periode biaya mengikuti bulan yang sedang dipilih. Tabel menampilkan Unit, Kategori, Uraian, Catatan, Jumlah, Aksi (Ubah, Hapus; atau "Terkunci"). Subjudul kartu menampilkan jumlah baris dan total.

Jurnal otomatis biaya bulanan: Debit **61xx** sesuai kategori (sebesar jumlah), Kredit **2102 Utang Biaya Operasional**, tanggal jurnal adalah **hari terakhir bulan** periode tersebut. Karena memakai utang, biaya ini tidak mengubah saldo kas timbangan.

## 7. Kas Pusat

Fungsi: mencatat kas perusahaan di luar unit, yaitu dana masuk dengan sumber wajib dan pengeluaran per pos kas, lengkap dengan saldo berjalan dan ringkasan per pos, per sumber, dan per nama.

Tombol halaman: **Ekspor CSV**, **Ekspor PDF**, **Saldo awal**, **Catat transaksi** (nonaktif bila periode ditutup).

### 7.1 Kartu ringkasan

| Kartu | Rumus / isi |
|---|---|
| Saldo Awal | Saldo awal kas pusat pada awal bulan; keterangannya sama seperti pada unit |
| Dana Masuk | Total transaksi jenis masuk, keterangan jumlah sumber dana |
| Pengeluaran | Total transaksi jenis keluar, keterangan jumlah nama pengaju |
| Saldo Akhir | Saldo awal + dana masuk - pengeluaran |

### 7.2 Form transaksi kas pusat

Isian:
- **Jenis transaksi**: tombol **Dana masuk** atau **Pengeluaran**.
- **Tanggal** (`dd/mm/yyyy`), bisa diketik atau dipilih dari kalender (lihat 2.5).
- **Nilai (Rp)**: angka bulat, titik ribuan tampil otomatis saat diketik.
- **Pos kas**: dari pos kas aktif di Master Data.
- **Sumber dana masuk**: hanya muncul untuk dana masuk dan wajib dipilih. Pilihan berasal dari saran bawaan (Setoran Unit, Modal Pemilik, Pinjaman, Lain-lain) ditambah semua sumber yang pernah dipakai di transaksi dana masuk. Bila sumber belum dipilih, modal menampilkan peringatan dan transaksi tidak bisa disimpan.
- **Nama orang / pengirim**.
- **Unit asal (opsional)**: hanya muncul untuk dana masuk, dipakai bila setoran berasal dari unit tertentu.
- **Keterangan**: wajib diisi, contoh "Setoran penjualan KM 6 tahap 1".

Validasi:
- Tanggal valid dan periode terbuka.
- Keterangan tidak boleh kosong.
- Nilai harus lebih dari nol.
- Sumber dana masuk wajib diisi untuk jenis masuk.
- Pos kas wajib ada dan valid.
- Unit sumber (bila dipilih) harus ada.

### 7.3 Buku kas pusat

Kolom tabel mengikuti lembar KAS pada berkas kerja: satu kolom **Debet** untuk dana masuk dan kolom **Kredit** terpisah untuk setiap pos kas. Urutan kolom: Tanggal, Nama, Keterangan, Sumber, Unit, Debet, kolom Kredit untuk setiap pos kas aktif (masing-masing berjudul nama pos: PABRIK GAS, CV. AZKA, KEBUN & EXA, TIMBANGAN, LAIN-LAIN), Saldo, Aksi (Ubah, Hapus; atau "Terkunci").

- **Debet**: berisi nilai transaksi bila jenisnya dana masuk, selain itu "-".
- **Kredit per pos**: berisi nilai transaksi pada kolom pos kas yang dipilih saat pengeluaran, sedangkan kolom pos lain berisi "-". Untuk dana masuk semua kolom kredit berisi "-".
- **Keterangan**: teks keterangan; pada baris dana masuk ditambah baris kecil "Pos dana masuk: `<nama pos>`".
- Bila kolom pos banyak, tabel bisa digeser ke kanan.

Saldo berjalan = saldo awal + dana masuk (Debet) - seluruh pengeluaran (jumlah kolom Kredit), baris per baris. Tambah dan ubah memakai modal yang sama; saat mengubah transaksi lama yang sumbernya tidak lagi ada di daftar saran, sumber itu tetap bisa dipilih.

### 7.4 Ringkasan di bawah tabel

- **Ringkasan per pos kas**: semua pos kas ditampilkan dengan Dana Masuk, Pengeluaran, dan Neto (masuk - keluar).
- **Sumber dana masuk**: total dana masuk dikelompokkan per sumber, diurutkan dari yang terbesar, dengan total keseluruhan di judul.
- **Pengeluaran per nama**: total pengeluaran dikelompokkan per nama, diurutkan dari yang terbesar, dengan total keseluruhan di judul.

### 7.5 Jurnal otomatis kas pusat

- Dana masuk: Debit **1102 Kas Pusat**, Kredit **3201 Dana Masuk Pusat**. Memo berisi "sumber: keterangan" (atau keterangan saja bila tanpa sumber). Jurnal membawa pos kas.
- Pengeluaran: Debit **6901 Biaya Operasional Pusat**, Kredit **1102 Kas Pusat**. Memo berisi keterangan. Jurnal membawa pos kas.

## 8. Gaji & Panjar

Fungsi: rekap gaji bulanan per karyawan dan per kategori: gaji pokok, tunjangan, upah jam kerja, panjar, dan terima bersih.

Tombol halaman: **Ekspor CSV**, **Ekspor PDF**, **Tambah karyawan** (nonaktif bila periode ditutup).

### 8.1 Kartu ringkasan

- **Karyawan**: jumlah baris rekap bulan itu.
- **Total Bruto**: jumlah seluruh bruto.
- **Total Panjar**: jumlah seluruh panjar.
- **Terima Bersih**: total bruto dikurangi total panjar.

### 8.2 Form gaji & panjar

Isian:
- **Ambil dari master karyawan**: pilihan cepat dari daftar karyawan (termasuk keterangan nonaktif). Bila dipilih, nama, jabatan, kategori, gaji pokok, tunjangan, dan upah per jam diisi dari master. Nilai dasar yang lebih dari nol menimpa isian saat ini; nilai nol di master tidak menimpa. Pilihan "Tanpa master karyawan" untuk mengisi manual.
- **Nama karyawan** (wajib).
- **Jabatan**.
- **Kategori gaji** (wajib): saran bawaan TIMBANGAN, SUPIR, SUPIR KEBUN, SUPI AJI, NARI, OPERATOR, ditambah kategori yang pernah dipakai di master karyawan atau rekap gaji.
- **Gaji pokok (Rp)**.
- **Tunjangan (Rp)**.
- **Jam kerja**.
- **Upah per jam (Rp)**.
- **Panjar (Rp)**: potongan panjar yang sudah diambil.
- **Catatan**.

Rumus:
- Bruto = gaji pokok + tunjangan + bulat(jam kerja x upah per jam).
- Terima bersih = Bruto - Panjar.

Validasi: nama dan kategori wajib; nilai gaji tidak boleh negatif; periode harus terbuka.

### 8.3 Tabel

Rekap per karyawan: Nama, Jabatan, Kategori, Gaji Pokok, Tunjangan, Jam, Upah/Jam, Bruto, Panjar, Terima Bersih, Catatan, Aksi (Ubah, Hapus; atau "Terkunci").

Rekap per kategori: Kategori, Orang, Bruto, Panjar, Terima Bersih.

Penting: rekap gaji di R1 bersifat **memo operasional**, belum membentuk jurnal dan tidak mengurangi kas pusat atau kas unit. Data gaji lama menyimpan salinan nama, jabatan, dan kategori, jadi menghapus karyawan dari master tidak merusak rekap yang sudah ada.

## 9. Saldo awal (unit dan kas pusat)

Fungsi: menetapkan titik mulai perhitungan saldo berjalan untuk satu unit atau kas pusat. Tombol **Saldo awal** ada di halaman Timbangan (untuk unit terpilih) dan Kas Pusat.

Isian modal:
- **Mulai periode** (`YYYY-MM`), misalnya `2026-05`.
- **Saldo awal (Rp)**, boleh negatif bila kas minus, misalnya `-7.227.020`. Titik ribuan tampil otomatis saat diketik.

Pratinjau: saldo awal berjalan periode ini, titik saldo awal tersimpan, dan nilai yang akan disimpan.

Aturan perhitungan:
- Sistem mencari saldo awal tersimpan terakhir yang periodenya sama atau lebih awal dari periode target (titik awal).
- Saldo awal pada awal periode target = nilai titik awal + seluruh pergerakan kas dari awal bulan titik itu sampai awal bulan target.
- Bila belum pernah ada saldo awal, perhitungan dimulai dari nol ditambah seluruh pergerakan sebelumnya.
- Menyimpan saldo awal menggantikan seluruh saldo awal sebelumnya untuk unit atau kas pusat yang sama.
- Periode target dan periode saldo awal lama harus terbuka; bila salah satunya ditutup, penyimpanan ditolak.
- Bila periode yang disimpan sama dengan periode yang sedang dibuka, nilai itu menjadi saldo awal eksplisit bulan tersebut. Bila periodenya lebih awal, sistem menghitung saldo berjalan dari titik itu.

Jurnal otomatis saldo awal (tanggal 1 bulan saldo awal):
- Unit: Debit **1101 Kas Timbangan**, Kredit **3101 Saldo Awal**, membawa identitas unit.
- Kas pusat: Debit **1102 Kas Pusat**, Kredit **3101 Saldo Awal**.

## 10. Laporan & Ekspor

Fungsi: mengunduh laporan bulan terpilih sebagai CSV atau PDF, melihat buku besar dan neraca saldo, serta melihat daftar saldo awal tersimpan.

### 10.1 Daftar ekspor

| Laporan | Isi | Pilihan |
|---|---|---|
| Buku kas timbangan | Kas harian satu unit: pembelian, biaya per kategori, uang masuk, saldo berjalan | Pilih unit |
| Penjualan TBS | Daftar penjualan: supir, pembeli, berat, harga, jumlah, loding ram | Pilih lingkup (Semua lingkup, grup, atau unit tunggal) |
| Buku kas pusat | Transaksi kas pusat, ringkasan per pos, sumber dana, pengeluaran per nama | Tidak ada |
| Rekap gaji & panjar | Gaji per karyawan dan rekap per kategori | Tidak ada |
| Laba per unit dan grup | Penjualan, pembelian, buah kebun neto, biaya harian dan bulanan, laba, margin, rincian biaya | Tidak ada |
| Jurnal umum otomatis | Seluruh baris jurnal periode itu | Tidak ada |

Setiap laporan punya tombol **CSV** dan **PDF**. Setelah berhasil, lokasi berkas tampil di kotak "Ekspor terakhir" pada sesi itu, dan notifikasi muncul.

### 10.2 Format berkas dan penamaan

- Folder tujuan: `BUKU_EXPORT_DIR` bila diatur, atau `%USERPROFILE%\Documents\Buku\Ekspor`.
- Nama berkas: `<Jenis>_<periode>[_<rincian>]_<YYYYMMDD-HHMMSS>.<ext>`.
  - Jenis: Timbangan, Penjualan, KasPusat, Gaji, Laba, Jurnal.
  - Rincian: nama unit untuk Timbangan, nama lingkup untuk Penjualan bila dipilih.
  - Contoh: `Timbangan_2026-05_KM-6_20260531-143012.pdf`.
- **CSV**: UTF-8 dengan BOM (agar rapi dibuka Excel), pemisah titik koma, akhir baris CRLF, desimal memakai titik. Laporan kas pusat, gaji, dan laba menambahkan blok ringkasan di bawah tabel utama.
- **PDF**: kertas A4 lanskap, font inti Helvetica, judul laporan, subjudul berisi periode dan cap waktu, kepala kolom bertepi, sel panjang dibungkus otomatis, halaman sambungan bila tabel lebih dari satu halaman, dan footer bertuliskan "Buku - <judul> - dicetak <waktu>" di kiri serta "Halaman N" di kanan.

Isi kolom ekspor utama:
- Timbangan: Tanggal, kategori biaya, Berat (kg), Harga, Jumlah, Uang Masuk, Harian, Saldo, ditambah baris total.
- Penjualan: Tanggal, Lingkup, Supir, Pembeli (SPB), Berat (kg), Harga, Jumlah, Loding Ram, ditambah baris total.
- Kas pusat: Tanggal, Nama, Keterangan, Sumber, Unit, Debet (dana masuk), kolom Kredit untuk setiap pos kas (berisi pengeluaran pada pos itu), Saldo. Di bawah rincian ada baris TOTAL, lalu blok ringkasan per pos kas (Dana Masuk, Pengeluaran, Neto), sumber dana masuk, dan ringkasan total (saldo awal, total dana masuk, total pengeluaran, saldo akhir). Pada CSV, sebelum rincian ada baris SALDO AWAL dengan nilai di kolom Debet dan Saldo, dan baris TOTAL memuat total dana masuk di Debet, total pengeluaran tiap pos di kolom Kredit pos itu, serta saldo akhir di Saldo (angka polos tanpa format ribuan agar mudah dihitung ulang). Pada PDF, kolom Unit digabung ke sel Nama (misalnya `HARIATI (KM 6)`), subjudul memuat saldo awal, Debet, kredit per pos, dan saldo akhir, serta ringkasan per pos kas ditampilkan di bawah tabel.
- Gaji: Nama, Jabatan, Kategori, Gaji Pokok, Tunjangan, Jam Kerja, Tarif/Jam, Bruto, Panjar, Terima Bersih, Keterangan, ditambah rekap per kategori.
- Laba: Lingkup, Unit, Penjualan TBS, Pembelian TBS, Buah Kebun Neto, Biaya Harian, Biaya Bulanan, Total Biaya, Laba, Margin, Berat Keluar, Berat Masuk, Selisih, ditambah rincian biaya harian dan bulanan per lingkup.
- Jurnal: Tanggal, Sumber, Uraian, Kode Akun, Nama Akun, Debit, Kredit, Memo.

### 10.3 Buku besar & neraca saldo

Menampilkan ringkasan jurnal otomatis bulan terpilih:
- Kartu: Entri jurnal (jumlah entri), Total Debit, Total Kredit, Selisih.
- Pil status: **Seimbang** bila total debit sama dengan total kredit, **Tidak seimbang** bila berbeda.
- Tabel per akun: Kode, Nama Akun, Tipe, Debit, Kredit, Saldo. Saldo memakai saldo normal: aset dan beban = debit - kredit; liabilitas, ekuitas, dan pendapatan = kredit - debit.
- Keterangan rentang akun: 11xx kas, 12xx piutang, 21xx utang, 31xx saldo awal, 32xx dana masuk pusat, 41xx penjualan, 51xx pembelian, 61xx kategori biaya, 69xx biaya operasional pusat.
- Bila belum ada jurnal, tampil keadaan kosong yang menjelaskan kapan jurnal terbentuk.

### 10.4 Saldo awal tersimpan

Tabel seluruh saldo awal yang pernah disimpan: Jenis (Unit atau Kas Pusat), Nama, Mulai Periode, Saldo Awal. Dipakai untuk memeriksa titik awal perhitungan tiap unit dan kas pusat.

## 11. Jurnal otomatis: daftar akun dan pola

Jurnal di R1 sengaja disembunyikan dari alur harian: pengguna cukup mengisi buku kas, penjualan, dan biaya; jurnal terbentuk sendiri.

Daftar akun bawaan:

| Kode | Nama | Tipe |
|---|---|---|
| 1101 | Kas Timbangan | Aset |
| 1102 | Kas Pusat | Aset |
| 1201 | Piutang Penjualan TBS | Aset |
| 2101 | Utang Pembelian Buah Kebun | Liabilitas |
| 2102 | Utang Biaya Operasional | Liabilitas |
| 3101 | Saldo Awal | Ekuitas |
| 3201 | Dana Masuk Pusat | Ekuitas |
| 4101 | Penjualan TBS | Pendapatan |
| 5101 | Pembelian TBS | Beban |
| 5102 | Pembelian Buah Kebun | Beban |
| 6901 | Biaya Operasional Pusat | Beban |
| 6101 sampai 6110 | Kategori biaya (LODING, BONGKAR, UANG JALAN, LANSIR, RUMAH & PLN, SEWA MOBIL, BENSIN / BRI LINK, LAIN-LAIN, GAJI ADMIN, BIAYA BULANAN LAIN) | Beban |

Kategori biaya baru mendapat akun 61xx sendiri secara berurutan.

Pola jurnal:

| Sumber | Debit | Kredit | Tanggal |
|---|---|---|---|
| Transaksi harian: pembelian | 5101 | 1101 | Tanggal transaksi |
| Transaksi harian: biaya | 61xx kategori | 1101 | Tanggal transaksi |
| Transaksi harian: uang masuk | 1101 | 1201 | Tanggal transaksi |
| Buah kebun | 5102 (neto) | 2101 (neto) | Tanggal transaksi |
| Penjualan TBS | 1201 | 4101 | Tanggal transaksi |
| Biaya bulanan | 61xx kategori | 2102 | Hari terakhir bulan |
| Kas masuk | 1102 | 3201 | Tanggal transaksi |
| Kas keluar | 6901 | 1102 | Tanggal transaksi |
| Saldo awal unit | 1101 | 3101 | Tanggal 1 bulan saldo awal |
| Saldo awal kas pusat | 1102 | 3101 | Tanggal 1 bulan saldo awal |

Ketentuan teknis:
- Satu sumber transaksi memiliki tepat satu entri jurnal. Saat transaksi diubah, entri lama dihapus lalu ditulis ulang; saat transaksi dihapus, jurnalnya ikut dihapus.
- Jurnal disimpan dalam transaksi basis data yang sama dengan transaksi operasionalnya, jadi keduanya selalu berhasil atau gagal bersama.
- Setiap entri diperiksa seimbang (total debit = total kredit) sebelum disimpan; bila tidak seimbang, penyimpanan dibatalkan.
- Jurnal pendapatan/biaya memakai tanggal transaksi, bukan tanggal pencatatan, sehingga periode jurnal ditentukan oleh tanggal transaksi.

## 12. Tutup Buku

Fungsi: mengunci seluruh pencatatan satu bulan setelah diperiksa, membuka kembali bila ada koreksi, dan mengelola cadangan basis data.

### 12.1 Ringkasan

- **Periode terpilih**: nama bulan dan statusnya (ditutup atau terbuka).
- **Periode ada data**: jumlah bulan yang punya transaksi, biaya, gaji, saldo awal, atau catatan penutupan.
- **Periode ditutup**: jumlah bulan berstatus ditutup.
- **Cadangan tersimpan**: jumlah berkas di folder cadangan (otomatis dan manual).

### 12.2 Menutup dan membuka kembali

Tombol **Tutup buku <bulan>** atau **Buka kembali <bulan>** pada kartu periode terpilih, selalu dengan konfirmasi.

Yang dikunci saat bulan ditutup:
- transaksi harian timbangan (tambah, ubah, hapus),
- pembelian buah kebun,
- penjualan TBS,
- biaya bulanan unit,
- transaksi kas pusat,
- rekap gaji & panjar,
- saldo awal (menyimpan baru atau mengganti saldo awal lama yang periodenya ditutup).

Yang tetap bisa dilakukan: membuka halaman laporan, melihat buku besar, dan mengekspor CSV/PDF. Jurnal otomatis tidak dihapus saat penutupan; bila bulan dibuka kembali dan transaksi diubah, jurnalnya diperbarui.

### 12.3 Daftar periode

Menampilkan semua bulan yang memiliki data atau pernah ditutup, ditambah bulan berjalan, diurutkan dari terbaru. Kolom: Periode, Nama Bulan (dengan penanda "Bulan berjalan"), Status (pil Ditutup atau Terbuka), Aksi: **Lihat** (pindah ke bulan itu lalu membuka Ringkasan), **Tutup buku**, atau **Buka kembali**.

### 12.4 Cadangan dan lokasi data

- Tombol **Cadangkan sekarang** membuat cadangan manual dan menampilkan lokasinya.
- Menampilkan lokasi berkas basis data, folder cadangan beserta jumlah berkas, folder ekspor, dan versi aplikasi serta nama perusahaan.
- **Cadangan harian otomatis**: dibuat sekali per hari kalender saat aplikasi pertama kali mengakses data hari itu, disimpan sebagai `backups\buku-YYYY-MM-DD.db`. Hanya tujuh berkas harian terbaru yang disimpan; berkas lama dihapus otomatis.
- **Cadangan manual**: nama `buku-manual-YYYY-MM-DD-<detik>.db`, tidak ikut rotasi otomatis.
- Cadangan dibuat dengan menyalin seluruh isi basis data secara konsisten (VACUUM INTO), sehingga aman diambil saat data sedang dipakai.
- Lokasi data: `BUKU_DATA_DIR` bila diatur, atau `%APPDATA%\Buku` (`buku.db` dan folder `backups`).

## 13. Master Data

Berisi delapan tab data induk.

### 13.1 Perusahaan

- **Nama perusahaan**: tampil di sidebar dan judul laporan. Wajib diisi.

### 13.2 Unit

Unit adalah tempat timbangan atau kebun yang punya buku kas harian sendiri.

Kolom: Kode, Nama, Lokasi, Urutan, Status (Aktif/Nonaktif), Aksi.
Isian: Kode (unik, contoh KM6), Nama (contoh KM 6), Lokasi/keterangan, Urutan, Status.
Aturan: kode dan nama wajib; kode tidak boleh dipakai dua unit; unit yang sudah dipakai data tidak bisa dihapus dan harus dinonaktifkan; nomor urut baru diisi otomatis dari urutan tertinggi + 1.

Data bawaan: KM6 (KM 6), KPB (KP. BONE), SBC (SAMBERA C), DRD (D. REDAN).

### 13.3 Grup penjualan

Fungsi: menggabungkan beberapa unit sebagai satu lingkup penjualan dan laba.

Kolom: Nama grup, anggota unit, aksi.
Isian: Nama grup (wajib, unik) dan daftar centang unit anggota (minimal satu).
Aturan: satu unit hanya boleh berada di satu grup; unit yang punya penjualan satuan ditolak masuk grup; grup yang sudah punya penjualan tidak bisa dihapus. Data bawaan: "SBR C + KP. BONE" berisi KPB dan SBC.

### 13.4 Pos kas

Pos kas mengelompokkan dana masuk dan pengeluaran di Kas Pusat.
Kolom: Nama pos, Urutan, Status, Aksi.
Isian: Nama pos (wajib, unik), Urutan, Status aktif/nonaktif.
Aturan: pos yang sudah dipakai transaksi tidak bisa dihapus, cukup dinonaktifkan. Hanya pos aktif yang muncul di form kas pusat. Data bawaan: PABRIK GAS, CV. AZKA, KEBUN & EXA, TIMBANGAN, LAIN-LAIN.

### 13.5 Kategori biaya

Fungsi: mengelola kategori biaya harian unit sekaligus pemetaannya ke tiap unit. Setiap kategori memiliki akun beban 61xx sendiri.

Fitur:
- Daftar kategori dengan baris nama dan tombol centang untuk setiap unit. Centang berarti kategori aktif untuk unit itu.
- **Tambah kategori**: nama (otomatis kapital, unik) dan pilihan unit.
- **Ubah nama**: mengganti nama kategori dan nama akunnya; nama unik.
- **Hapus**: hanya untuk kategori yang belum dipakai transaksi harian atau biaya bulanan; pemetaannya di semua unit ikut dihapus.

Aturan pemetaan: kategori yang sudah dipakai data sebuah unit tidak bisa dilepas dari unit itu (ditolak dengan pesan). Kategori yang dilepas dari unit tidak muncul lagi di form transaksi harian ke depan, tetapi data historisnya tetap tampil di tabel kas unit pada bulan terkait.

Data bawaan dan pemetaan: 10 kategori (LODING, BONGKAR, UANG JALAN, LANSIR, RUMAH & PLN, SEWA MOBIL, BENSIN / BRI LINK, LAIN-LAIN, GAJI ADMIN, BIAYA BULANAN LAIN). Pemetaan awal: KM6 memakai LODING, BONGKAR, UANG JALAN, LANSIR, RUMAH & PLN, LAIN-LAIN; KPB memakai LODING, BONGKAR, UANG JALAN, LAIN-LAIN; SBC memakai LODING, BONGKAR, UANG JALAN, LAIN-LAIN; DRD memakai LODING, BONGKAR, SEWA MOBIL, BENSIN / BRI LINK, LAIN-LAIN.

### 13.6 Rekanan

Rekanan bisa berperan sebagai Supplier, Pembeli (SPB), Kebun, atau lebih dari satu peran sekaligus.

Kolom: Nama, peran (pil Supplier, Pembeli, Kebun), Catatan, Status, Aksi.
Isian: Nama (wajib, unik), centang peran (minimal satu), Catatan, Status.
Aturan: rekanan yang sudah dipakai transaksi tidak bisa dihapus, cukup dinonaktifkan.
Pemakaian peran: berperan Kebun muncul di form buah kebun; berperan Pembeli dan aktif muncul di form penjualan.

### 13.7 Supir

Kolom: Nama, Catatan, Status, Aksi.
Isian: Nama (wajib, unik), Catatan, Status.
Aturan: supir yang sudah dipakai data penjualan tidak bisa dihapus, cukup dinonaktifkan. Supir aktif muncul di form penjualan.

### 13.8 Karyawan

Master karyawan untuk pilihan cepat saat mengisi rekap gaji.

Kolom: Nama, Jabatan, Kategori, Gaji Pokok, Tunjangan, Upah/Jam, Urutan, Status, Aksi.
Isian: Nama (wajib), Jabatan, Kategori gaji (dari saran kategori), Gaji pokok, Tunjangan, Upah per jam, Urutan, Status.
Aturan: karyawan boleh dihapus kapan saja; rekap gaji yang pernah tersimpan tetap utuh karena menyimpan salinannya sendiri.

## 14. Alur kerja harian yang disarankan

1. **Sekali di awal**: periksa Master Data (unit, grup, pos kas, kategori dan pemetaannya, rekanan, supir, karyawan).
2. **Awal bulan**: isi **Saldo awal** tiap unit dan Kas Pusat di halaman masing-masing.
3. **Setiap hari**: buka Timbangan per unit, isi transaksi harian (berat, harga, uang masuk, biaya). Tambahkan buah kebun bila ada pembelian dari kebun.
4. **Saat ada penjualan**: buka Penjualan TBS, catat per grup atau unit tunggal dengan loding ram.
5. **Saat ada setoran/pengeluaran perusahaan**: catat di Kas Pusat, selalu dengan sumber untuk dana masuk.
6. **Akhir bulan**: catat biaya bulanan unit, lengkapi rekap Gaji & Panjar, periksa Ringkasan dan Laporan & Ekspor (buku besar harus Seimbang), unduh laporan.
7. **Setelah yakin benar**: buka Tutup Buku, baca konfirmasi, lalu tutup bulan tersebut. Bila ada koreksi, buka kembali.

## 15. Batasan R1 dan rencana berikutnya

Fitur yang belum ada di R1:
- Laporan keuangan formal (laba rugi, neraca, arus kas) dalam format standar; R1 baru menyediakan buku besar dan neraca saldo.
- Buku besar pembantu piutang dan utang (AR/AP) per pelanggan atau pemasok.
- Persediaan.
- Payroll lengkap dengan pajak dan BPJS; gaji R1 masih memo dan belum dijurnal.
- Proyek dan pembangun formulir.
- Login dan multi-pengguna; aplikasi berjalan lokal untuk satu pengguna.
- Impor dari Excel; data awal berasal dari ketentuan bawaan, bukan pembacaan langsung `5 MEI.xlsx`.
