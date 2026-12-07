# Handoff Kinglight

Diperbarui 2026-12-08. Rilis `v0.2.0` (biner installer NSIS, arsip portable ZIP, dan tag `v0.2.0`) tetap berada pada commit `90cccb6`. Branch `main` telah menerima penyempurnaan pasca-v0.2.0 pada commit `d1f7fd9` (shader beam dual-cone, proyeksi floor spot, preset kamera panggung, penyempurnaan encoder/fader, dan pintasan `F2`/`F11`/`Escape`) yang terverifikasi di build lokal dan belum dibuatkan tag/biner rilis baru. Portal unduhan aktif pada `https://zzdree.my.id/kinglight/`. Art-Net hanya diuji ke receiver lokal; node fisik belum diuji. Installer tidak ditandatangani.

Perubahan v0.3.0 yang belum dirilis: engine kanal generik berbasis profil, patch dengan validasi 1..256, playback 5/6 page, record by channel/fixture dengan merge/replace, sampai 10 shape paralel, flash slot, dan format show schema v2 dengan migrasi otomatis dari v1. Chase 100 step dan fade time dijadwalkan pada v0.4.0. Pengujian sesi ini: `cargo test` 26 lib + 22 kontrak lulus, `npx tsc --noEmit` bersih, `npm test` 30 lulus, `npm run build` lulus.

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
