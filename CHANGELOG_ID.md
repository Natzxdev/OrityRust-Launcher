<!-- Hanya satu versi. Tambahkan setiap perubahan versi ini di sini; kalau versi berganti, hapus isinya lalu tulis ulang untuk versi baru. -->

# Catatan Perubahan

## 0.0.2-beta

### Baru
- OrityPunchy, animasi orang pertama bawaan, mati secara bawaan: tangan terlihat memegang item, tiap jenis ayunan punya gerakan sendiri, dan tangan mengikuti langkah serta pukulan yang diterima. Ukuran dan posisi tangan serta item bisa diatur, di halaman File dan halaman Mods di dalam game.
- Advanced Ority Settings punya bagian sendiri dengan ring Ority: Animations, Effects, Details, Rendering, dan Extras, dengan sakelar untuk tiap efek partikel dan animasi, sakelar All, dan Biome Colors.

### Ditingkatkan
- Hasil katalog dan gambarnya dimuat lebih cepat.
- HP dengan OpenGL ES memperbarui tekstur bergerak 5 kali per detik, supaya FPS tidak terlalu turun.
- ZIP diagnostik dan kredit di game memakai nama OrityRust; atribusi Starling ada di Tentang > Pustaka.

### Diperbaiki
- HP dengan OpenGL ES: blok jadi hitam setelah sedetik (occlusion culling dimatikan di sana).
- Mode Performa tidak lagi membatalkan FPS Maks.
- Animasi dalam game yang dimatikan tetap mati setelah membuka pengaturan.
