# DESIGN.md

Dokumen ini menjadi rujukan arah visual, dial, catatan override pemilik proyek, dan alasan keputusan desain (R-31) untuk portofolio berbasis Rust (Leptos CSR ke WebAssembly).

## Design Read

Reading this as: portofolio pengembang perangkat lunak berbasis Rust untuk perekrut teknis dan kolaborator proyek, dalam bahasa visual kaca asap gelap transparan di atas ilustrasi 2D anime kanal Jepang waktu senja (blue-hour) yang tenang dan nyaman, dial **ENERGY 3 / RHYTHM 2 / MOTION 2**.

## Three Dials

- **ENERGY 3 (Bold atmosphere):** Ilustrasi lukisan 2D anime kanal Jepang saat senja biru menampilkan langit biru tua memudar ke peach lembut di ufuk, siluet kota, jembatan, rumah kayu berlampu kuning hangat, pohon sakura dusty-pink, dan pantulan air.
- **RHYTHM 2 (Consistent with breaks):** Skala jarak teratur dengan komposisi bervariasi: hero asimetris dengan bingkai foto profil besar (`361 x 271 px`), proyek unggulan lebar penuh diikuti lembar baris indeks terbuka, fokus kemampuan dua kolom, tentang & riwayat dengan foto potret `4:5`, kontak dua kolom, dan footer ringkas.
- **MOTION 2 (Interactive, scroll-reveal, user-driven):** Gerak dipicu oleh interaksi nyata dan kontrol pengguna: tilt 3D dan kilau hangat pada panel hero mengikuti pointer, parallax halus pada latar kanal saat scroll, scroll-reveal satu kali (`[data-reveal]`), 14 kelopak sakura lembut melayang pelan di lapisan `.sakura-layer`, tag teknologi yang dapat diklik untuk memfilter proyek, transisi `@starting-style` ringan `160ms`, serta tombol `Efek gerak: Aktif / Mati` (`Motion: On / Off`) di footer yang mematikan seluruh efek tersebut (otomatis mati pada `prefers-reduced-motion: reduce`).

## Catatan Override & Keputusan Pemilik (R-37, R-21, R-23)

- **Override R-10 (Glassmorphism multi-permukaan):** Disetujui secara eksplisit oleh pemilik proyek agar kaca asap gelap transparan (`rgba(13, 19, 34, 0.66-0.76)`) dipakai di navbar mengambang, panel hero, header seksi, proyek, kemampuan, tentang, kontak, dialog, dan footer sehingga ilustrasi kanal senja tetap menembus lembut di belakang teks.
- **Tema dark twilight glass (R-21):** Pemilik menilai latar pagi biru terang sebelumnya terlalu menyilaukan dan meminta suasana senja kota kanal Jepang yang lebih tenang dan gelap.
- **Artwork latar (R-23):** Dibuat khusus lewat `image-generator` sesuai referensi visual pemilik (`public/twilight-canal-bg.webp`, `1344x756`). Pemilik dapat mengganti berkas tersebut kapan saja dengan ilustrasi lain bernama sama.

## Palet Warna (R-29)

- **Latar & kaca:** Biru malam kanal `#0C1322`, kaca asap gelap `rgba(13, 19, 34, 0.66-0.76)` dengan tepi tipis `rgba(226, 236, 252, 0.14-0.28)`.
- **Teks:** `#F2F5FA` (utama), `#CBD6E6` (sekunder), `#B4C2D6` (metadata).
- **Aksen tunggal:** Amber-coral lentera senja `#F4B088` (tombol utama gradien `#F3A476 -> #DB8150` dengan tinta gelap `#111621`), selaras dengan cahaya jendela shoji hangat dan identitas Rust.

## Tipografi (R-06)

- **Heading (`Bricolage Grotesque`):** Self-hosted di `public/fonts/`.
- **Body (`Plus Jakarta Sans`):** Self-hosted di `public/fonts/`.
- **Indeks teknis kecil (`IBM Plex Mono`):** Self-hosted di `public/fonts/`, digunakan dengan `tabular-nums` untuk nomor urut, tahun, dan metadata.

## Catatan Fitur Utama

- Navbar kaca mengambang di desktop (`>= 960px`), penanda seksi aktif (`aria-current="location"`), garis progres baca `2px`, klik luar/tombol `Escape` menutup menu mobile.
- Toggle bahasa antarmuka `ID / EN` di navbar (mengubah label UI, atribut `<html lang>`, dan `<title>`; isi `public/projects.json` tetap sesuai bahasa yang ditulis pemilik).
- Gaya cetak `@media print` bersih untuk mencetak portofolio menjadi ringkasan CV/PDF tanpa elemen dekoratif atau kontrol form.
- Deep-link hash `#proyek/<id>` dan `#catatan/<id>` dengan tombol `Salin tautan`.
- Shortcut pencarian `/` dan `Ctrl+K`, penghitung hasil real-time, serta tag teknologi klikabel.
- Foto profil besar di hero (`4:3`) dan `#tentang` (`4:5`), siap `avatar_url` di `public/projects.json`.
- Halaman `public/404.html` senada, meta Open Graph (`og-image.jpg`), `robots.txt`, dan `sitemap.xml`.
