# Dividen investor

Aplikasi web untuk HP yang menampilkan rekap dividen investor dari laporan bulanan: total per investor, status BEP, pembagian di dalam grup, dan laba rugi tiap bulan. Hitungan dan tampilannya ditulis dalam Rust (Leptos) dan berjalan sebagai WebAssembly. Tidak ada server atau database.

## Data tidak ada di repo ini

Repo ini hanya berisi kode dan `data/contoh.json`, yang semua nama dan angkanya karangan. Saat build, data diambil dari sumber pertama yang ada:

1. Variabel `DATA_DIVIDEN`, diisi di pengaturan proyek Vercel.
2. `data/privat.json`, untuk di komputer sendiri. File ini diabaikan Git.
3. `data/contoh.json`.

Data ikut tertanam di hasil build, jadi situsnya harus terkunci: di Vercel, **Settings → Deployment Protection → Vercel Authentication → All Deployments**.

## Menambah laporan bulan baru

1. Tambahkan bulan itu di bagian `laporan`, dan perbarui angka di `harapan` dari hitungan terpisah.
2. Simpan JSON-nya ke variabel `DATA_DIVIDEN` di Vercel, lalu **Redeploy**.

Build menjalankan tes lebih dulu. Kalau angkanya tidak cocok dengan aturan dividen atau dengan `harapan`, build gagal dan versi lama tetap tayang.

## Susunan

| Folder | Isi |
|---|---|
| `data/` | Contoh bentuk data |
| `crates/core/` | Aturan dividen, porsi investor, BEP, format rupiah, dan tesnya |
| `app/` | Tampilan |

## Menjalankan di komputer

```sh
cargo install trunk --locked
cargo test
cd app && trunk serve
```

Font: Funnel Display (SIL Open Font License, lihat `app/public/fonts/LICENSE.txt`).
