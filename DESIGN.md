# DESIGN.md

Dokumen ini menjadi rujukan arah visual, dial, catatan override pemilik proyek, dan alasan keputusan desain (R-31) untuk portofolio berbasis Rust (Leptos CSR ke WebAssembly).

## Design Read

Reading this as: portofolio pengembang custom kernel POCO X3 Pro berbasis Rust, dalam bahasa visual kaca asap gelap transparan di atas ilustrasi 2D anime kanal Jepang waktu senja (blue-hour) yang tenang dan nyaman, dial **ENERGY 3 / RHYTHM 2 / MOTION 2**.

## Three Dials

- **ENERGY 3 (Bold atmosphere):** Ilustrasi lukisan 2D anime kanal Jepang saat senja biru menampilkan langit biru tua memudar ke peach lembut di ufuk, siluet kota, jembatan, rumah kayu berlampu kuning hangat, pohon sakura dusty-pink, dan pantulan air.
- **RHYTHM 2 (Consistent with breaks):** Hero asimetris dengan bingkai foto profil (`4:3`) dan tombol GitHub langsung, proyek unggulan lebar penuh dengan video banner E404 diikuti baris indeks ber-thumbnail WebUI R8, fokus kemampuan dua kolom, catatan teknis, tentang & riwayat (`4:5`), kontak dua kolom, dan footer ringkas.
- **MOTION 2 (Interactive, scroll-reveal, user-driven):** Tilt 3D dan kilau hangat pada panel hero mengikuti pointer, parallax halus pada latar kanal saat scroll, scroll-reveal satu kali (`[data-reveal]`), 14 kelopak sakura berbasis `dvh` di `.sakura-layer`, transisi `@starting-style` ringan `160ms`, serta video banner E404 dengan tombol **Pause / Play**, auto-pause lewat `IntersectionObserver` dan `visibilitychange`, dan nonaktif otomatis pada `prefers-reduced-motion: reduce` atau `navigator.connection.saveData`. (Tombol `Efek gerak` dan `Kembali ke atas` dihapus dari footer sesuai permintaan pemilik.)

## Catatan Override & Keputusan Pemilik (R-37, R-21, R-23)

- **Override R-10 (Glassmorphism desktop):** Disetujui pemilik proyek agar kaca asap gelap transparan (`rgba(13, 19, 34, 0.66-0.76)`) dipakai di layar desktop (`>= 960px`). Pada layar mobile (`< 960px`), `backdrop-filter` dimatikan di kartu/input/footer dan hanya dipertahankan pada header, drawer, serta dialog agar scroll tetap mulus di GPU Android kelas menengah-bawah.
- **Tema dark twilight glass (R-21):** Pemilik menilai latar terang sebelumnya terlalu menyilaukan dan meminta suasana senja kota kanal Jepang yang lebih gelap dan tenang.
- **Artwork & media asli (R-23):** Latar kanal (`public/twilight-canal-bg.webp`, `1344x756`), logo vektor rubah/Shiba (`public/logo.svg` beserta `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `icon-maskable-512.png`), foto profil pemilik (`public/profile.webp`), video banner E404 (`public/e404-banner.mp4` + poster WebP), serta screenshot asli BakaSU (`public/bakasu-kernel-preview.webp`) dan WebUI E404 R8 (`public/webui-ksu-preview.webp`).

## Palet Warna (R-29)

- **Latar & kaca:** Biru malam kanal `#0C1322`, kaca asap gelap `rgba(13, 19, 34, 0.66-0.76)` dengan tepi tipis `rgba(226, 236, 252, 0.14-0.28)`.
- **Teks:** `#F2F5FA` (utama), `#CBD6E6` (sekunder), `#B4C2D6` (metadata).
- **Aksen tunggal:** Amber-coral lentera senja `#F4B088` (tombol utama gradien `#F3A476 -> #DB8150` dengan tinta gelap `#111621`).

## Tipografi (R-06)

- **Heading (`Bricolage Grotesque`)**, **Body (`Plus Jakarta Sans`)**, dan **Indeks/metadata (`IBM Plex Mono`, `tabular-nums`)**, semuanya self-hosted di `public/fonts/`, dilengkapi fallback font sistem CJK dan Sirilik serta penyesuaian `line-height` / `word-break` untuk `JA`, `ZH`, dan `KO`.

## Fitur & Adaptasi Mobile

- Dropdown **10 bahasa** (`ID`, `EN`, `JA`, `ZH`, `KO`, `RU`, `ES`, `PT`, `DE`, `FR`) dengan `localStorage` dan deteksi awal `navigator.language`, termasuk terjemahan `image_alt` dan `video_alt`.
- `viewport-fit=cover` dan `env(safe-area-inset-*)` untuk notch/gesture bar Android & iOS.
- Nama header ringkas (`Dalu Raziq`) di `< 430px`, filter kategori geser horizontal (`scroll-snap`), input `16px` tanpa auto-zoom, scroll lock saat drawer/dialog terbuka, dan dialog proyek bottom-sheet (`border-radius: 18px 18px 0 0`) di `< 680px`.
- Deep-link `#proyek/<id>` dan `#catatan/<id>`, shortcut pencarian `/` dan `Ctrl+K`, penghitung karakter `0 / 2000` di form kontak, tautan `Releases ↗` di kartu unggulan, serta tautan ukuran penuh pada screenshot dialog.
- Gaya cetak `@media print`, halaman `404.html`, `site.webmanifest`, `.well-known/security.txt`, `robots.txt` dua bahasa, `sitemap.xml`, `JSON-LD Person`, dan CSP ketat tanpa `'unsafe-inline'` di `script-src` melalui `scripts/harden-dist.mjs`.
