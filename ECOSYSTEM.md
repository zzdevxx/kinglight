# ECOSYSTEM.md | kinglight

Simulator konsol lighting untuk Windows. Tauri 2 + Rust + React 19 + Three.js, dengan output Art-Net native.

Dokumen ini adalah kontrak lintas repo. Setiap angka dan hash di sini diambil dari berkas aktual pada 8 Desember 2026.

---

## 1. Posisi dalam ekosistem

| Repo | Peran | Lokal | Remote |
|:---|:---|:---|:---|
| **kinglight** | Aplikasi + installer (sumber) | `D:\ANDREAS\PERSONAL\kinglight` | [github](https://github.com/zzdevxx/kinglight) |
| kinglight-download | Portal unduhan yang menyajikan aset repo ini | `D:\ANDREAS\PERSONAL\kinglight-download` | [github](https://github.com/zzdevxx/kinglight-download) |

Arah ketergantungan: **satu arah**. Portal mengonsumsi `release.json` dan rilis repo ini.

Sisi portal: [../kinglight-download/ECOSYSTEM.md](../kinglight-download/ECOSYSTEM.md)

---

## 2. Kontrak artefak

| Field | Nilai |
|:---|:---|
| Versi | `0.3.1` (tag `v0.3.1`) |
| Berkas versi | `VERSION`, `package.json`, `src-tauri/Cargo.toml` |
| Commit sumber | `043c54f005313eeb2379aca559b556f2ad8c4c78` |
| Installer | `Kinglight_0.3.1_x64-setup.exe` |
| Ukuran installer | 2.209.817 byte |
| SHA-256 installer | `735d9317428f16a4d9827f2e3f056a33d824c0df87fd24e44042a7665f7665f7` |
| Portable | `Kinglight_0.3.1_x64-portable.zip` |
| Ukuran portable | 2.486.213 byte |
| SHA-256 portable | `51e86c6ac3b2852002296245f50f9c75d8ed0c5eecacd5514c1164198749c152` |
| Dikonsumsi oleh | `kinglight-download/release.json` |

---

## 3. Stack

| Lapisan | Versi terpasang di `package.json` |
|:---|:---|
| Tauri API | `2.12.5` |
| Tauri CLI | `2.12.6` |
| React | `19.3.1` |
| Three.js | `0.187.0` |
| Vite | `8.3.8` |
| TypeScript | `7.0.2` |
| Vitest | `5.1.2` |

Platform: Windows x64, WebView2. Build Rust memerlukan MSVC Build Tools.

---

## 4. Tata letak sumber

| Direktori | Isi |
|:---|:---|
| `src/components/` | ConsolePanel, DisplayPanel, DmxMonitor, EncoderDeck, OutputBar, ShowManager, StagePreview |
| `src/lib/` | console, faders, format, shapes, stage, helpers |
| `src/hooks/` | useKinglight |
| `src-tauri/` | Backend Rust, IPC, packaging |
| `scripts/` | `with-msvc.ps1` pembungkus build Rust |
| `docs/` | Dokumentasi teknis |

Dokumen produk di akar repo: `PRD.md`, `ERD.md`, `BLUEPRINT.md`, `DOCUMENTATION.md`, `ROADMAP.md`, `PROGRESS.md`, `CHANGELOG.md`.

---

## 5. Aturan sinkronisasi

1. `VERSION`, `package.json.name.version`, dan `src-tauri/Cargo.toml` harus selalu sama.
2. Setiap rilis baru wajib menerbitkan dua aset: installer NSIS dan portable zip.
3. Setelah rilis, perbarui `kinglight-download/release.json` dengan tag, commit sumber, ukuran, dan hash yang benar.
4. Jangan menulis klaim versi di README atau portal tanpa membaca `VERSION`.
5. Batasan yang harus tetap ditulis apa adanya: pengujian node fisik Art-Net belum dilakukan.

---

## 6. Status verifikasi terakhir

| Pemeriksaan | Hasil |
|:---|:---|
| `VERSION` | `0.3.1` |
| `package.json` version | `0.3.1` |
| `release.json` di portal | tag `v0.3.1`, dua artefak, hash terisi |
| Branch | `main`, tersinkron ke tiga remote |
| Remote | `origin`, `codeberg`, `github` |
| Build terakhir | lolos (lihat `PROGRESS.md`) |

Catatan: sinkronisasi branch memakai `sync_cloud.py`; tag rilis didorong eksplisit ke ketiga remote.

---

## 7. Bagian lain ekosistem

| Ekosistem | Repo | Dokumen |
|:---|:---|:---|
| Banklycs | banklycs, banklycs-download | [../banklycs/ECOSYSTEM.md](../banklycs/ECOSYSTEM.md) |
| Kinglight | kinglight, kinglight-download | dokumen ini |
| ZZLUXORA (skripsi) | esp32-artnet-dmx, zz-fixture, zzluxora, zzluxora-download, zzluxora-thesis | [../zzluxora/ECOSYSTEM.md](../zzluxora/ECOSYSTEM.md) |
