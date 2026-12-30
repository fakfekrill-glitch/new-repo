# Portofolio Dalu Raziq Hidayatullah

Web portofolio pribadi saya dari Surabaya, aktif di [daluraziq-dev.vercel.app](https://daluraziq-dev.vercel.app/). Isinya seputar pengembangan custom kernel untuk POCO X3 Pro (`vayu`), WebUI kontrol E404 Kernel R8 berbasis KernelSU, catatan kerja, dan kontak langsung.

Tampilannya pakai kaca asap gelap di atas latar ilustrasi 2D kanal Jepang waktu senja, lengkap dengan logo rubah/Shiba kecil di header. Seluruh aplikasi ditulis dengan Rust dan Leptos CSR, dikompilasi ke WebAssembly, lalu disajikan sebagai situs statis di Vercel.

## Fitur saat ini

- **10 bahasa**: Bahasa Indonesia (`ID`), English (`EN`), 日本語 (`JA`), 简体中文 (`ZH`), 한국어 (`KO`), Русский (`RU`), Español (`ES`), Português (`PT`), Deutsch (`DE`), dan Français (`FR`), termasuk teks `alt` gambar dan video. Pilihan disimpan di `localStorage` dan saat kunjungan pertama menyesuaikan `navigator.language`.
- **Daftar proyek & media asli**: video banner E404 (`public/e404-banner.mp4` dengan tombol Pause/Play, auto-pause lewat `IntersectionObserver` dan `visibilitychange`, serta menghormati `prefers-reduced-motion` dan `saveData`), screenshot asli BakaSU (`4.19.404-g30426637`, Android 16, SuSFS v2.4.0, SELinux Enforcing) dan WebUI E404 Kernel R8 lengkap dengan tautan ukuran penuh, filter kategori geser horizontal, pencarian cepat (`/` atau `Ctrl+K`), serta tombol `Releases ↗`.
- **Ramah Android & layar HP**: `viewport-fit=cover` + `env(safe-area-inset-*)`, dialog proyek model bottom-sheet di `< 680px`, blur kaca diperingan di `< 960px` supaya scroll tetap lancar di HP, input `16px` tanpa auto-zoom, scroll lock saat menu/dialog terbuka, nama header ringkas di `< 430px`, dan ikon `maskable` untuk launcher Android.
- **PWA dasar & SEO**: `site.webmanifest`, `apple-touch-icon.png`, ikon `192x192` / `512x512` / `maskable`, `canonical`, `og:url`, `JSON-LD Person`, `sitemap.xml`, dan `robots.txt` (dengan easter egg santai dua bahasa).
- **Kontak aman di sisi klien**: penghitung karakter `0 / 2000`, validasi input, salin draf, atau buka `mailto:` ke `daluraziq2@gmail.com`. Tidak ada API key atau server email di repo.

## Proyek yang ditampilkan

- Custom Kernel POCO X3 Pro (`vayu`): kernel `4.19.404-g30426637` pada Android 16 dengan SuSFS `v2.4.0` dan SELinux `Enforcing`.
- WebUI Control Berbasis KSU: panel E404 Kernel R8 dengan aksi cepat (`Cek sistem`, `Ekspor log`, `Update`, `Muat ulang`), tab manajemen, serta pantauan Kluster CPU dan Adreno 640.

Kode sumber dan halaman rilis bisa dilihat di [xiaomi_sm8150_kernel_e404_modified](https://github.com/fakfekrill-glitch/xiaomi_sm8150_kernel_e404_modified) dan [Releases](https://github.com/fakfekrill-glitch/xiaomi_sm8150_kernel_e404_modified/releases).

## Kalau mau ubah isi

Sebagian besar konten tidak perlu ubah kode Rust:

- Edit teks profil, proyek, tautan rilis, kemampuan, catatan, pengalaman, email, dan GitHub di `public/projects.json`.
- Ganti media proyek di `public/e404-banner.mp4` (`e404-banner-poster.webp`), `public/bakasu-kernel-preview.webp`, dan `public/webui-ksu-preview.webp`.
- Ganti foto profil di `public/profile.webp`, latar belakang di `public/twilight-canal-bg.webp`, atau logo di `public/logo.svg` (`favicon.svg`, `favicon.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `icon-maskable-512.png`).
- Jika nanti pindah ke domain khusus, sesuaikan URL di `public/robots.txt`, `public/sitemap.xml`, `public/.well-known/security.txt`, dan `index.html`.

## Jalanin lokal

Pastikan `rustup`, target `wasm32-unknown-unknown`, `trunk`, dan `node` sudah terpasang, lalu jalankan:

```bash
trunk serve
```

Untuk hasil produksi statis dan ekstraksi bootstrap SRI di folder `dist/`:

```bash
trunk build --release --locked
node scripts/harden-dist.mjs dist
```

## Deploy ke Vercel & CI

Impor repo ini di Vercel dengan pengaturan berikut (sudah tercantum di `vercel.json`):

- Build Command: `./build.sh`
- Output Directory: `dist`

Skrip `build.sh` memasang toolchain Rust, mengunduh binary `trunk v0.22.2` lalu mengecek checksum SHA-256 (otomatis beralih ke `cargo install --locked` bila unduhan gagal), menjalankan build rilis terkunci, lalu mengekstrak `<script type="module">` bawaan Trunk menjadi berkas eksternal `dist/bootstrap-<hash>.js` ber-integrity `sha384`. Workflow GitHub Actions di `.github/workflows/ci.yml` otomatis memeriksa file statis, menjalankan `cargo test --locked`, dan menguji `./build.sh` setiap push ke `main`.

## Keamanan

- **CSP ketat tanpa `'unsafe-inline'` di `script-src`**: `vercel.json` menerapkan `script-src 'self' 'wasm-unsafe-eval'`, `style-src-elem 'self'`, `img-src 'self' data:`, `media-src 'self'`, `manifest-src 'self'`, `worker-src 'none'`, `object-src 'none'`, `frame-ancestors 'none'`, `Cross-Origin-Embedder-Policy: require-corp`, `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin`, `Origin-Agent-Cluster: ?1`, `HSTS`, dan `Permissions-Policy`.
- **Subresource Integrity (SRI)**: berkas `.css`, `.js`, `.wasm`, serta bootstrap hasil `scripts/harden-dist.mjs` semuanya memakai `integrity="sha384-..."`.
- **Validasi sisi klien**: `src/models.rs` dan `src/state.rs` memeriksa skema URL/media, karakter kontrol dan bidi/zero-width, injeksi header `mailto:`, batas ukuran `256 KiB` serta `Content-Type` `application/json` saat memuat `/projects.json`, dan sanitasi path/hash deep link. Semua tautan eksternal memakai `rel="noopener noreferrer"` dan `referrerpolicy="no-referrer"`.
- **Kontak keamanan**: tersedia di `/.well-known/security.txt`.
- **Sisi akun (penting melawan deface)**: aktifkan 2FA/Passkey di GitHub & Vercel, branch protection di `main` (blokir force-push dan hapus branch), Dependabot, secret scanning/push protection, dan commit signing jika diperlukan.

## Kontak

- Email: `daluraziq2@gmail.com`
- GitHub: [github.com/fakfekrill-glitch](https://github.com/fakfekrill-glitch/)
