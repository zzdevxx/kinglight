# Handoff Kinglight

Diperbarui 2026-12-08. Rilis `v0.2.0` (biner installer NSIS, arsip portable ZIP, dan tag `v0.2.0`) tetap berada pada commit `90cccb6`. Branch `main` menerima penyempurnaan pasca-v0.2.0 pada commit `d1f7fd9` dan engine v0.3.0 pada commit `93c5b64`. Build v0.3.0 yang terbit pertama gagal dibuka karena window `main` dibuat ganda. Perbaikan diterbitkan sebagai `v0.3.1` dari commit sumber `043c54f005313eeb2379aca559b556f2ad8c4c78` dengan tag `v0.3.1` di ketiga remote. Aset dan tag v0.3.0 tidak ditimpa mengikuti kontrak rilis. Rilis `v0.4.0` diterbitkan dari commit `d0adc12cee5af55d47d8068cd81cceb3238595ef` dengan tag `v0.4.0` (chase 100 step dan mesin waktu). Portal unduhan aktif pada `https://zzdree.my.id/kinglight/`. Art-Net hanya diuji ke receiver lokal; node fisik belum diuji. Installer tidak ditandatangani.

Perubahan v0.3.0 yang dirilis pada v0.3.1: engine kanal generik berbasis profil, patch dengan validasi 1..256, playback 5/6 page, record by channel/fixture dengan merge/replace, sampai 10 shape paralel, flash slot, dan format show schema v2 dengan migrasi otomatis dari v1. Pengujian v0.3.1: `cargo test` 26 lib + 22 kontrak lulus, `npm test` 30 lulus, `npm run tauri -- build` lulus, smoke biner v0.3.1 hidup dan screenshot konsol penuh 1440x810 diambil untuk portal, 39 tes portal lulus. Snapshot v0.3.1 menunjuk installer 2.209.817 byte dengan SHA-256 `735d9317428f16a4d9827f2e3f056a33d824c0df87fd24e44042a7665f7665f7` dan portable ZIP 2.486.213 byte dengan SHA-256 `51e86c6ac3b2852002296245f50f9c75d8ed0c5eecacd5514c1164198749c152`; keduanya diunduh ulang dari GitHub Release dan cocok.

Rilis perbaikan `v0.4.1` diterbitkan dari commit `2285ab5203b90355d56da8cf91358f48d9abee28` dengan tag `v0.4.1`: panel konsol dapat digeser turun sampai strip gagang 64px dan tingginya dapat diubah lewat grip resize di tepi bawah. Snapshot v0.4.1 menunjuk installer 2.249.758 byte dengan SHA-256 `d49f082a0a4f763e0bc0a547ade1ceb0046fb9ac5a81ea40b26bce3401b2b0b8` dan portable ZIP 2.535.280 byte dengan SHA-256 `e7a7c6bf73dd9f8d3e3c81aa76b50d023d4e3fb9a24210e28205b8c60a1a2b9e`.

Rilis `v0.4.0` diterbitkan dari commit sumber `d0adc12cee5af55d47d8068cd81cceb3238595ef` dengan tag `v0.4.0`: chase sampai 100 step per slot, mesin waktu scene HW/HF/LW/LF mode 0 sampai 3, waktu chase global dan per step dengan Link ON/OFF, opsi loop/stop dan skip waktu pertama, menu Time sebagai editor waktu slot, dan panel konsol yang dapat diseret. Format show tetap schema v2 dengan field ekstensi opsional untuk chase dan waktu. Pengujian v0.4.0: `cargo test` 31 lib + 23 kontrak lulus, `npm test` 31 lulus, `npx tsc --noEmit` lulus, `npm run tauri -- build` lulus, smoke biner v0.4.0 hidup pada klien 1440x810 dengan panel konsol penuh, gagang panel berpindah lewat tombol panah dan kembali lewat klik ganda, 39 tes portal lulus. Snapshot v0.4.0 menunjuk installer 2.248.628 byte dengan SHA-256 `030ee9000cea574627a0df4eebc4ac8a82568b7e105d88f617409b5c36904f3c` dan portable ZIP 2.534.108 byte dengan SHA-256 `730d2e1e1469b6559e3556decd55240fa26a79358599651157c2eee5c6e17b42`. Setup/backup USB perangkat keras dan playback parameter shape dijadwalkan pada v0.5.0.

## Arah yang ditetapkan pemilik

- Simulator mengikuti panel pada video lokal: konsol biru, master dan 16 fader sejajar, display konteks, dua encoder, menu shape bertingkat, mode penuh dan compact.
- Panggung hitam dengan kipas beam putih menjadi tampilan utama. Pengaturan show, DMX dan Art-Net dibuka sesuai kebutuhan.
- Portal dirombak dengan identitas berbeda dari Banklycs dan ZZLUXORA, responsif, memakai screenshot aplikasi asli dan metadata rilis nyata.
- Stack desktop Tauri 2 + Rust + React + Three.js, portal HTML/CSS/JS statis, lisensi MIT.
- Build, pengujian lokal, rilis baru, deploy portal, commit dan sinkronisasi tiga remote telah diotorisasi.

## Batas tetap

Perubahan hanya di dua repo Kinglight. ZZLUXORA dan referensi lain tetap read-only. Tidak ada pengiriman ke node fisik. Output mulai disarmed; preview tidak mengirim UDP atau memiliki buffer show alternatif. Video, capture lokal, installer dan cache tidak masuk Git.

## Dokumen aktif

[DESIGN.md](DESIGN.md) menjelaskan remake. [PROGRESS.md](PROGRESS.md) menyimpan bukti pengujian. [docs/IPC-CONTRACT.md](docs/IPC-CONTRACT.md) menjadi kontrak implementasi. PRD, blueprint dan roadmap awal menyimpan konteks proposal; keputusan yang sudah diambil di sini menggantikan daftar persetujuan tertunda di dokumen awal.

## Verifikasi rilis v0.2.0 dan branch main terkini

Build Tauri dan biner rilis `v0.2.0` berasal dari commit `90cccb67b3dc3504926fbb1c2b6673c0af0b3b46`, dengan tag `v0.2.0` pada ketiga remote dan unduhan installer/portable ZIP cocok ukuran serta SHA-256 terhadap snapshot `docs/contracts/release.json`. Penyempurnaan pasca-v0.2.0 pada commit `d1f7fd95721ff8fe53acd658404d1aaea0ca42c8` (dual-cone beam shader, floor spot projection, preset kamera `front`/`side`/`top`, label alamat DMX fader, encoder plate dan rotasi pair, serta pintasan keyboard `F2`/`F11`/`Escape`) telah diverifikasi melalui `npx tsc --noEmit`, 30 tes Vitest, `npm run build`, 34 tes Cargo (`16` library + `18` kontrak native), dan audit anti-slop strict. Portal live berada di `https://zzdree.my.id/kinglight/`.
