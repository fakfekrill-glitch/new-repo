# Portofolio Web Rust (Leptos CSR + Trunk + Vercel)

Proyek portofolio web yang ditulis dengan **Rust** menggunakan **Leptos 0.8 (Client-Side Rendering)**, dikompilasi ke **WebAssembly** lewat **Trunk**, dan siap di-host sebagai situs statis di **Vercel**.

Antarmuka memakai tema **dark twilight glass** (kaca asap gelap transparan) di atas ilustrasi lukisan 2D anime kanal Jepang waktu senja (`public/twilight-canal-bg.webp`, `1344x756`, dimuat langsung lewat `<img fetchpriority="high">` di `index.html`) dan font self-hosted di `public/fonts/` tanpa permintaan CDN eksternal.

## Struktur Proyek

```text
rust-portfolio-vercel/
├── Cargo.toml            # Dependensi Rust (Leptos 0.8 CSR, Serde, web-sys)
├── Trunk.toml            # Konfigurasi bundler Trunk (output ke dist/)
├── vercel.json           # Perintah build dan header keamanan/cache Vercel (melayani 404.html asli)
├── build.sh              # Skrip build Vercel (rustup, wasm32, trunk v0.22.2)
├── DESIGN.md             # Dokumentasi arah desain, dial, dan override R-10
├── index.html            # Entry point HTML (meta Open Graph, Twitter Card, <img> latar)
├── public/
│   ├── projects.json     # Data profil, proyek, kemampuan, catatan, pengalaman, dan CV
│   ├── twilight-canal-bg.webp # Latar ilustrasi 2D anime kanal Jepang waktu senja (1344x756)
│   ├── og-image.jpg      # Gambar pratinjau tautan Open Graph (1200x630)
│   ├── 404.html          # Halaman status 404 bertema kaca asap gelap senja
│   ├── robots.txt        # Aturan indeks crawler (ganti domain placeholder)
│   ├── sitemap.xml       # Peta situs dasar (ganti domain placeholder)
│   ├── favicon.svg       # Favicon monogram sederhana
│   └── fonts/            # Font .woff2 lokal (Bricolage Grotesque, Plus Jakarta Sans, IBM Plex Mono)
├── styles/
│   └── main.css          # Sistem desain dark twilight glass responsif di atas kanal Jepang senja
└── src/
    ├── main.rs           # Entry point CSR (mount_to_body)
    ├── models.rs         # Struct Serde dan validator URL/email
    ├── state.rs          # Helper judul dokumen, fetch JSON, clipboard, dan encode URI
    ├── app.rs            # Kerangka utama dan status Loading / Empty / Error
    └── components/       # Header (nav aktif + progres baca), Hero, Karya, Kemampuan, Catatan, Dialog, Tentang, Kontak, Footer
```

## Cara Mengisi Konten Asli

Seluruh data dikelola melalui [public/projects.json](public/projects.json) tanpa perlu mengompilasi ulang Rust:

1. Ganti nilai `[NAMA ANDA]`, `monogram`, `[PERAN UTAMA]`, `[KOTA, INDONESIA]`, dan `bio_paragraphs`.
2. Ubah `is_placeholder` menjadi `false` setelah seluruh data placeholder diganti dengan data asli.
3. Isi `cv_url` (mis. `"/cv-anda.pdf"` dengan file ditaruh di `public/`, atau URL `https://...`) dan `cv_label` jika ingin menampilkan tombol unduh CV di seksi **Tentang & Riwayat**. Biarkan `null` untuk menyembunyikan tombol.
4. Isi `image_url` dan `image_alt` pada proyek jika ingin menampilkan cuplikan gambar proyek (`aspect-ratio: 16 / 10`). Biarkan `null` bila belum tersedia.
5. Isi array `notes` untuk menampilkan seksi **Catatan Teknis** beserta tautan navbar `Catatan` secara otomatis. Kosongkan (`[]`) bila tidak digunakan; nomor indeks dan tautan navbar akan menyesuaikan sendiri.
6. Isi `email_placeholder` dan ubah `email_is_configured` menjadi `true` agar tautan `mailto:`, tombol `Salin email`, dan tombol buka aplikasi email pada formulir aktif.
7. Perbarui domain asli pada `public/robots.txt`, `public/sitemap.xml`, tag `<title>`/`og:*` di `index.html`, serta `public/favicon.svg`.

## Menjalankan Secara Lokal

Pastikan `rustup`, target `wasm32-unknown-unknown`, dan `trunk` sudah terpasang:

```bash
curl --proto '=https' --tlsv1.3 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

Lalu jalankan server pengembangan:

```bash
trunk serve
```

Atau bangun bundel produksi statis:

```bash
trunk build --release
```

Hasil build akan berada di folder `dist/`.

## Deploy ke Vercel

1. Dorong folder proyek ini ke repositori GitHub, GitLab, atau Bitbucket.
2. Impor repositori tersebut di dasbor **Vercel**.
3. Pastikan pengaturan proyek sesuai dengan `vercel.json`:
   - **Build Command:** `./build.sh`
   - **Output Directory:** `dist`
4. Klik **Deploy**. Skrip `build.sh` memasang `rustup`, target `wasm32-unknown-unknown`, mengunduh binary `trunk` Linux x86_64 (dengan fallback `cargo install` bila unduhan gagal), lalu menjalankan `trunk build --release`.

## Catatan Keamanan & Aksesibilitas

- Validasi URL eksternal di `src/models.rs` hanya mengizinkan skema `http://` atau `https://`, serta `safe_media_url` juga mengizinkan path lokal absolut `/...` tanpa `..` atau `//`.
- Header `vercel.json` menambahkan `Permissions-Policy` dan `Content-Security-Policy` dasar (`'unsafe-inline'` dipertahankan agar skrip bootstrap modul dinamis dari Trunk dan gaya halaman `404.html` tetap berjalan, sementara sumber skrip/objek/frame pihak ketiga diblokir). Cache `*.webp` dan `*.jpg` memakai `max-age=86400, must-revalidate` agar pergantian gambar latar tidak tertahan cache `immutable`.
- Formulir kontak bekerja murni di sisi klien (validasi input, salin draf ke clipboard via API browser standar, atau buka draf lewat `mailto:` bila email sudah dikonfigurasi).
- Lapisan kelopak sakura halus (`.sakura-layer`) otomatis berhenti dan disembunyikan saat `Efek gerak: Mati` (`Motion: Off`) maupun `prefers-reduced-motion: reduce`.
- Gaya `@media print` tersedia untuk mencetak profil, proyek, kemampuan, dan pengalaman ke PDF secara bersih.
- Seluruh pasangan warna teks di atas panel kaca asap gelap (termasuk area ufuk peach terterang di balik scrim) diverifikasi memenuhi kontras minimum WCAG AA.
