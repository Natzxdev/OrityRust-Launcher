<!-- Hanya satu versi. Tambahkan setiap perubahan versi ini di sini; kalau versi berganti, hapus isinya lalu tulis ulang untuk versi baru. -->

# Catatan Perubahan

## 0.0.2-beta.2

### Baru
- Mod store milik OrityRust meng-compile mod native satu per satu (arm64).
- OrityPunchy muncul di daftar mod sebagai paket bawaan (All Rights Reserved). Bisa dihapus seperti mod lain, dan belum bisa diaktifkan.
- Tujuh mod bawaan, mati sampai diaktifkan dan bisa dihapus seperti mod lain: Zoom (C), Freecam (F4), Fullbright, Dynamic Lights, Coordinates, No Break Particles, dan Inventory Sort.
- Tombol **Set** untuk Zoom (perbesaran, tahan atau toggle, halus), Freecam (kecepatan terbang), dan Coordinates (posisi pojok, arah hadap).
- Halaman Mods di dalam game juga menampilkan mod bawaan, lengkap dengan ON/OFF dan Settings.
- Tombol urut lebih besar: peti punya urut, kolom, baris, dan ambil semua; inventory punya taruh semua; inventory kreatif juga kebagian.
- Tombol di Pustaka Konten untuk memulihkan mod bawaan yang dihapus.
- Jendela compile lebih besar dan ada di tengah layar.

### Ditingkatkan
- Mod yang gagal di-compile dilewati dan dimatikan, dengan alasannya di kartu; mod lain tetap jalan.
- Build mod memakai ulang game yang sudah di-build untuk versimu.
- Halaman Mod tidak lagi menawarkan Modrinth (isinya mod Java). Shader dan resource pack tetap ada.

### Diperbaiki
- Logo pembuka launcher tidak lagi nyangkut lama saat HP sedang berat.
- Buka aplikasi atau tekan Play tidak lagi macet di HP yang lambat menutup proses lama.
- Menutup game saat loading tidak lagi memindahkan grafis ke OpenGL ES (FPS jauh lebih rendah). Kalau sudah terlanjur pindah, kembalikan Graphics API ke Vulkan di Video Settings.
- Animasi dalam game yang dimatikan lewat Pusat Kontrol tetap mati.
- Tombol Sembunyikan dan Mengunduh di jendela unduhan bisa ditekan.
