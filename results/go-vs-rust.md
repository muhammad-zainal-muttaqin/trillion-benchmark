# Benchmark: Go vs Rust — Nested Loop 1 Triliun Iterasi

## Setup

- **Komputasi**: triple nested loop `i, j, k` (masing-masing `0..N-1`), akumulasi `checksum += (i + j + k) & 1`
- **Paralelisasi**: outer loop `i` dipecah ke 12 worker (goroutine di Go, `std::thread::scope` di Rust)
- **Hardware**: AMD Ryzen 5 6600H (6 core / 12 thread, base clock 3.3 GHz, L2 3MB, L3 16MB)
- **OS**: Windows 10 IoT Enterprise LTSC 2021 (10.0.19044)
- **Worker count**: 12 (mengikuti `runtime.NumCPU()` / `thread::available_parallelism()` — jumlah logical processor)
- **Build**: Go default (`go run`), Rust release (`cargo run --release`, `opt-level = 3`, `lto = true`)
- **Verifikasi korektnes**: untuk `N` genap, `checksum = N³ / 2` (parity `(i+j+k)&1` selalu separuh genap/separuh ganjil) — terpenuhi di semua run, kedua bahasa

## Hasil

### Skala 1 miliar iterasi (N = 1000, 5 run)

| Run | Go | Rust |
|---|---|---|
| 1 | 62.93ms | 7.05ms |
| 2 | 63.24ms | 7.62ms |
| 3 | 62.37ms | 7.69ms |
| 4 | 64.99ms | 5.81ms |
| 5 | 60.00ms | 5.50ms |
| **Rata-rata** | **62.71ms** | **6.73ms** |

Checksum: `500.000.000` (✓ di semua run)

### Skala 1 triliun iterasi (N = 10000, 3 run)

| Run | Go | Rust |
|---|---|---|
| 1 | 1m 03.24s | 7.75s |
| 2 | 1m 05.13s | 6.48s |
| 3 | 1m 04.99s | 6.27s |
| **Rata-rata** | **1m 04.45s** | **6.83s** |

Checksum: `500.000.000.000` (✓ di semua run)

## Speedup

| Skala | Speedup Rust vs Go |
|---|---|
| 1 miliar | 9.32x |
| 1 triliun | 9.43x |

Rasio konsisten di kedua skala (selisih jumlah iterasi 1000x) → faktor speedup adalah **konstanta intrinsik**, bukan efek ukuran data atau overhead runtime.

## Penyebab (terverifikasi via assembly)

Disassembly inner loop Rust (`rustc -O --emit=asm`) menunjukkan LLVM meng-auto-vectorize loop `k`:

```asm
movdqa  %xmm5, %xmm7
paddq   %xmm6, %xmm7      ; i+j+k, 2 lane 64-bit sekaligus (SSE2 xmm)
pand    %xmm1, %xmm7      ; & 1, 2 lane sekaligus
paddq   %xmm7, %xmm3      ; akumulasi checksum, 2 lane sekaligus
paddq   %xmm2, %xmm6      ; k += 4 (loop unroll 4x)
```

→ tiap thread Rust memproses beberapa nilai `k` per instruksi (SIMD SSE2) plus loop unrolling 4x. Compiler `gc` Go tidak melakukan optimisasi setara, dan Go tidak punya jalur SIMD eksplisit yang portable tanpa assembly tangan.

Kontribusi GC dan goroutine scheduler diuji dan terbukti **tidak signifikan** — alokasi di hot loop minimal, dan goroutine hanya dibuat 12x per run (bukan per iterasi).

## Throughput

| | Go | Rust |
|---|---|---|
| Iterasi/detik (1 triliun) | ~15.5 miliar | ~146 miliar |

## Source Code

### `go/main.go`

```go
package main

import (
	"fmt"
	"runtime"
	"sync"
	"time"
)

func main() {
	const N = 10000
	const runs = 3

	workers := runtime.NumCPU()
	chunk := (N + workers - 1) / workers

	var total time.Duration
	var checksum uint64

	for r := range runs {
		start := time.Now()

		partials := make([]uint64, workers)
		var wg sync.WaitGroup

		for w := range workers {
			lo := w * chunk
			hi := min(lo+chunk, N)
			if lo >= hi {
				continue
			}
			wg.Add(1)
			go func(idx, lo, hi int) {
				defer wg.Done()
				var sum uint64
				for i := lo; i < hi; i++ {
					for j := range N {
						for k := range N {
							sum += uint64((i + j + k) & 1)
						}
					}
				}
				partials[idx] = sum
			}(w, lo, hi)
		}
		wg.Wait()

		checksum = 0
		for _, p := range partials {
			checksum += p
		}

		elapsed := time.Since(start)
		total += elapsed

		fmt.Printf("Run %d: checksum=%d waktu=%s\n", r+1, checksum, elapsed)
	}

	fmt.Println("Total iterasi per run:", uint64(N)*uint64(N)*uint64(N))
	fmt.Println("Workers:", workers)
	fmt.Println("Rata-rata waktu eksekusi:", total/runs)
}
```

### `rust/src/main.rs`

```rust
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    const N: u64 = 10000; // 10000^3 = 1,000,000,000,000
    const RUNS: u32 = 3;

    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let chunk = (N as usize).div_ceil(workers);

    let mut total = Duration::ZERO;

    for r in 1..=RUNS {
        let start = Instant::now();

        let checksum: u64 = thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .filter_map(|w| {
                    let lo = (w * chunk) as u64;
                    let hi = ((w + 1) * chunk).min(N as usize) as u64;
                    if lo >= hi {
                        return None;
                    }
                    Some(scope.spawn(move || {
                        let mut sum: u64 = 0;
                        for i in lo..hi {
                            for j in 0..N {
                                for k in 0..N {
                                    sum += (i + j + k) & 1;
                                }
                            }
                        }
                        sum
                    }))
                })
                .collect();

            handles.into_iter().map(|h| h.join().unwrap()).sum()
        });

        let elapsed = start.elapsed();
        total += elapsed;

        println!("Run {}: checksum={} waktu={:?}", r, checksum, elapsed);
    }

    println!("Total iterasi per run: {}", N * N * N);
    println!("Workers: {}", workers);
    println!("Rata-rata waktu eksekusi: {:?}", total / RUNS);
}
```

### `rust/Cargo.toml`

```toml
[package]
name = "rust-trillion"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "rust-trillion"
path = "src/main.rs"

[profile.release]
opt-level = 3
lto = true
```

## Kesimpulan

Untuk **hot-loop numerik ketat** (aritmatika sederhana, akses memori minimal), Rust + LLVM unggul ~9.4x dibanding Go pada paralelisasi yang setara — didorong oleh auto-vectorization (SIMD) dan loop unrolling yang dilakukan LLVM, yang tidak dimiliki compiler Go. Gap ini **spesifik untuk workload compute-bound** seperti ini (numerical kernel, simulation, image/signal processing, parsing berat) — untuk workload I/O-bound (network service, API, database access), perbedaannya jauh lebih kecil atau tidak relevan.
