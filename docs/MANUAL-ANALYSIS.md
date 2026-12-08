# Analisa Manual KK-256 terhadap Kinglight

Manual adalah acuan semantik utama software ini. Dokumen ini memetakan setiap bab manual ke status implementasi per rilis v0.5.0, dengan bukti berupa file kode, tes, atau smoke UI. Status yang dipakai: Terimplementasi, Sebagian, Belum, Tidak relevan untuk simulator, dan Perluasan (melebihi manual).

## Sumber manual

- File lokal: `docs/manual/KK-256.pdf` (folder referensi lokal, masuk `.gitignore` bersama `KK-256-manual.txt` hasil scrape; PDF vendor bukan aset distribusi repo publik).
- Unduhan langsung: https://www.roccer.net/wp-content/uploads/2023/06/KK-256.pdf
- Isi: Manual Ver 1.0, Firmware 1.1, 23 halaman. Metadata PDF: dibuat 2019-01-09 dengan WPS, dimodifikasi 2023-06-13 pada unggahan distributor.
- SHA-256 berkas: `4f28b5bf84144ab1a55c30dcafa4889d51d1b22bca3a840d05c6ddf7cabc3119` (ukuran 1.760.693 byte). Hash ini sama dengan berkas yang dipakai audit v0.5.0 di sesi sebelumnya.
- Scrape: teks diekstrak ulang dari salinan di folder project dengan pypdf menjadi `docs/manual/KK-256-manual.txt` (34.941 byte). Situs manuals.plus tidak dipakai sebagai sumber karena isinya salinan scrape dari PDF yang sama.
- Batas provenance: sampul dan isi manual menyebut KK-256, bukan eksplisit KK-256A. Halaman produk KK-256A di distributor yang sama dicatat sebagai sumber M2 pada `SOURCES.md`. Perbedaan perilaku firmware revisi A terhadap manual ini belum terverifikasi dari spesimen hardware.

Catatan inkonsistensi manual: tabel spesifikasi 1.2 menyebut "Shapes for each Scene 2", sedangkan 6.1 menyebut sampai 10 shape dapat berjalan simultan. Kinglight menyimpan shape per slot tanpa membatasi dua per scene (merge-union saat record), mengikuti perilaku 6.1 dan 7.2.

## Peta bab manual ke implementasi

| Bab | Fungsi manual | Status | Bukti dan catatan |
|---|---|---|---|
| 1.1 | Kontrol 12 fixture simultan; 16 chase dan 10 shape built-in dapat output simultan; fader untuk output chase dan intensitas dimmer | Terimplementasi | Show bawaan mem-patch 12 MH19 berurutan dari alamat 1 (16 unit tersedia, 12 terpatch). Engine menjalankan banyak playback dan sampai 10 shape paralel. |
| 1.2 | Spesifikasi: 256 kanal DMX, maks 32 kanal per fixture, 80 playback, 100 total step chase, flash scene, blackout realtime, X/Y dan chase speed lewat wheel, USB FAT32 | Sebagian | Batas 32 kanal per fixture divalidasi profil (`profile.rs`, Generic 32CH tersedia). Blackout, flash, encoder X/Y terimplementasi. Chase speed lewat wheel pada chase terhubung belum ada (lihat 8.3). USB adalah perangkat keras; padanannya adalah save/load show file. |
| 1.2, 3.3 | Modifikasi slope kanal | Belum | Tidak ada istilah slope/gamma di `src`. Nilai kanal adalah nilai DMX langsung 0-255. |
| 2 | Instalasi fisik dan keselamatan perangkat keras | Tidak relevan | Simulator tidak memiliki perangkat keras. |
| 3.2 | Layout panel: Playback Page, Fixture, Channel Page, fader ganda fungsi, Blackout berkedip bila aktif atau master tidak full, wheels, tombol menu | Terimplementasi | Mode Fixture/Playback, bank kanal 1-16/17-32, page 1-6, master dan 16 fader, blackout, dua encoder dengan pasangan yang dapat diganti, dan menu konteks mengikuti layout ini. |
| 3.3 | Glossary HTP/LTP, fade in/out, record by fixture/channel | Terimplementasi | Engine memakai resolusi HTP/LTP per kanal; kedua mode record tersedia di view Record. |
| 4.1 | Patch fixture: atur jumlah kanal dengan Wheel B, muat referensi, ubah tipe kanal di menu patch, pilih fixture, Enter untuk simpan | Sebagian | Patch memakai pemilih unit, daftar profil, alamat mulai otomatis atau manual, dan validasi tabrakan rentang. Tipe kanal (HTP/LTP) mengikuti definisi profil dan belum dapat diubah per kanal di UI patch. |
| 4.2 | Melihat patching dari tombol unit | Terimplementasi | View fixture menampilkan alamat DMX dan jumlah kanal fixture terpilih (mis. `Adr DMX 001`, `DMX 001-019 (19CH)`). |
| 5.1 | Pilih fixture: individual, range dengan tahan tombol pertama lalu tekan tombol terakhir; tekan lagi untuk deselect; mengubah kanal me-reset pilihan | Terimplementasi | Klik unit memilih/membatalkan pilihan; shift-click memilih range. Perubahan nilai tidak me-reset seleksi secara paksa, perbedaan kecil yang disengaja agar tidak mengganggu pengoperasian mouse. |
| 5.2 | Ubah nilai kanal fixture terpilih lewat fader; pan/tilt lewat wheel bila ter-assign; softkey A untuk locate | Terimplementasi | Fader kanal pada mode Fixture, encoder pair SIZE/SPEED dan REP/SPR, tombol LOC untuk locate. |
| 5.3 | OFF: A membatalkan semua data fixture terpilih, B membatalkan satu kanal yang ditekan (tombol kanal teredit berkedip) | Terimplementasi | DELETE/OFF pada mode Fixture membuka menu OFF SELECTED FIXTURE, OFF CHANNEL dengan grid 1-32, dan BATALKAN SEMUA EDIT FIXTURE TERPILIH. Terverifikasi smoke v0.5.0. |
| 6.1 | Shape diterapkan ke fixture terpilih; sampai 10 simultan; shape berbasis nilai fixture saat ini; edit lewat Edit Shapes; shape sama pada dua grup tampil dua kali dan dapat diatur sendiri-sendiri; hapus shape | Terimplementasi | Shape Menu 1-6, PLAY SHAPE, daftar SHAPE LAIN dengan play/stop/del per shape. Shape baru selalu dibuat dari parameter saat ini sehingga dua grup dapat memakai shape sendiri. |
| 6.2 | Parameter shape: Size (0 = pause), Speed (0 = pause), Repeat dalam derajat, Spread, Direction `<-`, `->`, `<-->`, `-><-` | Terimplementasi | Kartu SIZE/SPEED/REP/SPR dengan encoder A/B, pilihan INTERLEAVE NONE/EVEN/ODD, dan empat arah. |
| 6.3 | Edit shape yang sedang berjalan; shape di dalam scene tidak dapat diedit dari sini | Terimplementasi | Daftar shape aktif hanya mengatur shape programmer; Playback Parameter adalah jalur terpisah khusus shape tersimpan. |
| 6.4 | Hapus shape lewat Delete/Off lalu Enter | Terimplementasi | Tombol DEL per shape pada daftar shape aktif dan menu 5. DELETE / OFF SHAPE. |
| 6.5 | Playback Parameters: per playback, tentukan SIZE dan SPEED shape tersimpan menjadi Static (langsung penuh) atau Timed (ikut fade) | Terimplementasi | Blok PLAYBACK PARAMETER / SLOT menampilkan shape tersimpan per slot dengan toggle SIZE STATIC/TIMED dan SPEED STATIC/TIMED. Terverifikasi smoke v0.5.0 termasuk perubahan nilai di UI dan engine. |
| 7.1 | Programmer menampung semua perubahan; Record menyimpan isi programmer; Record by Fixture vs by Channel; Clear sebelum dan sesudah memprogram; nilai programmer menimpa playback; Locate tidak mengisi programmer | Terimplementasi | Programmer engine terpisah dari output playback dan menimpa output saat aktif. Kedua mode record tersedia. CLEAR mengosongkan programmer. |
| 7.2 | Shape ikut tersimpan dalam scene; shape `User` relatif terhadap posisi fixture saat scene dipanggil bila nilai dasar tidak ada di programmer | Terimplementasi | `StoredSlotShape` hanya menyimpan kind, parameter, target fixture, dan flag static; tanpa posisi absolut. Saat playback, base shape diambil dari nilai fixture terkini sehingga perilakunya relatif seperti manual. |
| 7.3 | HTP untuk dimmer, LTP untuk selainnya; fixture tanpa intensitas memakai kanal gobo sebagai HTP; LTP tidak ikut fade kecuali diset | Terimplementasi | Tipe HTP berasal dari atribut intensitas profil, dengan aturan fallback gobo HTP bila profil tidak punya dimmer (tes `gobo_is_htp_only_when_profile_has_no_dimmer`). Fade scene menerapkan envelope HTP dan LTP terpisah. |
| 7.4 | Playback scene dengan fader atau tombol; banyak scene sekaligus; HTP mengikuti fader, LTP langsung jalan | Terimplementasi | Toggle tombol dan fader playback; beberapa slot dapat aktif bersamaan; mode 0 scene mengikuti posisi fader. |
| 7.5 | Edit scene: nyalakan scene, ubah programmer, Record, lalu Merge Scene atau Replace Scene; shape lama terhapus bila dipilih shape baru (setelah peringatan) | Terimplementasi | Record ke scene terisi membuka dialog A. MERGE SCENE / B. REPLACE SCENE. Merge menggabungkan mask programmer ke scene; shape live ikut digabung sesuai pilihan. |
| 7.6 | Include: muat data scene kembali ke programmer untuk membuat scene baru | Terimplementasi | COPY INCLUDE dengan pilihan INCLUDE lalu pilih slot; include chase step juga tersedia dari Time view. |
| 7.7 | Copy scene ke tombol kosong lewat Copy/Include | Terimplementasi | Operasi COPY memilih slot asal lalu slot tujuan pada `console_action` engine. |
| 7.8 | Delete scene: Delete pada Scene Page, tekan tombol unit dua kali | Terimplementasi | Operasi delete pada `console_action` menghapus slot playback terpilih. |
| 7.9 | Time scene: HW, HF, LW, LF per scene; Mode 0 mengikuti fader, Mode 1 fade HTP+LTP, Mode 2 HTP fade dan LTP awal dari data sebelum fader, Mode 3 sama dengan Mode 2 tetapi LTP awal 0; kanal LTP instant mengabaikan waktu LTP | Terimplementasi | Time view slot scene menyimpan keempat nilai dan mode 0-3 pada engine. Smoke v0.5.0: HW 500 dan HF 250 persisten setelah reopen. Perbedaan UI: simpan memakai tombol SAVE SCENE TIME, bukan Enter dua kali seperti perangkat keras. |
| 8.1 | Program chase sampai 100 step: Record lalu Record Chase, pilih unit, siapkan step (manual atau Include), Enter menyimpan step, Clear dan ulangi; shape dapat direkam per step dan berlanjut antarstep bila signature sama | Terimplementasi | REKAM CHASE STEP memilih slot chase lalu menyimpan programmer sebagai step berikutnya. Fase shape per step diteruskan bila signature shape tidak berubah. Batas 100 step divalidasi engine. |
| 8.2 | Jalan chase dengan fader atau tombol; dua chase atau lebih simultan; HTP chase diatur fader, LTP mengikuti waktu fade | Terimplementasi | Beberapa chase dapat berjalan bersamaan; level fader memengaruhi kanal HTP, envelope waktu mengatur LTP. |
| 8.3 | Chase yang berjalan otomatis terhubung ke kontrol playback; menekan unit chase lain mengganti koneksi; wheel mengatur speed chase terhubung | Belum | Tidak ada status koneksi chase di UI/engine. Fungsi speed ditutup oleh input numerik SPEED + CROSSFADE pada Time view (8.4), tetapi modus wheel langsung saat chase berjalan belum tersedia. |
| 8.4 | Speed: interval antarstep di dalam waktu global. Crossfade: rasio wait terhadap fade untuk HTP dan LTP, FF berarti seluruh waktu adalah fade dan wait 0, nilai 70 berarti 70% waktu adalah fade | Terimplementasi | Section SPEED + CROSSFADE (MANUAL 8.4) dengan total HTP/LTP dalam ms dan persen fade, tombol SAVE SPEED + XFADE (FF=100%). Smoke v0.5.0: total 2000 ms pada 50% menghasilkan HW 1000 dan HF 1000. |
| 8.5 | Tambah step chase di akhir dengan urutan Record Chase yang sama | Terimplementasi | Setiap perekaman REKAM CHASE STEP berikutnya menambah step baru di akhir chase. INSERT STEP menyisipkan step dari programmer sebelum step terpilih dan menggeser step sesudahnya. |
| 8.6 | Re-edit chase: pilih step dengan Up/Down, include step ke programmer, edit, lalu Merge/Overwrite/Insert; delete step; copy step; tambah shape | Sebagian | Time view chase menyediakan INCLUDE STEP, OVERWRITE STEP, INSERT STEP, DELETE STEP, NEXT STEP untuk advance manual, dan CLEAR CHASE. Copy step dilakukan dengan include step lalu menyimpannya sebagai step baru. Pilihan Merge untuk step belum ada; yang tersedia adalah Overwrite dan Insert. |
| 8.7 | Delete chase sama dengan delete scene | Terimplementasi | Operasi delete slot yang sama menghapus chase beserta step dan opsinya. |
| 8.8 | Waktu global chase HW/HF/LW/LF; Link ON menjalankan step otomatis, Link OFF berhenti di step dan menunggu penekanan tombol unit | Terimplementasi | Scope GLOBAL pada Time view dengan empat nilai waktu dan toggle LINK ON/OFF. Link OFF memakai status waiting dan tombol unit memajukan step (tes `chase_link_off_waits_for_manual_advance`). |
| 8.9 | Waktu terpisah per step (complex step) vs waktu global (simple step); modifikasi apa pun menjadikan step complex; page 2 opsi B mengembalikan ke simple | Terimplementasi | Scope PER STEP dengan SAVE STEP TIME dan tombol SIMPLE / GLOBAL yang mengirim `null` untuk menghapus timing step. |
| 8.10 | Advanced options: SaveSpeed, Loop/Stop pada step akhir, Skip first wait / skip first all / wait and fade for all | Terimplementasi | Toggle LINK, LOOP/STOP FINAL, dan SKIP1 0/1/2. Nilai 1 melewati wait (maks HW dan LW), nilai 2 melewati seluruh waktu step pertama, nilai 0 menjalankan wait dan fade penuh. |
| 9.1 | Setup Patch mengacu ke bab 4 | Sebagian | Lihat 4.1. |
| 9.2 | Pilihan bahasa operasi Chinese dan English | Belum | Sengaja ditunda dari v0.5.0 dan tidak ditampilkan sebagai toggle palsu. Antarmuka saat ini berbahasa Indonesia/Inggris campuran dan belum dapat diganti penuh. |
| 9.3 | Data Backup dan Loading: beri nama dengan wheel, Enter untuk backup, pilih data lalu Enter untuk loading | Terimplementasi | Show Manager menyimpan dan memuat show berdasarkan nama berkas, dapat menghapus show, dan meminta konfirmasi sebelum menimpa nama yang sama. Pengetikan nama memakai keyboard biasa, bukan wheel. |
| 9.4 | Wipe seluruh data controller atau hanya data playback | Terimplementasi | WIPE PLAYBACK SAJA dan WIPE SEMUA DATA dengan konfirmasi dua langkah. Smoke v0.5.0: wipe semua mengembalikan 12/16 terpatch, 0 slot terisi, 5 page. |
| 9.5 | System Information menampilkan informasi versi saat ini | Terimplementasi | Baris SISTEM pada Setup menampilkan versi, jumlah fixture terpatch, slot terisi, jumlah shape, dan page aktif. |
| 10 | Update firmware dari U-Disk USB saat perangkat menyala | Tidak relevan | Simulator diperbarui lewat installer dan portable ZIP, bukan firmware perangkat. |

## Perluasan di luar manual

- 6 page (96 playback) sebagai alternatif dari spesifikasi 5 page (80 playback). Page 5 tetap bawaan.
- Operasi MOVE slot, yang tidak ada di manual teks ini, ditambahkan sesuai perilaku konsol pada video acuan.
- Output Art-Net loopback dan DMX monitor adalah jalur output simulator dan tidak diatur manual perangkat keras KK-256.

## Celah yang diakui

1. Bahasa CN/EN (9.2) belum tersedia.
2. Modifikasi slope kanal (1.2 dan glossary 3.3) belum ada.
3. Koneksi chase ke kontrol untuk pengaturan speed langsung dengan wheel saat chase berjalan (8.3) belum ada; input numerik 8.4 menutup fungsi simpan speed.
4. Edit tipe kanal per kanal di menu Patch (langkah 5 pada 4.1) belum ada; tipe mengikuti profil fixture.
5. Merge step chase (8.6) belum ada; tersedia Overwrite dan Insert.

Urutan pengerjaan celah berikutnya mengikuti prioritas pemilik, bukan urutan bab manual. Klaim fitur di README dan catatan rilis tidak boleh melampaui status pada tabel ini.
