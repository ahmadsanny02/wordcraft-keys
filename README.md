# WordCraft Keys

Companion app lintas-platform (**Linux, Windows, macOS**) berbasis **Tauri v2 (Rust + React/TypeScript)** untuk aplikasi pengolah kata open-source **[WordCraft](https://github.com/storytold/wordcraft)**.

## Fitur Utama
- **Auto-Launcher & Control Channel Client**: Membuka WordCraft otomatis dengan `--control PORT --control-token-file` dan mengirim perintah NDJSON terautentikasi langsung ke engine WordCraft.
- **Multi-Template JSON**:
  - **Akademik Romawi (Skripsi / Tesis Indonesia)**: A4, Margin 4-4-3-3 cm, Times New Roman 12pt, spasi 1.5, `BAB I`, `1.1`, `1.1.1`, Daftar Pustaka APA (*Hanging Indent* 1.25 cm, spasi 1.0), Lampiran, Caption Gambar & Tabel per BAB.
  - **Akademik Latin / Alfanumerik (Makalah & Laporan)**: `A.`, `1.`, `a.`, `1)`.
  - Mendukung **Import JSON** untuk template kustom.
- **Smart Auto-Numbering + Native Heading Style**: Otomatis menghitung & mereset sub-bab/caption per BAB sambil tetap memakai Heading Style WordCraft agar terbaca di Daftar Isi (TOC).
- **Floating HUD (Always-on-Top) & System Tray**: Mendukung eksekusi via *global shortcut* maupun klik langsung (nyaman untuk sesi GNOME Wayland).

## Daftar Shortcut Default
| Shortcut | Fungsi |
| :--- | :--- |
| `Ctrl+Shift+1` | Heading tanpa BAB (Kata Pengantar, Abstrak, dll.) |
| `Ctrl+1` .. `Ctrl+4` | Heading Level 1–4 (`BAB I`, `1.1`, `1.1.1`, `1.1.1.1`) |
| `Alt+1` .. `Alt+4` | Paragraf hierarkis (sejajar level sub-bab, Justify, spasi 1.5) |
| `Alt+0` | Paragraf rata tanpa first-line indent |
| `Alt+Shift+B` | Daftar Pustaka (Page Break + Heading + Hanging Indent 1.25 cm) |
| `Alt+Shift+V` | Lampiran (`LAMPIRAN 1`, `2`, dst.) |
| `Alt+Shift+G` / `Alt+Shift+C` | Caption Gambar & Tabel (auto-numbering per BAB) |
| `Alt+Shift+O` | Sisipkan / perbarui Daftar Isi otomatis |
| `Alt+Shift+S` | Setup Halaman Instan (A4, margin, font, nomor halaman Romawi kecil) |
| `Alt+Shift+H` | Section Break → Penomoran halaman Arab mulai 1 |
| `Alt+Shift+W` | Bagian Awal: Kata Pengantar |

## Pengembangan & Build
### Prasyarat Linux (Debian / Ubuntu / Kali)
```bash
sudo apt update && sudo apt install -y \
  build-essential curl wget file libssl-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

# Install Rust jika belum ada
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Jalankan Mode Development
```bash
npm install
npm run tauri dev
```

### Build Production Binary
```bash
npm run tauri build
```
