# Changelog Kinglight

## 0.4.1

### Diperbaiki

- Panel konsol kini dapat digeser turun sampai hanya strip gagang 64px yang tersisa di layar, sehingga panggung preview dapat dibuka penuh tanpa panel menutupi bagian bawah layar. Sebelumnya clamp posisi membatasi panel tetap sepenuhnya di dalam viewport; pada mode penuh panel tidak bisa digeser turun sama sekali.
- Panel konsol mendapat grip resize di tepi bawah: seret ke atas atau bawah, atau fokuskan grip lalu pakai tombol panah atas/bawah (Shift untuk langkah besar). Tinggi minimum 240px, klik ganda mengembalikan tinggi bawaan.

## 0.4.0

### Ditambahkan

- Chase sampai 100 step per slot playback. Step direkam dari programmer, dapat ditulis ulang (overwrite), disisipkan (insert), di-include dari programmer, dan dihapus per step. Slot yang berisi step menjadi chase; slot kosong kembali menjadi scene saat chase dihapus.
- Mesin waktu scene mengikuti manual KK-256A: fase HW (HTP wait), HF (HTP fade), LW (LTP wait), dan LF (LTP fade) dalam milidetik, dengan mode 0 sampai 3. Mode 0 mengikuti fader playback; mode 1 fade HTP dan LTP menurut waktu; mode 2 dan 3 menerapkan waktu hanya pada HTP dan LTP mengikuti fader dengan data awal berbeda.
- Waktu chase global dan per step (simple/complex step). Link ON menjalankan step otomatis menurut waktu; Link OFF menahan step sampai tombol slot chase atau NEXT STEP ditekan. Opsi loop/stop pada step akhir dan skip waktu pertama (0 sampai 2) mengikuti manual.
- Panel konsol kini dapat diseret pada gagang di tepi atas panel, dipindahkan dengan tombol panah saat gagang terfokus, dan dikembalikan ke posisi bawaan dengan klik ganda. Posisi hasil seret dibatasi di dalam viewport.

### Diubah

- Menu Time pada display kini mengedit waktu slot terpilih (scene atau chase) dan bukan lagi BPM shape. BPM shape tetap diatur dari kartu parameter pada menu Shape Parameter.
- Format show tetap schema v2; slot chase, step, dan waktu disimpan sebagai field ekstensi opsional sehingga showfile v0.3.1 tetap dapat dimuat.

### Batas v0.4.0

- Setup/backup USB perangkat keras dan playback parameter shape (static/timed) belum tersedia; keduanya dijadwalkan pada v0.5.0.
- Art-Net baru teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## 0.3.1

### Diperbaiki

- Build v0.3.0 gagal dibuka karena konfigurasi Tauri membuat window `main` otomatis sebelum setup hook membuat window dengan label yang sama. Konfigurasi kini memakai `"create": false` agar window hanya dibuat satu kali di setup hook.
- Ikon aplikasi diganti ke identitas KL biru putih yang selaras dengan portal.

Catatan rilis: aset v0.3.0 tidak ditimpa mengikuti kontrak rilis. Perbaikan diterbitkan sebagai v0.3.1 dengan engine yang sama seperti v0.3.0.

## 0.3.0

### Ditambahkan

- Profil fixture dan patch: empat profil bawaan (Moving Head 19CH mengikuti urutan header video `Color`/`Shutter`/`Dimmer`, LED PAR 8CH, Generic 16CH, Generic 32CH) dengan validasi alamat 1..256 dan penolakan rentang bertabrakan. Fixture tanpa patch tidak mengeluarkan DMX. Menu Setup kini berisi Patch Fixture.
- Engine kanal generik berbasis jenis kanal (dimmer, pan/tilt coarse+fine, RGB, gobo, prism, zoom, focus, dan lain-lain) dengan resolusi HTP untuk kanal intensitas dan LTP untuk kanal lain, programmer absolut per kanal, dan master yang hanya mengukur kanal intensitas.
- Mode record by channel (hanya kanal tersentuh programmer yang disimpan) dan by fixture (seluruh kanal fixture yang berubah), plus aksi merge dan replace untuk slot yang sudah terisi.
- Sampai 10 shape dapat berjalan bersamaan dengan target dan fase independen. Menu Shape Parameter kini berisi tombol Shape Lain untuk memilih, memutar, menghentikan, menghapus, dan menambah shape.
- Aksi flash per slot playback.
- Jumlah page playback dapat dipilih 5 (80 playback mengikuti manual KK-256A) atau 6 (96 playback mengikuti video acuan). Show baru memakai 5 page.

### Diubah

- Format show naik ke schema v2. Showfile v1 (schema 1) dimuat melalui migrasi otomatis ke profil 19CH; page keenam pada show lama dipertahankan. Showfile v2 ditulis saat save.
- Display utama menampilkan tabel kanal dinamis sesuai footprint profil dengan dua kolom adres, nama, nilai 3 digit, dan penanda kanal hasil edit programmer.
- Tombol fader fixture menampilkan alamat DMX kanun dari patch aktif dan menyala untuk kanal yang sedang diedit programmer. Atribut bank 17-32 kini absolut (`ch17`..`ch32`).

### Batas v0.3.0

- Chase 100 step dan mesin waktu fade (HW/HF/LW/LF/Link, mode scene 0-3) belum tersedia; keduanya dijadwalkan pada v0.4.0. Menu Time saat ini hanya mengatur BPM shape.
- Playback parameter shape (static/timed) dan backup/restore USB belum tersedia.
- Art-Net baru teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## Unreleased (Pasca-v0.2.0)

Catatan: Biner dan tag rilis `v0.2.0` tetap berada pada commit `90cccb6`. Perubahan di bawah berasal dari commit `d1f7fd9` pada branch `main` sebelum rilis biner berikutnya.

### Diubah

- Preview panggung Three.js menggunakan dual-cone beam shader (inti dan selubung luar) dengan emitter tip dan emitter lens aditif, clip lantai, serta proyeksi floor spot elips (`projectBeamFloorSpot`) saat beam mengarah ke bawah.
- Kontrol kamera panggung menambahkan menu `Tampilan` dengan preset `Depan`, `Samping`, dan `Atas`, serta tombol jeda render.
- Panel konsol, display, dan encoder deck diperhalus: tombol fader fixture menampilkan alamat DMX 3 digit saat unit dipilih, tabel 8 kanal DMX tersedia pada tampilan utama display, tombol pasangan encoder berputar (`PAN/TILT`, `SIZE/BPM`, `REP/SPR`) dengan readout pelat encoder terpisah, dan label menu shape memakai spasi (`Circle 2 Arah`, `Figure 8`, `Pan Swing`, `Tilt Swing`).

### Ditambahkan

- Pintasan keyboard konsol: `F2` untuk toggle mode compact, `F11` untuk layar penuh, dan `Escape` untuk kembali satu langkah di menu display atau menutup menu tampilan panggung.

## 0.2.0 - 2026-11-26

### Diubah

- Aplikasi membuka konsol compact di atas panggung hitam. Panel penuh menampilkan master dan 16 fader sejajar dengan display di kanan.
- Menu shape mengikuti alur bertingkat; parameter tampil dengan satuan konsol.
- Pengaturan show, Art-Net, dan monitor DMX dibuka saat diperlukan.
- Portal unduhan memakai tampilan baru dan membaca metadata artefak installer serta portable.

### Ditambahkan

- Cue menyimpan nilai logis setiap fixture, termasuk saat dicopy, dipindahkan, dimuat, dan dimainkan kembali.
- Kategori shape Dimmer, RGB, dan Color dengan parameter kategori masing-masing.
- Arsip portable Windows x64 yang berisi executable simulator.

### Diperbaiki

- Fan beam preview dipersempit untuk mendekati komposisi frame awal video.
- Tombol resolusi encoder ditempatkan di antara encoder A dan B.
- Nilai BPM pecahan terlihat pada resolusi Fine dan Ultra.
- Repeat spasial tidak mengubah laju BPM shape.

Batas pengujian: Art-Net diuji ke receiver UDP loopback. Node lighting fisik dan penandatanganan kode belum diuji.

## 0.1.0 - 2026-11-26

### Ditambahkan

- Aplikasi desktop Tauri, engine Rust, panel React dan preview Three.js.
- Output ArtDmx native, blackout, master dan showfile lokal.
- Installer Windows, portal unduhan statis dan metadata rilis terukur.
- Dokumen acuan, kontrak IPC dan pengujian loopback.
