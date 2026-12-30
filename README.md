# Portofolio Dalu Raziq Hidayatullah

Web portofolio pribadi saya dari Surabaya, aktif di [daluraziq-dev.vercel.app](https://daluraziq-dev.vercel.app/). Isinya seputar pengembangan custom kernel untuk POCO X3 Pro, WebUI kontrol berbasis KernelSU, catatan kerja, dan kontak langsung.

Tampilannya pakai kaca asap gelap di atas latar ilustrasi 2D kanal Jepang waktu senja, lengkap dengan logo rubah/Shiba kecil di header. Seluruh aplikasi ditulis dengan Rust dan Leptos CSR, dikompilasi ke WebAssembly, lalu disajikan sebagai situs statis di Vercel.

## Fitur saat ini

- **10 bahasa**: Bahasa Indonesia (`ID`), English (`EN`), 日本語 (`JA`), 简体中文 (`ZH`), 한국어 (`KO`), Русский (`RU`), Español (`ES`), Português (`PT`), Deutsch (`DE`), dan Français (`FR`). Pilihan bahasa disimpan di `localStorage` dan saat kunjungan pertama menyesuaikan `navigator.language`.
- **Daftar proyek & dialog detail**: filter kategori, pencarian cepat (`/` atau `Ctrl+K`), tag teknologi interaktif, tautan repositori, serta tautan halaman Releases.
- **PWA dasar & SEO**: `site.webmanifest`, `apple-touch-icon.png`, ikon `192x192` / `512x512`, `canonical`, `og:url`, `JSON-LD Person`, `sitemap.xml`, dan `robots.txt` (lengkap dengan easter egg dua bahasa).
- **Kontak aman di sisi klien**: validasi input, salin draf, atau buka `mailto:` ke `daluraziq2@gmail.com`. Tidak ada API key atau server email di repo.

## Proyek yang ditampilkan

- Custom Kernel POCO X3 Pro: konfigurasi, kompilasi, dan pengujian kernel harian.
- WebUI Control Berbasis KSU: panel web untuk mempermudah manajemen perangkat berbasis KernelSU.

Kode sumber dan halaman rilis bisa dilihat di [xiaomi_sm8150_kernel_e404_modified](https://github.com/fakfekrill-glitch/xiaomi_sm8150_kernel_e404_modified) dan [Releases](https://github.com/fakfekrill-glitch/xiaomi_sm8150_kernel_e404_modified/releases).

## Kalau mau ubah isi

Sebagian besar konten tidak perlu ubah kode Rust:

- Edit teks profil, proyek, tautan rilis, kemampuan, catatan, pengalaman, email, dan GitHub di `public/projects.json`.
- Untuk menambah screenshot asli proyek, simpan gambar WebP (misalnya `public/kernel-preview.webp` dan `public/webui-ksu-preview.webp`), daftarkan `copy-file` di `index.html`, lalu isi `image_url` dan `image_alt` di `public/projects.json`.
- Ganti foto profil di `public/profile.webp`, latar belakang di `public/twilight-canal-bg.webp`, atau logo di `public/logo.svg` (`favicon.svg`, `favicon.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`).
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

- **CSP ketat tanpa `'unsafe-inline'` di `script-src`**: `vercel.json` menerapkan `script-src 'self' 'wasm-unsafe-eval'`, `style-src-elem 'self'`, `img-src 'self' data:`, `manifest-src 'self'`, `worker-src 'none'`, `media-src 'none'`, `object-src 'none'`, `frame-ancestors 'none'`, `Cross-Origin-Embedder-Policy: require-corp`, `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin`, `Origin-Agent-Cluster: ?1`, `HSTS`, dan `Permissions-Policy`.
- **Subresource Integrity (SRI)**: berkas `.css`, `.js`, `.wasm`, serta bootstrap hasil `scripts/harden-dist.mjs` semuanya memakai `integrity="sha384-..."`.
- **Validasi sisi klien**: `src/models.rs` dan `src/state.rs` memeriksa skema URL/media, karakter kontrol dan bidi/zero-width, injeksi header `mailto:`, batas ukuran `256 KiB` serta `Content-Type` `application/json` saat memuat `/projects.json`, dan sanitasi path/hash deep link. Semua tautan eksternal memakai `rel="noopener noreferrer"` dan `referrerpolicy="no-referrer"`.
- **Kontak keamanan**: tersedia di `/.well-known/security.txt`.
- **Sisi akun (penting melawan deface)**: karena situs ini statis, risiko terbesar pengambilalihan ada di akun GitHub/Vercel. Aktifkan 2FA/Passkey di GitHub & Vercel, aktifkan branch protection di `main` (blokir force-push dan hapus branch), nyalakan Dependabot serta secret scanning/push protection, dan gunakan commit signing jika diperlukan.

## Kontak

- Email: `daluraziq2@gmail.com`
- GitHub: [github.com/fakfekrill-glitch](https://github.com/fakfekrill-glitch/)
