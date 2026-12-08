# Changelog Kinglight

## 0.6.0

Rilis ini menutup empat celah manual KK-256A yang tersisa selain bahasa CN/EN: slope fade per kanal, tipe merge per kanal patch, chase terhubung dengan tempo, dan merge step pada menu Time chase.

### Ditambahkan

- Slope fade per kanal (manual 1.2 dan 3.3): LINEAR, EASE IN, EASE OUT, dan SMOOTH. Kurva diterapkan ke progres fade kanal pada scene dan chase playback. Slope diatur dari editor TIPE DAN SLOPE KANAL pada menu Patch Fixture.
- Tipe merge per kanal patch (manual 4.1): AUTO mengikuti profil, HTP, dan LTP per kanal. Override tipe hanya berlaku untuk keluarga merge dan fade; blackout dan master tetap mengikuti jenis kanal semantik. Nilai tersimpan di show file dan divalidasi pada rentang tipe 0 sampai 2 dan slope 0 sampai 3.
- Chase terhubung (manual 8.3): chase yang dijalankan otomatis terhubung ke kontrol. Tempo chase pada rentang 10% sampai 400% bersifat runtime dan dapat diatur dari tombol TEMPO - dan TEMPO + pada menu Time atau dari encoder B pada pasangan SIZE/BPM. Klik tombol slot chase yang sedang berjalan tetapi belum terhubung kini menghubungkannya ke kontrol. Tombol SAVE SPEED membakar tempo saat ini ke waktu global chase dan mengembalikan tempo ke 100%.
- Merge step pada menu Time chase (manual 8.6): tombol MERGE STEP menggabungkan programmer saat ini ke step terpilih tanpa menghapus nilai step pada kanal yang tidak ada di programmer.

### Batas v0.6.0

- Pilihan bahasa CN/EN (manual 9.2) tetap belum tersedia.
- Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## 0.5.1

Rilis perbaikan dari audit celah bug dan keamanan menyeluruh terhadap engine Rust, output Art-Net, antarmuka desktop, dan portal pada v0.5.0. Dua temuan berasal dari audit statis independen (subagent quality-guardian) dan diverifikasi ulang di kode sebelum perbaikan.

### Diperbaiki

- Patch dengan alamat DMX mulai besar tidak lagi lolos validasi karena overflow u16. Alamat di luar 1..256 kini ditolak sebelum perhitungan rentang dilakukan.
- Flash playback kini mengembalikan level fader slot sebelumnya saat tombol dilepas. Sebelumnya pelepasan flash selalu mengosongkan level dan mematikan playback yang sedang berjalan pada slot itu.
- Klik singkat tombol slot playback kini memakai toggle atomik di engine. Sebelumnya toggle membaca level dari frame terakhir yang dapat tertinggal dari perintah flash, sehingga hasil klik cepat bergantung pada waktu tiba frame.
- Flash yang ditahan bersamaan pada beberapa slot (multi-touch) kini dilacak per slot dan perintah flash per slot dijalankan berurutan. Sebelumnya satu referensi flash global dapat membuat slot pertama tertinggal menyala.
- Penghapusan show yang berhasil kini menampilkan umpan balik dan memperbarui daftar show. Sebelumnya jalur sukses tidak pernah tercapai karena command penghapusan mengembalikan void.
- Konfirmasi timpa show pada Show Manager kini dibandingkan tanpa membedakan huruf besar dan kecil, mengikuti sifat filesystem Windows.
- Navigasi setelah Record, Record Chase Step, operasi slot, dan pilihan Merge/Replace kini menunggu hasil command. Kegagalan tidak lagi berpindah ke tampilan home seolah berhasil.
- Perintah encoder (pan/tilt dan parameter shape) kini diserialkan di frontend agar perintah absolut shape tidak tertukar urutannya oleh invoke yang tiba tidak berurutan.
- Tombol blackout memakai toggle atomik di engine, sehingga klik cepat dua kali tidak lagi mengirim nilai absolut yang sama dua kali.
- `shape_play` tanpa shape terpilih yang valid kini mengembalikan error dan menampilkan pemberitahuan, bukan diam-diam tidak berbuat apa pun.
- Label shape untuk nama di luar daftar kini memeriksa kepemilikan kunci sendiri, sehingga nama seperti "toString" tidak lagi dianggap label bawaan.

### Keamanan

- Show file dengan profil yang memakai ID profil bawaan tetapi definisi kanal berbeda kini ditolak saat validasi. Sebelumnya show semacam itu lolos validasi, engine memakai footprint profil bawaan, lalu indexing shape dapat panic dan pada build release berubah menjadi abort proses. Akses shape dan langkah chase juga diberi pengaman indeks tambahan sebagai pertahanan kedua.
- Fixture tanpa profil wajib tidak memiliki nilai kanal, shape aktif wajib memiliki minimal satu target, dan parameter shape hasil clamp validator kini diterapkan ke dokumen saat show dimuat.
- Penyimpanan show memakai nama file temporer unik per proses dengan `create_new`, dan pembacaan show dibatasi 10 MiB selama proses baca, bukan hanya pemeriksaan metadata awal.
- Stop output Art-Net kini selalu membersihkan socket walaupun pengiriman stop frame gagal, dan loop pengiriman periodik memeriksa status armed sebelum mengirim frame. Sebelumnya socket yang tertinggal dapat terus mengirim frame pertunjukan setelah UI menunjukkan output berhenti.
- Target Art-Net kini hanya menerima alamat loopback, jaringan privat, link-local, multicast, atau broadcast pada port 6454, dan resolusi DNS dilakukan di luar kunci status output.
- `load_show` memeriksa ulang status armed tepat sebelum show diterapkan, menutup jendela waktu antara pemeriksaan awal dan penggantian engine.
- Aplikasi desktop kini memakai Content Security Policy yang membatasi script, style, gambar, font, koneksi, dan frame ke sumber aplikasi sendiri. Sebelumnya CSP nonaktif total.
- Portal kini mengikat nama artefak, tag rilis, URL aset, dan SHA-256 satu sama lain (URL aset wajib berakhiran `.exe` atau `.zip` dan cocok dengan tag serta nama berkas; `releaseUrl` dan `notesUrl` wajib menunjuk tag yang sama). Hasil merge payload worker divalidasi ulang per artefak dan dikunci ke snapshot repo untuk tag yang sama, jumlah artefak dibatasi 16, ukuran body respons dibatasi 2.000.000 karakter, dan halaman portal memakai meta CSP.

### Batas v0.5.1

- Pembatasan target Art-Net pada rilis ini hanya menerima jaringan lokal dan port 6454. Target berupa alamat IP publik kini ditolak dengan pesan konfigurasi tidak valid.
- Pilihan bahasa CN/EN (manual 9.2) tetap belum tersedia.
- Pemilihan NIC Art-Net tetap berupa teks hostname/IP yang di-resolve engine.
- Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## 0.5.0

Rilis ini menutup selisih fungsi terhadap manual KK-256A hasil audit tombol per tombol. Semua tombol pada panel kini terhubung ke engine yang bekerja.

### Ditambahkan

- Shape kini tersimpan di dalam scene dan chase step (manual 7.2 dan 8.1). Shape yang sedang berjalan saat record ikut direkam ke slot; saat playback, shape slot berjalan mengikuti level dan fade slot. Pada chase, shape per step berjalan selama step aktif dan fase berlanjut bila shape yang sama berlanjut ke step berikutnya.
- Playback Parameters per shape di slot (manual 6.5): SIZE dan SPEED masing-masing dapat diatur STATIC (langsung ukuran/kecepatan penuh) atau TIMED (mengikuti fade slot) dari blok Playback Parameter pada menu Shape Parameter.
- Flash playback (manual: Flash Scene). Tahan tombol unit atau tombol label fader pada slot scene untuk flash momenter; klik singkat tetap toggle playback seperti sebelumnya.
- Menu Off pada mode Fixture (manual 5.3): tombol DELETE/OFF kini membuka Off di mode fixture untuk membatalkan edit programmer per fixture terpilih atau per channel.
- Pilihan Merge/Replace saat me-record ke slot scene yang sudah terisi (manual 7.5), bukan lagi penimpaan diam-diam.
- Pengaturan jumlah page playback 5/6 di menu Setup, Wipe Playback dan Wipe Semua Data dengan konfirmasi dua klik (manual 9.4), serta informasi sistem pada menu Setup (manual 9.5).
- Kontrol Speed total dan Crossfade HTP/LTP pada menu Time chase (manual 8.4): persen fade 100% berarti FF (wait 0). Nilai tersimpan ke waktu chase yang sama.
- Hapus show tersimpan dan konfirmasi timpa saat save dengan nama yang sudah ada pada Show Manager.

### Diubah

- Menu Patch kini memiliki pemilih unit 1-16 dan input alamat DMX mulai manual (1-256); alamat kosong memakai alamat bebas pertama. Kegagalan memuat profil kini ditampilkan dengan tombol coba lagi, bukan daftar kosong diam-diam.
- Tombol ENTER kini berperilaku benar per tampilan: commit waktu pada menu Time, play/stop shape pada daftar shape, kategori shape mengikuti shape terpilih, dan pesan panduan pada tampilan record/patch/off. Sebelumnya ENTER pada menu Time membuang draft waktu tanpa menyimpan.
- Input HW/HF/LW/LF kini commit saat Enter atau kehilangan fokus, bukan hanya lewat tombol SAVE.
- Memilih kategori shape tidak lagi me-reset parameter shape yang sedang berjalan.
- Encoder Repeat kini mengikuti resolusi: mode Fine dan Ultra membutuhkan akumulasi tick sebelum nilai berubah satu langkah, sama seperti parameter lain.
- Shift+klik tombol unit di mode fixture memilih rentang fixture dari klik terakhir (manual 5.1).
- Tombol playback pada slot kosong tidak lagi menaikkan level; fader playback pada slot kosong diabaikan dan engine menolak level > 0 untuk slot yang belum direkam.
- Tombol Stop pada panel Art-Net dilabeli Stop Playback dengan keterangan efeknya, agar tidak tertukar dengan Stop Output.

### Batas v0.5.0

- Pilihan bahasa CN/EN perangkat keras (manual 9.2) belum tersedia; antarmuka simulator tetap dalam Bahasa Indonesia.
- Kecepatan chase lewat wheel pada chase yang terhubung (manual 8.3-8.4) dicakup lewat kontrol Speed + Crossfade numerik di menu Time yang nilainya tersimpan permanen; tidak ada mode wheel khusus chase.
- Pemilihan NIC Art-Net tetap berupa teks hostname/IP yang di-resolve engine; tidak ada enumerasi adapter jaringan.
- Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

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
