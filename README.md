# Trillion Benchmark

Kumpulan benchmark performa lintas bahasa pemrograman, dimulai dari skenario
**nested loop 1 triliun iterasi** (komputasi `checksum += (i + j + k) & 1`,
diparalelkan ke seluruh logical core).

## Struktur

```
trillion-benchmark/
├── go/         # implementasi Go
├── rust/       # implementasi Rust
└── results/    # hasil & analisis benchmark per perbandingan bahasa
```

Setiap bahasa punya foldernya sendiri berisi source code & file build-nya
masing-masing (`go.mod`/`Cargo.toml`, dll). Hasil benchmark (angka, analisis,
source code snapshot) didokumentasikan terpisah di `results/`.

## Hasil

| Perbandingan | Ringkasan | Detail |
|---|---|---|
| Go vs Rust | Rust ~9.4x lebih cepat (auto-vectorization SIMD + loop unrolling oleh LLVM) | [results/go-vs-rust.md](results/go-vs-rust.md) |

## Menambah bahasa baru

1. Buat folder baru di root, mis. `zig/`, `c/`, `python/`, berisi implementasi
   skenario yang sama (triple nested loop, paralel ke `NumCPU` worker, akumulasi
   checksum yang sama agar hasil bisa diverifikasi: `checksum = N³ / 2` untuk N genap).
2. Jalankan benchmark dan catat hasilnya di file baru dalam `results/`
   (mis. `results/go-vs-zig.md`), mengikuti format yang sudah ada di
   `results/go-vs-rust.md` (setup, hasil per skala, speedup, analisis penyebab, source code).
3. Tambahkan baris baru ke tabel "Hasil" di README ini.
