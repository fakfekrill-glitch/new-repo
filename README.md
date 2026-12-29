# Portofolio Dalu Raziq Hidayatullah

Web portofolio pribadi saya dari Surabaya. Isinya seputar pengembangan custom kernel untuk POCO X3 Pro, WebUI kontrol berbasis KernelSU, catatan kerja, dan kontak langsung.

Tampilannya pakai kaca asap gelap di atas latar ilustrasi 2D kanal Jepang waktu senja, lengkap dengan logo rubah/Shiba kecil di header dan toggle bahasa ID / EN. Seluruh aplikasi ditulis dengan Rust dan Leptos CSR, dikompilasi ke WebAssembly, lalu disajikan sebagai situs statis di Vercel.

## Proyek yang ditampilkan

- Custom Kernel POCO X3 Pro: konfigurasi, kompilasi, dan pengujian kernel harian.
- WebUI Control Berbasis KSU: panel web untuk mempermudah manajemen perangkat berbasis KernelSU.

Kode keduanya bisa dilihat di [xiaomi_sm8150_kernel_e404_modified](https://github.com/fakfekrill-glitch/xiaomi_sm8150_kernel_e404_modified).

## Kalau mau ubah isi

Sebagian besar konten tidak perlu compile ulang Rust:

- Edit teks profil, proyek, kemampuan, catatan, pengalaman, email, dan link GitHub di `public/projects.json`.
- Ganti foto profil di `public/profile.webp`, latar belakang di `public/twilight-canal-bg.webp`, atau logo di `public/logo.svg` (`favicon.svg` dan `favicon.png`).
- Kalau nanti sudah pakai domain sendiri, sesuaikan URL di `public/robots.txt`, `public/sitemap.xml`, dan tag `canonical` / `og:url` yang masih dikomentari di `index.html`.

## Jalanin lokal

Pastikan `rustup`, target `wasm32-unknown-unknown`, dan `trunk` sudah terpasang, lalu jalankan:

```bash
trunk serve
```

Untuk hasil produksi statis di folder `dist/`:

```bash
trunk build --release --locked
```

## Deploy ke Vercel

Impor repo ini di Vercel dengan pengaturan berikut (sudah tercantum juga di `vercel.json`):

- Build Command: `./build.sh`
- Output Directory: `dist`

Skrip `build.sh` memasang toolchain Rust, mengunduh binary `trunk v0.22.2` lalu mengecek checksum SHA-256-nya (otomatis beralih ke `cargo install --locked` kalau unduhan gagal), dan menjalankan build rilis terkunci.

## Catatan singkat soal keamanan

- Formulir kontak bekerja penuh di sisi klien (validasi input, salin draf, atau buka `mailto:` ke `daluraziq2@gmail.com`). Tidak ada API key atau server email yang disimpan di repo.
- `vercel.json` memasang header keamanan dasar termasuk HSTS, `X-Frame-Options`, `Cross-Origin-Opener-Policy`, `Permissions-Policy`, dan `Content-Security-Policy` (`style-src-elem 'self'`).
- Validasi URL, media, dan email di `src/models.rs` memiliki unit test yang bisa dijalankan lewat `cargo test`.

## Kontak

- Email: `daluraziq2@gmail.com`
- GitHub: [github.com/fakfekrill-glitch](https://github.com/fakfekrill-glitch/)
