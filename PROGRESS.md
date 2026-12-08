# Progres Kinglight

Diperbarui: 2026-12-08.

## Progres v0.6.0 (dirilis)

Penutupan empat celah manual KK-256A selain bahasa CN/EN: slope fade per kanal (manual 1.2 dan 3.3), tipe merge per kanal patch (manual 4.1), chase terhubung dengan tempo runtime dan wheel (manual 8.3), dan MERGE STEP pada menu Time chase (manual 8.6). Rincian ada di CHANGELOG 0.6.0.

| Pengujian (sesi v0.6.0) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 59 tes lib + 24 tes kontrak native lulus; 0 gagal, termasuk 13 tes baru untuk kurva slope, HTP efektif per kanal, merge step, koneksi chase, tempo, dan validasi storage slope/tipe |
| `npm test` | 35 tes Vitest lulus (2 file tes); 0 gagal |
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| Smoke v0.6.0: Sistem dan Patch | Baris sistem terbaca `Kinglight 0.6.0`, 12/16 fixture terpatch, 0 slot terisi; cycler slope kanal 1 Color berubah LINEAR menjadi EASE IN; cycler tipe kanal 1 Color berubah AUTO menjadi HTP |
| Smoke v0.6.0: Time Chase | Chase step terekam ke slot 1; Time view menampilkan OVERWRITE STEP, MERGE STEP, INSERT STEP, DELETE STEP, CLEAR CHASE; klik MERGE STEP tanpa error; TEMPO + mengubah readout dari 100% menjadi 105% |
| Smoke v0.6.0: Chase Terhubung | Memulai Chase 1 menyalakan CONNECT CHASE (toggle on) dan readout `TEMPO 105% TERHUBUNG`; slider encoder B terbaca `Encoder B TEMPO` rentang 0 sampai 400; tombol slot 1 berborder amber; klik SAVE SPEED mengembalikan tempo ke 100% dan koneksi tetap aktif |
| Smoke v0.6.0: Wipe | WIPE SEMUA DATA mengembalikan nilai slot ke 0 dan penanda terhubung hilang |
| `npm run tauri -- build` v0.6.0 | Installer NSIS `Kinglight_0.6.0_x64-setup.exe` 2.299.410 byte; SHA-256 `d7b8ff9f427836baf4eaf6bfbab22876cb55d8bc0810b614c467ac51ff0a3dd2` |
| Portable ZIP v0.6.0 | `Kinglight_0.6.0_x64-portable.zip` 2.600.826 byte; SHA-256 `1bee0c6a9409fa5cc2d8f8ce9e594042b0c2813f499509ceebaac598325f9734` |
| GitHub Release v0.6.0 | Dipublikasikan `2026-12-08T07:23:55Z` dari commit `92da2cd41b85f39610370eccf1804315d0ce4622`; tag `v0.6.0` menunjuk commit sumber; ukuran kedua aset cocok dengan snapshot |
| Tes portal | 40 tes `node --test` lulus; 0 gagal |

Batas v0.6.0: pilihan bahasa CN/EN (manual 9.2) tetap belum tersedia; Art-Net hanya teruji ke receiver loopback; node fisik belum teruji; installer tidak ditandatangani.

## Progres v0.5.1 (dirilis)

Audit bug dan keamanan menyeluruh terhadap v0.5.0 pada sesi ini (skill `autonomous-red-teamer`, `production-ready-hardener`, `zero-tech-debt-auditor`, `app-analyzer-optimizer`, plus subagent quality-guardian yang laporannya diverifikasi ulang di kode). Tidak ada fitur baru; rincian temuan ada di CHANGELOG 0.5.1. Temuan paling berdampak: show file dengan ID profil bawaan tetapi definisi kanal terpotong dapat melewati validasi, engine memakai footprint profil bawaan, lalu indexing shape panic (build release memakai `panic = "abort"`, sehingga proses mati dan pekerjaan belum tersimpan hilang); jalur stop Art-Net dapat menyisakan socket yang terus mengirim frame setelah UI berhenti; pelepasan flash selalu mengosongkan level slot.

| Pengujian (sesi v0.5.1) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 46 tes lib + 24 tes kontrak native lulus; 0 gagal, termasuk tes regresi flash restore, toggle atomik, penolakan patch overflow, penolakan profil terpotong pada storage, dan stop Art-Net |
| `npm test` | 32 tes Vitest lulus; 0 gagal |
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| Smoke v0.5.1: Sistem dan Record | Baris sistem terbaca `Kinglight 0.5.1`; scene terekam ke slot 1 dari programmer |
| Smoke v0.5.1: Playback dan Flash | Klik slot 1 menyalakan playback dengan readout 255; flash ditahan dari posisi ON dan setelah dilepas readout tetap 255; klik singkat mematikan ke 0; flash dari idle membaca 255 saat ditahan dan kembali 0 saat dilepas |
| Smoke v0.5.1: Show Manager | Save `smoke051` berhasil; delete dengan konfirmasi dua langkah menampilkan umpan balik "Show deleted" dan entri hilang dari daftar tanpa refresh manual |
| Smoke v0.5.1: Wipe | WIPE SEMUA DATA meminta klik kedua `YAKIN? KLIK LAGI UNTUK MENGHAPUS`; sesudahnya Setup terbaca 12/16 fixture terpatch, 0 slot terisi, Page 5 |
| `npm run tauri -- build` v0.5.1 | Installer NSIS `Kinglight_0.5.1_x64-setup.exe` 2.283.661 byte; SHA-256 `6b46d54643d995d57bec251736860a9104ab969049af4dd33f9571e7576c235f` |
| Portable ZIP v0.5.1 | `Kinglight_0.5.1_x64-portable.zip` 2.578.717 byte; SHA-256 `e1d2f16e04a6fc9559e6ae90c1250f62b5b93c93ce2d4d52434b02f60cebe8a5` |
| GitHub Release v0.5.1 | Dipublikasikan `2026-12-08T05:53:23Z` dari commit `c7e59421285d071a55bb8a165099430855866ad6`; tag `v0.5.1` menunjuk commit sumber; ukuran kedua aset cocok dengan snapshot |
| Tes portal | 40 tes `node --test` lulus; 0 gagal |

Batas v0.5.1: target Art-Net hanya jaringan lokal pada port 6454 (IP publik ditolak); pilihan bahasa CN/EN (manual 9.2) belum tersedia; Art-Net hanya teruji ke receiver loopback; node fisik belum teruji; installer tidak ditandatangani.

## Progres v0.5.0 (dirilis)

Penutupan celah manual KK-256A pada sesi ini: shape yang bermain saat scene direkam (manual 7.2) atau step chase direkam (manual 8.1) tersimpan bersama slot tersebut; Playback Parameter per slot (manual 6.5) mengatur SIZE dan SPEED menjadi Static atau Timed untuk setiap shape tersimpan; tombol slot playback mendukung flash press-and-hold (tahan untuk flash sesaat, klik pendek untuk toggle playback); OFF fixture terpilih dan OFF channel tersedia pada mode fixture (manual 5.3) dan pemilihan range unit memakai shift-click (manual 5.1); perekaman ke slot terisi meminta pilihan MERGE atau REPLACE; Time view menampilkan SPEED + CROSSFADE chase (manual 8.4) dengan total HTP/LTP dalam ms yang dibagi menjadi wait dan fade menurut persen fade (FF = 100% fade, wait 0); Setup menampilkan informasi sistem, patch memakai pemilih unit dan alamat mulai DMX manual dengan validasi tabrakan alamat, pilihan jumlah page 5/6, serta wipe playback saja atau wipe semua data dengan konfirmasi dua langkah; Show Manager dapat menghapus show dan meminta konfirmasi sebelum menimpa nama yang sudah ada; menekan tombol atau fader slot playback kosong tidak lagi memulai playback; akumulator encoder REP pada resolusi Fine/Ultra diperbaiki.

| Pengujian (sesi v0.5.0) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 36 tes lib + 24 tes kontrak native lulus; 0 gagal |
| `npm test` | 32 tes Vitest lulus (2 file tes); 0 gagal |
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| Smoke v0.5.0: Setup dan Patch | Baris sistem terbaca `Kinglight 0.5.0`; alamat manual 200 ditolak dengan `INVALID_PATCH: bertabrakan dengan unit 11 pada 191-209`; alamat 230 berhasil mem-patch unit 13 pada rentang 230-248 dan jumlah terpatch menjadi 13/16 |
| Smoke v0.5.0: Record dan Playback Parameter | Scene terekam ke slot 1; perekaman kedua ke slot terisi membuka pilihan MERGE/REPLACE dan REPLACE selesai; setelah PLAY SHAPE dan record ulang, blok Playback Parameter slot 1 menampilkan shape tersimpan dan toggle SIZE TIMED berubah menjadi SIZE STATIC, SPEED TIMED berubah menjadi SPEED STATIC |
| Smoke v0.5.0: Flash | Pada mode playback, tombol slot 01 ditahan lewat mouse_event OS: nilai fader 01 menjadi 255 dan beam panggung menyala; setelah mouse dilepas fader kembali 0 dan playback tidak latch |
| Smoke v0.5.0: Time scene | HW diisi 500 dan HF diisi 250 lalu SAVE SCENE TIME; menutup dan membuka lagi Time view tetap menampilkan 500/250 dari engine |
| Smoke v0.5.0: Time chase | Chase dibuat pada slot 6 lewat REKAM CHASE STEP; SPEED HTP TOTAL diisi 2000 dan XFADE HTP 50 lalu disimpan; HW/HF global terbaca 1000/1000 setelah reopen, membuktikan pembagian total menurut persen fade |
| Smoke v0.5.0: Wipe | WIPE SEMUA DATA meminta klik kedua `YAKIN? KLIK LAGI UNTUK MENGHAPUS`; setelah wipe, Setup terbaca 12/16 fixture terpatch, 0 slot terisi, Page 5 |
| `npm run tauri -- build` v0.5.0 | Installer NSIS `Kinglight_0.5.0_x64-setup.exe` 2.276.321 byte; SHA-256 `58041f59a95e0ad6a99d7fc66b30d82fae6a230124b35757f7c2c777e99c7d5f` |
| Portable ZIP v0.5.0 | `Kinglight_0.5.0_x64-portable.zip` 2.570.603 byte; SHA-256 `93f484746eaccee2e65ad73857ae9711a5239bfe31f00988ccbf091d9817d5f0` |
| GitHub Release v0.5.0 | Dipublikasikan `2026-12-08T05:16:36Z` dari commit `42b9407ec0fe35a786034963828b73286318684c`; tag `v0.5.0` menunjuk commit sumber; ukuran kedua aset cocok dengan snapshot |
| Tes portal | 39 tes `node --test` lulus; 0 gagal |

Batas v0.5.0: pilihan bahasa CN/EN (manual 9.2) belum tersedia dan sengaja tidak ditampilkan sebagian. Enumerasi antarmuka jaringan Art-Net belum tersedia, target tetap teks bebas. Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## Progres v0.4.1 (dirilis)

Perbaikan panel konsol dari laporan pemilik: panel tidak dapat digeser turun melewati dasar layar pada mode penuh sehingga preview selalu tertutup. Clamp posisi kini menyisakan strip gagang 64px di layar sebagai batas bawah, dan grip resize di tepi bawah panel mengatur tinggi panel (minimum 240px) lewat seret atau tombol panah; klik ganda pada masing-masing gagang mengembalikan posisi/tinggi bawaan.

| Pengujian (sesi v0.4.1) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 31 tes lib + 23 tes kontrak native lulus; 0 gagal |
| `npm test` | 32 tes Vitest lulus (2 file tes); 0 gagal |
| `npx tsc --noEmit` dan `npm run build` | Lulus tanpa error tipe |
| Smoke v0.4.1 | Gagang panel di (376,278) berpindah ke (376,471) lewat 8x Shift+Bawah dan berhenti di (376,879) saat clamp strip bawah; klik ganda mengembalikan ke (376,278). Grip resize di (376,864) naik ke (376,791) lewat 3x Shift+Atas dan kembali ke (376,864) lewat klik ganda |
| `npm run tauri -- build` v0.4.1 | Installer NSIS `Kinglight_0.4.1_x64-setup.exe` 2.249.758 byte; SHA-256 `d49f082a0a4f763e0bc0a547ade1ceb0046fb9ac5a81ea40b26bce3401b2b0b8` |
| Portable ZIP v0.4.1 | `Kinglight_0.4.1_x64-portable.zip` 2.535.280 byte; SHA-256 `e7a7c6bf73dd9f8d3e3c81aa76b50d023d4e3fb9a24210e28205b8c60a1a2b9e` |
| GitHub Release v0.4.1 | Dipublikasikan `2026-12-08T04:33:51Z` dari commit `2285ab5203b90355d56da8cf91358f48d9abee28`; tag `v0.4.1` menunjuk commit sumber |
| Tes portal | 39 tes `node --test` lulus; 0 gagal |

Batas v0.4.1 sama dengan v0.4.0: Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## Progres v0.4.0 (dirilis)

Perubahan engine dan UI pada sesi ini: chase sampai 100 step per slot (record dari programmer, overwrite, insert, include, delete per step), mesin waktu scene HW/HF/LW/LF dengan mode 0 sampai 3 mengikuti manual KK-256A, waktu chase global dan per step dengan Link ON/OFF, opsi loop/stop pada step akhir dan skip waktu pertama, menu Time sebagai editor waktu slot terpilih, serta panel konsol yang dapat diseret pada gagang tepi atas, dipindahkan dengan tombol panah, dan dikembalikan dengan klik ganda.

| Pengujian (sesi v0.4.0) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 31 tes lib + 23 tes kontrak native lulus; 0 gagal |
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| `npm test` | 31 tes Vitest lulus (2 file tes); 0 gagal |
| `npm run build` | TypeScript dan Vite production build lulus |
| `npm run tauri -- build` v0.4.0 | Installer NSIS `Kinglight_0.4.0_x64-setup.exe` 2.248.628 byte; SHA-256 `030ee9000cea574627a0df4eebc4ac8a82568b7e105d88f617409b5c36904f3c` |
| Portable ZIP v0.4.0 | `Kinglight_0.4.0_x64-portable.zip` 2.534.108 byte; SHA-256 `730d2e1e1469b6559e3556decd55240fa26a79358599651157c2eee5c6e17b42`; berisi `kinglight.exe` |
| Smoke v0.4.0 | Proses hidup dengan judul `Kinglight` pada ukuran klien 1440x810; mode konsol penuh tampil; gagang panel terdeteksi pada (960,319) dan berpindah 72px lewat 3x Shift+Atas, kembali ke posisi awal lewat klik ganda; screenshot portal 1440x810 diambil dari biner ini |
| GitHub Release v0.4.0 | Dipublikasikan `2026-12-07T21:13:04Z` dari commit `d0adc12cee5af55d47d8068cd81cceb3238595ef`; tag `v0.4.0` menunjuk commit sumber |
| Tes portal | 39 tes `node --test` lulus; 0 gagal |

Batas v0.4.0: setup/backup USB perangkat keras dan playback parameter shape (static/timed) belum tersedia (rencana v0.5.0). Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Installer tidak ditandatangani.

## Progres v0.3.1 (dirilis)

Perubahan engine dan UI pada sesi ini: profil fixture bawaan (MH19 19CH, PAR 8CH, Generic 16CH, Generic 32CH), patch per fixture dengan validasi rentang 1..256 tanpa tumpang tindih, engine nilai per kanal dengan resolusi HTP/LTP, record by channel dan by fixture, merge/replace slot, sampai 10 shape paralel dengan fase independen, flash slot, pageCount 5 atau 6, dan format show schema v2 dengan migrasi otomatis dari schema v1.

| Pengujian (sesi v0.3.0) | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 26 tes lib + 22 tes kontrak native lulus; 0 gagal |
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| `npm test` | 30 tes Vitest lulus (2 file tes); 0 gagal |
| `npm run build` | TypeScript dan Vite production build lulus |
| `npm run tauri -- build` v0.3.1 | Installer NSIS `Kinglight_0.3.1_x64-setup.exe` 2.209.817 byte; SHA-256 `735d9317428f16a4d9827f2e3f056a33d824c0df87fd24e44042a7665f7665f7` |
| Portable ZIP v0.3.1 | `Kinglight_0.3.1_x64-portable.zip` 2.486.213 byte; SHA-256 `51e86c6ac3b2852002296245f50f9c75d8ed0c5eecacd5514c1164198749c152`; berisi `kinglight.exe` |
| Smoke v0.3.1 | Proses hidup dengan judul `Kinglight`; mode konsol penuh tampil dan screenshot portal 1440x810 diambil dari biner ini |
| GitHub Release v0.3.1 | Dipublikasikan `2026-12-07T20:31:37Z` dari commit `043c54f005313eeb2379aca559b556f2ad8c4c78`; aset diunduh ulang dan cocok ukuran serta SHA-256 |
| Tes portal | 39 tes `node --test` lulus; 0 gagal |

Batas v0.3.1: chase dan fade time belum tersedia (rencana v0.4.0). Art-Net hanya teruji ke receiver loopback; node fisik belum teruji. Build v0.3.0 tidak ditimpa; v0.3.1 adalah rilis perbaikan yang dipakai portal.

## Progres pasca-v0.2.0 (commit d1f7fd9)

Status: penyempurnaan frontend dan panggung 3D pada commit `d1f7fd95721ff8fe53acd658404d1aaea0ca42c8` (`d1f7fd9`) terverifikasi lulus pemeriksaan tipe, unit test, build frontend, tes Cargo, dan audit anti-slop strict. Tag `v0.2.0` serta artefak installer NSIS dan portable ZIP yang dipublikasikan tetap menunjuk commit build `90cccb6` (`90cccb67b3dc3504926fbb1c2b6673c0af0b3b46`). URL portal unduhan diperbarui ke `https://zzdree.my.id/kinglight/`.

Perubahan utama pada commit `d1f7fd9`:
1. Preview panggung Three.js: dual-cone beam shader (`core` dan `outer`), emitter tip dan lens aditif, clip lantai `STAGE_FLOOR_Y`, proyeksi floor spot elips (`projectBeamFloorSpot`), menu preset kamera `Depan`/`Samping`/`Atas` (`CAMERA_PRESETS`), dan kontrol jeda render.
2. Konsol, display, dan encoder: label tombol fader fixture menampilkan alamat DMX 3 digit, display home menampilkan tabel 8 kanal DMX unit terpilih, encoder deck memisahkan pelat nilai ringkas (`encoderPlateValue`) serta rotasi pasangan encoder (`nextEncoderPair`), dan label menu shape memakai spasi.
3. Pintasan keyboard: `F2` (toggle compact), `F11` (layar penuh), dan `Escape` (kembali satu langkah pada tampilan display atau menutup menu kamera).

| Pengujian (commit d1f7fd9 + pembaruan dokumen) | Hasil teramati |
|---|---|
| `npx tsc --noEmit` | Lulus tanpa error tipe |
| `npm test` | 30 tes Vitest lulus (2 file tes: `helpers.test.ts`, `stage.test.ts`); 0 gagal |
| `npm run build` | TypeScript dan Vite production build lulus |
| `cargo test --manifest-path src-tauri/Cargo.toml` | 34 tes Cargo lulus (16 tes library + 18 tes kontrak native); 0 gagal |
| Anti-slop strict | 0 error, 0 warning |

## Bukti remake v0.2.0

Status: rilis v0.2.0 diterbitkan dari commit `90cccb67b3dc3504926fbb1c2b6673c0af0b3b46`. Kedua repo tersinkron ke tiga remote. GitHub Pages live dan metadata serta hash aset terverifikasi.

| Pengujian | Hasil teramati |
|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | 16 tes library dan 18 tes kontrak native lulus; 0 gagal |
| `npm test` | 21 tes frontend lulus; 0 gagal |
| `npm run build` | TypeScript dan Vite lulus; Vite memperingatkan bundle JavaScript setelah minifikasi melebihi 500 kB |
| `npm run tauri build` | `kinglight.exe` dan installer NSIS Windows x64 v0.2.0 berhasil dibuat |
| Portable ZIP | Memuat satu `kinglight.exe`; executable dijalankan langsung dari arsip yang diekstrak |
| Smoke native | 19 pemeriksaan lulus: output awal disarmed, 12 fixture putih, fader, encoder, record/copy/move/include, show round-trip, shape, dan blackout |
| Smoke UI native | 5 pemeriksaan lulus: compact awal, 16 fader dan master, posisi encoder Normal/Fine/Ultra, Shape Parameter, serta Play/Stop tanpa mengaktifkan output |
| Art-Net loopback | 11 paket ArtDmx, masing-masing 530 byte; sequence 1..11 berurutan, Port-Address 1, output disarmed sesudah Stop Output dan tidak ada paket lanjutan |
| Portal | 27 tes lulus; render lokal 320, 375, 768, 1024, 1440, 1920 px tanpa overflow; screenshot 1440x810 dimuat dan fallback tersembunyi; console error 0 |
| Preview | Fan pada startup diukur dan dipersempit terhadap frame awal video; screenshot aplikasi aktual tersedia di portal |
| GitHub Release | `https://github.com/zzdevxx/kinglight/releases/tag/v0.2.0`, dipublikasikan `2026-11-26T06:18:17Z`, tag menunjuk commit build |
| Installer NSIS | 2.126.488 byte; SHA-256 `8166f838dcf283ba17e36a034dca5fc1f45a62582d2eb2f52a30e32b5a9e88eb` |
| Portable ZIP | 2.382.842 byte; SHA-256 `3f18c8e324bf919b50443f11110c3c59663efcc4ed44cdec05115c64c7a7f357` |
| Sinkronisasi | HEAD kedua repo sama di GitLab, Codeberg, dan GitHub; tag `v0.2.0` menunjuk commit build |
| Portal live | Verifier lulus sembilan pemeriksaan; browser menampilkan v0.2.0, dua unduhan, screenshot asli, dan tanpa error console |

Batas bukti: Art-Net hanya diuji ke receiver lokal, bukan node fisik. Installer belum dipasang pada sesi ini karena terdapat instalasi uji v0.1.0 terdaftar. Installer tidak ditandatangani. Tidak ada kredensial atau output ke fixture fisik yang digunakan.

## Riwayat implementasi remake

Status: implementasi dan pengujian lokal selesai. Pemilik meminta tampilan mengikuti video, termasuk mode compact sebagai tampilan awal. Desain dashboard rilis awal diganti dengan konsol biru di atas panggung hitam. Portal memakai screenshot aplikasi yang benar-benar dijalankan.

Koreksi yang ditemukan saat review: pemetaan fader harus relatif terhadap fixture pilihan, nilai encoder tidak boleh dikalikan dua kali, pergantian resolusi tidak boleh membuat mask programmer, dan input repeat harus mengubah satuan display ke nilai internal. Menu, warna tombol dan susunan strip ditinjau terhadap frame video.

Tes kalibrasi panggung: lima tes lulus. Generator metadata diuji dengan dua artefak fixture dalam direktori sementara; ukuran dan SHA-256 keduanya cocok. Build ulang, unduhan aset rilis, dan verifikasi portal live selesai.

## Riwayat rilis awal

| Tahap | Status | Bukti |
|---|---|---|
| P0 riset dan dokumen | selesai | PRD, BLUEPRINT, ERD, desain, roadmap, kontrak engine, analisis video, sumber |
| P0 repo tiga platform | selesai | commit `b6754ad` identik di GitLab, Codeberg, GitHub |
| P1 keputusan stack | selesai | Tauri 2 + Rust + React 19 + Three.js, portal HTML/CSS/JS statis |
| P1 toolchain | selesai | Rust 1.100, MSVC Build Tools 17.14, NSIS 3.13 |
| P1 build installer | selesai | `Kinglight_0.1.0_x64-setup.exe`; aset rilis final tercantum di bagian rilis awal |

## Temuan dan perbaikan

| Temuan | Bukti | Perbaikan |
|---|---|---|
| Aplikasi crash saat start, ke-1 | exit code `-1073740791`, log: `thread 'main' panicked at src/artnet.rs:140:9: there is no reactor running` | `tokio::spawn` diganti `tauri::async_runtime::spawn` di `src-tauri/src/artnet.rs` |
| Aplikasi crash saat start, ke-2 | exit code `-1073740791`, log: `thread 'main' panicked at src/lib.rs:72:9: there is no reactor running` | `tokio::spawn` diganti `tauri::async_runtime::spawn` untuk loop engine di `src-tauri/src/lib.rs` |
| Build frontend gagal | `TS7026` karena `@types/react` tidak terpasang | `@types/react` dan `@types/react-dom` ditambahkan |
| DMX monitor menutupi panel output | uji klik: input target tidak bisa menerima teks, snapshot area output | tinggi workspace dibatasi, `dmx-grid` memakai `height: 100%`, `output-dock` diberi z-index dan latar |
| Show manager tertutup footer output | uji klik tombol Save tidak mencapai elemen | `app-shell` diubah dari grid menjadi flex column, header/notice/footer `flex: 0`, workspace `flex: 1` dengan `min-height: 0` |
| Baris Saved shows terpotong | panel show tidak bisa di-scroll | `.show-panel` diberi `overflow-y: auto` |

## Bukti pengujian rilis awal v0.1.0

| Pengujian | Hasil |
|---|---|
| `cargo test` setelah perbaikan runtime | 16 lulus, 0 gagal |
| `npm test` | 8 lulus, 0 gagal |
| `npm run build` | lulus, bundle 792,97 kB (211,46 kB gzip) |
| anti-slop strict | 0 error, 0 warning |
| Instalasi NSIS silent ke folder uji | `kinglight.exe` dan `uninstall.exe` hadir |
| Start aplikasi | proses tetap hidup, jendela `Kinglight` responsive |
| UI | preview panggung, 16 unit, 6 page, grup, encoder, shape, output bar, DMX monitor, show manager |
| Arm + Play ke loopback | Armed, Playing, 2.389 frame terkirim, sequence berubah |
| Verifikasi paket UDP 60 detik | 1.121 paket, 530 byte, Port-Address 0, sequence 1..255, ProtVer 14, 0 error |
| Blackout | status berubah, intensity kanal 1 tiap fixture nol, pan/tilt dan warna ditahan |
| Stop Output | status Disarmed, tidak ada paket dalam 4 detik berikutnya |
| Save show | berkas `smoke.kinglight` 19.731 byte, `schemaVersion: 1`, 16 fixture, 6 page |
| Load show | notifikasi "Show loaded." muncul setelah memilih `smoke` dan menekan Load |
| Panel show dapat di-scroll | baris Saved shows dan tombol Load terjangkau setelah scroll |

## Tahap rilis v0.2.0

| Tahap | Status |
|---|---|
| Tes ulang Rust, frontend dan portal | lulus |
| Commit source, lalu build dan smoke dari commit yang sama | lulus, commit `90cccb6` |
| Unggah dan ukur installer serta ZIP portable di GitHub Release | lulus, unduhan ulang cocok ukuran dan hash |
| Buat metadata portal dari aset yang diunduh dan diverifikasi | lulus lokal, snapshot `v0.2.0` |
| Commit metadata producer dan portal, sinkronkan tiga remote, verifikasi GitHub Pages | selesai |

## Hasil publikasi

1. Snapshot producer menunjuk source commit build `90cccb6`; snapshot portal berasal dari aset yang diunduh ulang.
2. Tes portal lulus 27 pemeriksaan. Browser lokal dan live memverifikasi layout, screenshot, CTA, tombol salin hash, dan console.
3. Sinkronisasi menyamakan HEAD kedua repo pada `origin`, `codeberg`, dan `github`. Tag `v0.2.0` tersedia di ketiganya dan menunjuk commit build.
4. GitHub Pages menampilkan v0.2.0. Skrip verifikasi live mengonfirmasi halaman, schema, ukuran, dan SHA-256 kedua aset.

## Rilis awal dan web

| Item | Nilai terverifikasi |
|---|---|
| Tag rilis | `v0.1.0`, commit `304b762310f534c542c8c91bc6518481c8148af6` |
| Installer | `Kinglight_0.1.0_x64-setup.exe`, 2.102.443 byte |
| SHA-256 | `fcf8ec0aa03411d803a56d255671368bd84d162b251dcc0a1308790e5ffb4525` |
| GitHub Release | `https://github.com/zzdevxx/kinglight/releases/tag/v0.1.0` |
| Portal live | `https://zzdree.my.id/kinglight/` |
| Hash Unduhan | installer yang diunduh ulang dari GitHub Release memiliki SHA-256 sama dengan lokal dan portal |
| Sinkronisasi | HEAD lokal sama dengan `origin`, `codeberg`, `github` untuk kedua repo |

## Aturan progres

Tahap tidak ditandai selesai sebelum perintah verifikasi benar-benar dijalankan dan hasilnya dicatat di sini. Tidak ada klaim performa tanpa pengukuran.
