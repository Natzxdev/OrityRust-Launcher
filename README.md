<p align="center">
  <img src="OrityRust/brand/logo_rust.png" alt="OrityRust Launcher" width="180">
</p>

# OrityRust Launcher

<p align="center"><b>Bahasa Indonesia</b> · <a href="README_EN.md">English</a></p>

<!-- Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher) -->
> Fork dari [Starling](https://github.com/starling-client/starling).

**OrityRust Launcher adalah edisi Rust dari [Ority Launcher](https://github.com/Natzxdev/Ority-Launcher) (edisi Java), buatan Natzxdev.** Ini port native dan ringan Minecraft: Java Edition 26.3 untuk Android, tanpa JVM saat game berjalan: game, renderer, dan launcher-nya ditulis dengan Rust, memakai grafis Vulkan dan kontrol sentuh yang bisa diatur sendiri.

> Bukan produk resmi Minecraft. Tidak disetujui oleh atau berafiliasi dengan Mojang atau Microsoft. OrityRust Launcher tidak berisi kode, aset, atau data Minecraft: kamu harus punya salinan Minecraft: Java Edition 26.3 yang sah.

## Fitur

- **Launcher sebelum game.** Profil dengan dunia, mod, dan pengaturan masing-masing; katalog mod, resource pack, dan shader pack dengan tombol kategori dan pengurutan; serta daftar konten terpasang yang bisa diaktifkan dan dimatikan. Bahasa Indonesia dipilih otomatis.
- **Persiapan di HP.** Masuk dengan akun Microsoft; file game diunduh langsung dari Mojang dan disiapkan di HP (runtime Java diunduh hanya untuk langkah ini, lalu dihapus).
- **Game.** Singleplayer dengan pembuatan dunia vanilla, mob, villager, raid, redstone, semua perintah, HUD, dan buku resep, dengan save berformat vanilla.
- **Kontrol sentuh.** Semua aksi ada di layar dengan tata letak yang bisa digeser, diubah ukurannya, dan dibuat transparan; Sneak mode Tahan atau Toggle; preset MCPE dan GoyControl, undo/redo, dan ukuran per tombol. Gamepad fisik juga didukung.
- **Inventaris Bedrock.** Daftar item dan inventaris berdampingan di mode kreatif, dengan grid crafting 2x2. Aktif secara bawaan, bisa diubah di Opsi.
- **Nama dan skin sendiri.** Pilih nama dan skin klasik atau ramping dari file kamu.
- **Keyboard bawaan HP** untuk chat, papan tanda, dan buku, lengkap dengan saran kata, ketik geser, dan clipboard.
- **File mudah dijangkau.** Dunia, resource pack, shader pack, mod, dan screenshot ada di folder `OrityRust` pada penyimpanan bersama yang bisa dibuka file manager apa pun.
- **Dibuat untuk HP.** Pengaturan dipilih sesuai perangkat saat pertama dibuka, skala resolusi sampai 25%, batas FPS, serta overlay FPS, memori, dan suhu.
- **Resource pack dan data pack**, termasuk resource pack dari server.
- **Server.** Server mode offline (juga di belakang proxy seperti Velocity), chat, boss bar, papan tanda, dan menu workstation.
- **Shader pack.** Pack Iris dan OptiFine seperti Complementary, MakeUp, BSL, Photon, dan Bliss, diterjemahkan saat dimuat, dengan profil Auto dan Shader Options.
- **Mod.** Mod konten dan WebAssembly (`.hmod`). Lihat [docs/mods.md](OrityRust/docs/mods.md).
- **Diagnostik.** Laporan crash lokal, riwayat keluar aplikasi Android, rekaman CPU/GPU opsional, dan ZIP diagnostik yang bisa kamu periksa sebelum dibagikan.
- **Tampilan Ority.** Wallpaper bawah air atau wallpaper sendiri, panel buram, tema bawaan *Ority Blue*, plus tema lain dan tema kustom.
- **Advanced Ority Settings.** Sakelar untuk animasi air, lava, api, dan portal, matahari dan bulan, bintang, sinar beacon, name tag, lukisan, item frame, armor stand, dan percikan hujan.
- **Halaman Tentang.** Pengaturan > Tentang: pembuat, tautan proyek, rilis, library, lisensi, donasi, dan saluran WhatsApp. Perubahan versi ini ada di [CHANGELOG_ID.md](CHANGELOG_ID.md) ([English](CHANGELOG.md)).
- **Gratis dan terbuka.** Tanpa iklan, pembayaran, atau telemetri. Donasi hanya berupa tautan biasa.

## Persyaratan

Android 8 ke atas, driver grafis yang kompatibel, dan ruang kosong sekitar 2 GB. Lihat [arsitektur Android](OrityRust/docs/android-armv7.md) untuk batasan ABI dan GPU. Rilis tersedia untuk ARM64, ARMv7, x86, dan x86_64: pasang yang sesuai dengan perangkatmu.

## Unduh

Ambil APK dari [halaman rilis](https://github.com/Natzxdev/OrityRust-Launcher/releases). Sudah terpasang? Tekan **Update** di dalam aplikasi.

## Masuk dengan Microsoft (Microsoft Entra)

OrityRust Launcher memakai aplikasi Microsoft Entra sendiri (alur device code), lalu memeriksa bahwa akun tersebut memiliki Minecraft: Java Edition. Untuk build sendiri yang bisa login:

1. Di Microsoft Entra, daftarkan aplikasi: akun yang didukung *Personal Microsoft accounts* (atau personal dan organisasi), **Authentication > Allow public client flows = Yes**, izin delegated `XboxLive.signin` dan `offline_access`.
2. Isi Application (client) ID-nya sebagai `ORITY_ENTRA_CLIENT_ID` saat build (atau di environment saat dijalankan).
3. Untuk build GitHub Actions, tambahkan sebagai secret atau variable repositori bernama `ORITY_ENTRA_CLIENT_ID`. Isinya application ID, bukan client secret.
4. Layanan Minecraft hanya menerima aplikasi yang sudah disetujui Mojang; ajukan lewat formulir resmi Mojang.

Profil Microsoft, Ely.by, dan offline yang tersimpan diatur dari tombol akun, lihat [akun Android](OrityRust/docs/android-accounts.md).

## Build dari source

Kebutuhan: Rust 1.95 atau lebih baru dengan target `aarch64-linux-android`, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), Android SDK (build-tools 35.0.0, platform 36, NDK r28c), JDK 25, dan Python 3.

```sh
git clone https://github.com/Natzxdev/OrityRust-Launcher.git
cd OrityRust-Launcher/OrityRust
ORITY_ENTRA_CLIENT_ID=<client-id-kamu> python packaging/android/build_apk.py   # APK ada di target/android/
```

APK tidak berisi file game; file diunduh dari server Mojang di HP. Rilis harus ditandatangani dengan release key milikmu sendiri.

## Kontribusi

OrityRust Launcher dibuat dan dirawat oleh Natzxdev saja. Terima kasih atas minat dan tawaran bantuannya, tetapi **kami tidak menerima kontributor luar, dan pull request tidak akan di-merge**, jadi jangan habiskan waktumu untuk itu. Kamu boleh memakai kodenya sesuai lisensi di bawah, dan membuka issue untuk melaporkan bug atau memberi masukan; kami baca sebisanya, tetapi tidak menjanjikan perbaikan. Lihat [CONTRIBUTING.md](CONTRIBUTING.md).

## Kredit

- **Natzxdev**: OrityRust Launcher, tampilannya, dan launcher-nya.
- **[Starling](https://github.com/starling-client/starling)** oleh JuanLuci dan Vasysik: proyek asal fork ini.
- **[Horizon](https://github.com/ludovic111/horizon)** oleh Ludovic Marie: game engine Rust di dalamnya (MIT).
- [Modrinth](https://modrinth.com) untuk katalog resource pack dan shader.
- Kredit dan lisensi pihak ketiga: [Third-party notices](THIRD_PARTY_NOTICES.md).

## Dukungan

OrityRust Launcher gratis. Kalau kamu suka, [donasi](https://sociabuzz.com/natzxdev/tribe) membantu pembaruannya terus berjalan.

## Lisensi

> Required Notice: Copyright (c) 2026 Natzxdev (https://github.com/Natzxdev) - OrityRust Launcher (https://github.com/Natzxdev/OrityRust-Launcher)  
> Required Notice: Copyright The Starling contributors (https://github.com/starling-client/starling)

Copyright © 2026 Natzxdev (https://github.com/Natzxdev). Fork dari Starling, di bawah [lisensi PolyForm Shield dengan Starling Additional Terms](LICENSE). Kode yang terbit sebelum perubahan lisensi tersebut, termasuk kode Horizon, tetap berlisensi MIT. File yang kami ubah memuat pemberitahuan modifikasi di header-nya; file yang kami tulis sendiri berhak cipta © Natzxdev. Fork ini terbuka dan gratis, punya identitas, ikon, login, dan layanan pembaruan sendiri, dan bukan produk resmi Starling.

### Fork dan distribusi ulang

Setiap fork, distribusi ulang, atau karya turunan dari OrityRust Launcher wajib:

- Mempertahankan dua baris `Required Notice:` di atas secara utuh, termasuk nama **Natzxdev**, https://github.com/Natzxdev, dan https://github.com/Natzxdev/OrityRust-Launcher.
- Menyatakan bahwa karyanya berbasis OrityRust Launcher dan Starling, dengan tautan ke kedua repositori.
- Menyertakan salinan atau tautan ke file [LICENSE](LICENSE) dan mengikuti Starling Additional Terms.

Menghapus atau mengubah baris `Required Notice:` melanggar PolyForm Shield License 1.0.0 dan mengakhiri lisensi pelanggar.

Teks lisensi asli berbahasa Inggris adalah yang berlaku.
