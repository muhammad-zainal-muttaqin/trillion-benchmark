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
