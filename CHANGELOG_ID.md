<!-- Hanya satu versi. Tambahkan setiap perubahan versi ini di sini; kalau versi berganti, hapus isinya lalu tulis ulang untuk versi baru. -->

# Catatan Perubahan

## 0.0.2-beta

### Baru
- OrityPunchy, animasi orang pertama bawaan: Segera hadir (dimatikan dulu).
- Advanced Ority Settings punya bagian sendiri dengan ring Ority: Animations, Effects, Details, Rendering, dan Extras, dengan sakelar untuk tiap efek partikel dan animasi, sakelar All, dan Biome Colors.

### Ditingkatkan
- Hasil katalog dan gambarnya dimuat lebih cepat.
- Layar loading memakai bar lurus yang terisi.
- HP dengan OpenGL ES memperbarui tekstur bergerak 5 kali per detik, supaya FPS tidak terlalu turun.
- ZIP diagnostik dan kredit di game memakai nama OrityRust; atribusi Starling ada di Tentang > Pustaka.

### Diperbaiki
- Popup "tidak ada tanggapan" saat loading dikurangi: sentuhan tetap dijawab, dan menu launcher bisa diketuk selagi gambarnya dimuat.
- Shader katalog yang belum bisa digambar game (shader API 0.2) sekarang diberi keterangan, bukan gagal dipasang.
- HP dengan OpenGL ES: blok jadi hitam setelah sedetik (occlusion culling dimatikan di sana).
- Mode Performa tidak lagi membatalkan FPS Maks.
- Animasi dalam game yang dimatikan tetap mati setelah membuka pengaturan.
