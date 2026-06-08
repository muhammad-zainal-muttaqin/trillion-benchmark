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
