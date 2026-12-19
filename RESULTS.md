# Results

Made by `bench/report.py` from `results/raw`. Machines: AMD EPYC 7763 64-Core Processor; AMD EPYC 9V45 96-Core Processor; AMD EPYC 9V74 80-Core Processor; INTEL(R) XEON(R) PLATINUM 8573C; Intel(R) Xeon(R) 6975P-C.

## A program that prints one line

|  | Start to end, µs | Peak MiB | File, KiB | Stripped, KiB | Build, ms |
|---|--:|--:|--:|--:|--:|
| Rust debug | 812 | 2.1 | 4,431 | 329 | 57 |
| Rust release | 816 | 2.1 | 4,430 | 329 | 54 |
| Rust tuned | 799 | 1.9 | 1,885 | 282 | 2,226 |
| Rust checked | 799 | 1.9 | 1,885 | 282 | 2,214 |
| Rust checked, static | 508 | 1.0 | 2,814 | 1,130 | 2,428 |
| Rattle dev | 323 | 0.3 | 77 | 67 | 11 |
| Rattle O3 | 321 | 0.3 | 76 | 66 | 89 |

## Run time

Median milliseconds for one pass on the first machine, AMD EPYC 7763 64-Core Processor. Lower is better.

| Program | Rust debug | Rust release | Rust tuned | Rust checked | Rust checked, mimalloc | Rattle dev | Rattle O3 | Rattle O3, no checks |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| nbody | 809.12 | 47.12 | 50.82 | 50.70 | 50.88 | 85.31 | 74.51 | – |
| spectral | 443.38 | 57.18 | 46.78 | 47.56 | 47.69 | 109.01 | 57.57 | 48.73 |
| mandelbrot | 202.34 | 90.79 | 90.59 | 91.88 | 91.86 | 98.43 | 91.99 | 91.98 |
| fannkuch | 163.61 | 14.40 | 14.89 | 15.21 | 15.27 | 22.96 | 12.56 | 17.24 |
| sieve | 186.11 | 18.77 | 14.65 | 21.77 | 22.68 | 32.73 | 12.10 | 12.77 |
| matmul | 452.09 | 11.12 | 8.17 | 8.16 | 7.88 | 40.20 | 7.93 | 7.70 |
| sha256 | 684.32 | 69.38 | 61.37 | 60.26 | 60.12 | 101.56 | 58.29 | 57.70 |
| sort | 627.39 | 29.67 | 29.37 | 29.40 | 25.68 | 41.86 | 28.17 | – |
| quicksort | 308.00 | 71.06 | 71.01 | 71.07 | 72.45 | 77.24 | 74.16 | 68.76 |
| hashmap | 666.33 | 70.33 | 67.53 | 67.27 | 65.95 | 32.77 | 24.60 | – |
| samehash | 398.51 | 42.19 | 40.01 | 40.21 | 37.29 | 33.40 | 24.75 | – |
| btree | 244.82 | 66.67 | 64.65 | 64.34 | 62.82 | 59.39 | 47.95 | – |
| trees | 68.56 | 22.82 | 20.39 | 22.00 | 14.98 | 13.87 | 12.51 | – |
| strings | 29.51 | 7.35 | 6.72 | 6.60 | 6.81 | 6.31 | 4.32 | – |
| json | 73.55 | 16.82 | 16.03 | 16.22 | 12.31 | 14.21 | 9.99 | – |
| dispatch | 267.61 | 55.00 | 79.62 | 84.07 | 83.84 | 166.50 | 62.59 | – |
| threads | 251.09 | 58.92 | 47.66 | 46.88 | 47.72 | 59.12 | 53.10 | – |
| pathtrace | 260.85 | 42.50 | 40.77 | 40.74 | 40.85 | 48.97 | 40.55 | – |
| raster | 484.40 | 110.75 | 107.01 | 110.00 | 109.96 | 211.26 | 95.53 | 95.44 |
| ssr | 64.59 | 8.04 | 7.12 | 7.12 | 6.82 | 10.86 | 7.39 | – |
| vdom | 35.10 | 13.93 | 13.05 | 12.70 | 6.47 | 7.15 | 5.29 | – |

As a multiple of Rust checked, averaged over 3 machines (AMD EPYC 7763 64-Core Processor, AMD EPYC 7763 64-Core Processor, Intel(R) Xeon(R) 6975P-C). Rust checked does the same checks as Rattle's Rust dialect. Below 1 is faster than it.

| Program | Rust debug | Rust release | Rust tuned | Rust checked | Rust checked, mimalloc | Rattle dev | Rattle O3 | Rattle O3, no checks |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| nbody | 15.09 | 0.94 | 1.00 | 1.00 | 1.00 | 1.75 | 1.41 | – |
| spectral | 7.73 | 1.09 | 0.90 | 1.00 | 1.00 | 2.10 | 1.19 | 1.00 |
| mandelbrot | 2.07 | 0.99 | 0.98 | 1.00 | 1.00 | 1.12 | 1.03 | 1.03 |
| fannkuch | 9.70 | 0.92 | 0.97 | 1.00 | 1.00 | 1.45 | 0.84 | 1.08 |
| sieve | 6.08 | 0.86 | 0.71 | 1.00 | 1.02 | 1.36 | 0.64 | 0.65 |
| matmul | 49.03 | 1.31 | 1.01 | 1.00 | 0.92 | 4.77 | 0.94 | 0.91 |
| sha256 | 9.92 | 1.12 | 1.01 | 1.00 | 1.00 | 1.68 | 0.94 | 0.92 |
| sort | 20.02 | 1.00 | 1.00 | 1.00 | 0.88 | 1.39 | 0.97 | – |
| quicksort | 4.03 | 0.99 | 0.99 | 1.00 | 1.01 | 1.08 | 1.03 | 0.94 |
| hashmap | 9.57 | 1.07 | 1.01 | 1.00 | 1.00 | 0.46 | 0.36 | – |
| samehash | 10.11 | 1.03 | 0.99 | 1.00 | 0.95 | 0.82 | 0.62 | – |
| btree | 3.47 | 1.03 | 1.01 | 1.00 | 0.97 | 0.86 | 0.68 | – |
| trees | 3.09 | 1.06 | 0.93 | 1.00 | 0.67 | 0.63 | 0.57 | – |
| strings | 4.44 | 1.10 | 1.02 | 1.00 | 1.03 | 0.97 | 0.66 | – |
| json | 4.50 | 1.06 | 0.99 | 1.00 | 0.77 | 0.90 | 0.64 | – |
| dispatch | 2.88 | 0.64 | 0.95 | 1.00 | 0.99 | 1.49 | 0.73 | – |
| threads | 4.46 | 1.19 | 1.01 | 1.00 | 1.00 | 1.09 | 0.97 | – |
| pathtrace | 5.77 | 1.04 | 1.00 | 1.00 | 1.00 | 1.19 | 1.00 | – |
| raster | 4.07 | 1.00 | 0.98 | 1.00 | 1.00 | 1.83 | 0.87 | 0.87 |
| ssr | 8.99 | 1.14 | 0.95 | 1.00 | 1.03 | 1.58 | 0.95 | – |
| vdom | 2.75 | 1.11 | 1.02 | 1.00 | 0.52 | 0.57 | 0.43 | – |
| **Geometric mean** | **6.40** | **1.02** | **0.97** | **1.00** | **0.93** | **1.21** | **0.79** | **0.92** of 8 |

### Peak memory at run time

MiB, the whole process.

| Program | Rust debug | Rust release | Rust tuned | Rust checked | Rust checked, mimalloc | Rattle dev | Rattle O3 | Rattle O3, no checks |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| nbody | 2.1 | 2.0 | 1.8 | 1.8 | 2.6 | 0.3 | 0.3 | – |
| spectral | 2.1 | 2.1 | 1.9 | 1.9 | 2.8 | 0.3 | 0.3 | 0.3 |
| mandelbrot | 2.0 | 1.9 | 1.7 | 1.7 | 2.7 | 0.3 | 0.3 | 0.3 |
| fannkuch | 2.0 | 2.0 | 1.8 | 1.8 | 2.6 | 0.3 | 0.3 | 0.3 |
| sieve | 11.5 | 11.5 | 11.3 | 11.3 | 12.7 | 9.8 | 9.6 | 9.6 |
| matmul | 5.4 | 5.4 | 5.2 | 5.2 | 6.4 | 3.5 | 3.5 | 3.5 |
| sha256 | 18.0 | 18.0 | 17.7 | 17.8 | 18.6 | 16.1 | 16.1 | 16.1 |
| sort | 24.9 | 24.9 | 24.7 | 24.7 | 25.6 | 19.4 | 19.4 | – |
| quicksort | 17.2 | 17.2 | 17.1 | 17.1 | 18.0 | 15.4 | 15.4 | 15.4 |
| hashmap | 22.5 | 26.5 | 26.4 | 26.4 | 27.8 | 17.3 | 17.3 | – |
| samehash | 22.5 | 26.5 | 26.4 | 26.4 | 27.8 | 17.3 | 17.3 | – |
| btree | 12.6 | 12.6 | 12.5 | 12.5 | 12.9 | 9.8 | 9.8 | – |
| trees | 22.0 | 22.0 | 21.7 | 21.7 | 12.8 | 12.2 | 12.2 | – |
| strings | 2.6 | 2.7 | 2.5 | 2.5 | 4.7 | 1.1 | 1.2 | – |
| json | 22.6 | 23.0 | 22.8 | 22.8 | 22.3 | 21.0 | 21.0 | – |
| dispatch | 8.0 | 7.9 | 7.9 | 7.8 | 7.5 | 5.0 | 5.0 | – |
| threads | 2.3 | 2.2 | 2.1 | 2.1 | 2.8 | 0.3 | 0.3 | – |
| pathtrace | 2.5 | 2.3 | 2.2 | 2.2 | 3.4 | 0.6 | 0.6 | – |
| raster | 9.1 | 9.1 | 9.0 | 9.0 | 10.9 | 7.4 | 7.4 | 7.4 |
| ssr | 2.6 | 2.6 | 2.5 | 2.5 | 4.3 | 1.0 | 1.0 | – |
| vdom | 4.2 | 4.1 | 4.0 | 4.0 | 7.4 | 3.9 | 3.9 | – |


## Build time

Median milliseconds, on 2 machines.

### Clean build

|  | 1,114 lines | 5,514 lines | 22,014 lines |
|---|--:|--:|--:|
| cargo build | 395 | 1,288 | 4,790 |
| cargo build, no debug info | 324 | 1,061 | 3,953 |
| cargo check | 158 | 544 | 2,134 |
| cargo build --release | 590 | 2,257 | 8,705 |
| Rattle dev | 26 | 63 | 201 |
| Rattle dev, resident (`--incremental`) | 78 | 129 | 319 |
| Rattle O3 | 328 | 1,006 | 2,871 |

### Rebuild after changing one constant in one module

|  | 1,114 lines | 5,514 lines | 22,014 lines |
|---|--:|--:|--:|
| cargo build | 115.4 | 259.3 | 1,010.0 |
| cargo build, no debug info | 105.1 | 244.0 | 930.9 |
| cargo check | 48.0 | 125.5 | 553.4 |
| cargo build --release | 560.7 | 2,204.6 | 8,626.7 |
| Rattle dev | 25.8 | 62.6 | 206.3 |
| Rattle dev, resident (`--incremental`) | 5.5 | 12.2 | 35.8 |
| Rattle O3 | 324.7 | 1,004.2 | 2,877.2 |

### Peak memory of the largest compiler process, MiB

|  | 1,114 lines | 5,514 lines | 22,014 lines |
|---|--:|--:|--:|
| cargo build | 248 | 349 | 711 |
| cargo build, no debug info | 239 | 308 | 565 |
| cargo check | 207 | 248 | 404 |
| cargo build --release | 250 | 316 | 573 |
| Rattle dev | 53 | 73 | 150 |
| Rattle dev, resident (`--incremental`) | 183 | 217 | 363 |
| Rattle O3 | 146 | 205 | 385 |

### Executable, KiB

|  | 1,114 lines | 5,514 lines | 22,014 lines |
|---|--:|--:|--:|
| cargo build | 5,994 | 10,719 | 28,356 |
| cargo build, no debug info | 829 | 2,095 | 6,853 |
| cargo build --release | 518 | 745 | 1,549 |
| Rattle dev | 219 | 472 | 1,429 |
| Rattle O3 | 265 | 730 | 2,058 |


## Backend

An HTTP/1.1 server under 64 connections, on 2 machines, with the load on other cores.

Requests a second. Higher is better.

|  | text | json | lookup | page |
|---|--:|--:|--:|--:|
| Rust release | 144,370 | 69,931 | 147,217 | 25,820 |
| Rust tuned | 146,566 | 71,831 | 149,153 | 25,857 |
| Rust checked | 146,297 | 77,159 | 148,645 | 26,247 |
| Rust axum | 163,788 | 74,960 | 152,988 | 26,644 |
| Rattle dev | 145,108 | 63,832 | 144,346 | 16,429 |
| Rattle O3 | 145,423 | 78,110 | 147,031 | 26,532 |

The server's CPU time for each request, µs. Lower is better, and it holds even where the load generator is the limit.

|  | text | json | lookup | page |
|---|--:|--:|--:|--:|
| Rust release | 13.3 | 29.3 | 13.7 | 78.4 |
| Rust tuned | 13.2 | 28.5 | 13.5 | 78.5 |
| Rust checked | 13.3 | 26.5 | 13.4 | 77.0 |
| Rust axum | 12.1 | 27.4 | 13.2 | 75.7 |
| Rattle dev | 13.5 | 32.0 | 14.0 | 123.6 |
| Rattle O3 | 13.4 | 25.9 | 13.7 | 76.2 |

Latency at the median and at the 99th percentile, µs.

|  | text | json | lookup | page |
|---|--:|--:|--:|--:|
| Rust release | 218 / 528 | 922 / 1,750 | 334 / 732 | 2,450 / 5,300 |
| Rust tuned | 214 / 534 | 896 / 1,630 | 220 / 615 | 2,465 / 5,375 |
| Rust checked | 216 / 594 | 831 / 1,675 | 226 / 606 | 2,405 / 5,240 |
| Rust axum | 390 / 672 | 892 / 1,560 | 423 / 644 | 2,455 / 3,650 |
| Rattle dev | 215 / 488 | 1,005 / 2,095 | 422 / 864 | 3,910 / 9,030 |
| Rattle O3 | 219 / 532 | 813 / 1,850 | 240 / 697 | 2,410 / 5,285 |

|  | Idle MiB | Peak MiB | File, KiB | Build, s |
|---|--:|--:|--:|--:|
| Rust release | 3.7 | 9.6 | 4,523 | 0.27 |
| Rust tuned | 3.5 | 9.4 | 2,118 | 2.58 |
| Rust checked | 3.5 | 9.5 | 2,120 | 2.59 |
| Rust axum | 4.7 | 6.5 | 1,008 | 17.99 |
| Rattle dev | 1.9 | 14.4 | 308 | 0.02 |
| Rattle O3 | 1.9 | 14.4 | 301 | 0.41 |


## The page in a browser

A server-rendered page of 200 rows in headless Chrome, median ms on 2 machines.

|  | First byte | Last byte | First contentful paint | Load |
|---|--:|--:|--:|--:|
| Rust tuned | 0.28 | 2.30 | 48.00 | 20.95 |
| Rust checked | 0.30 | 1.65 | 48.00 | 20.48 |
| Rattle dev | 0.35 | 1.85 | 46.00 | 21.02 |
| Rattle O3 | 0.30 | 1.75 | 48.00 | 20.72 |
| Rust axum | 0.43 | 2.28 | 48.00 | 20.80 |

## zlib

MB/s of plain data, the geometric mean over the 12 files of Silesia, on 2 machines. Higher is better.

|  | compress-1 | compress-6 | compress-9 | decompress | Ratio at 6 |
|---|--:|--:|--:|--:|--:|
| zlib-rs | 235 | 62 | 30 | 592 | 3.076 |
| miniz | 161 | 24 | 15 | 409 | 3.112 |
| libdeflate | 198 | 93 | 51 | 890 | 3.139 |
| rattle-faster | 436 | 133 | 61 | 1,067 | 3.173 |
| rattle-assembly | 209 | 82 | 54 | 1,068 | 3.174 |
| rattle-lean-zip | 252 | 88 | 11 | 665 | 3.123 |


## Proof time

| Checked once | Seconds | Passed |
|---|--:|--:|
| `//library/core` | 395 | True |
| `//library/std` | 338 | True |

### Programs, after the library

|  | Seconds | Proved |
|---|--:|--:|
| `//tests/first_programs/bank` | 11.0 | True |
| `//tests/first_programs/word_frequency` | 7.9 | True |
| `//tests/programs/cat` | 5.2 | True |
| `//tests/programs/set/app` | 8.0 | True |
| `//tests/programs/counter` | 7.6 | True |
| `//tests/programs/vec/app` | 8.4 | True |

## Planted bugs

| Bug | Rust compiles it, with `-D warnings` | A quick test | Then at run time | Rattle builds it |
|---|--:|--:|--:|--:|
| none | yes | tests pass | right | yes |
| wrong comparison | yes | tests pass | wrong answer | **no** |
| one past the end | yes | tests pass | panics | **no** |
| skips elements | yes | tests pass | wrong answer | **no** |

