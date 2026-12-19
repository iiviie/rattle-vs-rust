# Rattle vs Rust

[Rattle](https://github.com/anthropics/rattle) is Anthropic's research-preview language: close to Rust, but a program can carry a proof that it does what it should. We built its compiler from source and measured it against Rust 1.99, with the same source files for both.

**In short:** Rattle compiles much faster than Rust, and its programs are about as fast at number crunching and faster when they allocate a lot. As a web backend there is no difference. These are its builds that skip the proofs, and [Rattle makes no safety guarantee for those](docs/how-rattle-differs.md#what-to-know-before-trusting-it).

## The numbers

Lower is better, except for requests and MB/s. [All results](RESULTS.md), and [the raw data](results/raw).

| | Rust | Rattle |
|---|--:|--:|
| **Build**, 22,014 lines, debug, clean | 4,790 ms (3,953 without debug info) | **201 ms** |
| Rebuild after a small edit | 1,010 ms (553 for `cargo check`) | **206 ms**, or **36 ms** with its resident compiler |
| Optimized build, clean | 8,705 ms | **2,871 ms** |
| Compiler's peak memory, debug | 711 MiB | **150 MiB** |
| **Run time**, 21 programs, Rust with checks = 1 | 1.00 | **0.79** |
| The same, if Rust uses mimalloc | 0.93 | **0.79** |
| 13 that mostly compute | 1.00 | 0.95 |
| 8 that mostly allocate | 1.00 | **0.59** |
| **Hello world**, start to end | 799 µs (508 static) | **321 µs** |
| Hello world, peak memory | 1.9 MiB (1.0 static) | **0.3 MiB** |
| Hello world, stripped file | 282 KiB (1,130 static) | **66 KiB** |
| **Backend**, JSON route | 77,159 requests/s | 78,110 requests/s |
| Backend, HTML route | 26,247 requests/s | 26,532 requests/s |
| Backend, peak memory | **9.5 MiB** | 14.4 MiB |
| **Frontend**, server-rendered page, load in Chrome | 20.5 ms | 20.7 ms |
| **Rendering**, software 3D, 30 frames at 720p | 110 ms | **96 ms** |
| Rendering, path tracer | 40.7 ms | 40.6 ms |
| **zlib** level 6, against zlib-rs | 62 MB/s | **133 MB/s**, and smaller |
| zlib decompression, against zlib-rs | 592 MB/s | **1,067 MB/s** |

## What we learned

**Its goal of 10x faster debug builds holds here.** It was about 20x faster than Rust without debug info, which Rattle doesn't write either. Less than 100 ms from an edit to a binary holds too, if its compiler stays running.

**Its backend keeps up with LLVM.** Where programs mostly compute, the two are close. Rust wins clearly at `nbody` (Rattle takes 1.41x as long) and `spectral` (1.19x). Rattle wins clearly at `sieve` (0.64x) and `dispatch` (0.73x).

**It is furthest ahead where programs allocate.** Its own allocator explains some of that, since Rust gains too when it gets a similar one. The largest win, `hashmap` at 0.36x, is partly a weaker default hash. With one hasher in both, it is 0.62x.

**Dropping the run-time checks gained almost nothing.** Proofs let Rattle leave out bounds and overflow checks. In the 8 programs that we wrote both ways, that made 1% of difference on average. The proofs' advantage is being right, not speed.

**The language made no difference to this web server.** Requests a second and CPU time for each request were about the same on all four routes. Rattle's server started with less memory and peaked with more.

**Rattle's zlib beat libdeflate, by less than they report.** We saw 1.10x and 1.32x on two machines for decompression. [Their README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md#demos) says about 1.5x, on another machine and in a preliminary benchmark.

## What the proofs buy

This is Rattle's real advantage, and it has nothing to do with speed. We wrote [two small functions](bench/proved) in both languages, a filter and a search, and planted one bug at a time.

| Bug | Rust compiles it, with `-D warnings` | A quick test | In use | Rattle builds it |
|---|---|---|---|---|
| None | yes | passes | right | yes, in 4.1 s |
| `<=` in place of `<` | yes | passes | wrong answer | **no** |
| Reads one past the end | yes | passes | panics | **no** |
| Skips every other item | yes | passes | wrong answer | **no** |

Each time, Rattle named the line that it couldn't prove. We made the quick test weak on purpose, and a thorough one would find these bugs too. The difference is that a proof covers every input, without anyone having to think of it.

It has a price:

- **More to write.** The Rattle crate is 104 lines, many of them imports, and the same functions are 22 lines of Rust. It comes from Rattle's own guide for AI models.
- **More time.** Each check took 3 to 4 seconds, and Rust rebuilt its version in 0.08. Checking Rattle's standard library takes about 12 minutes on 4 cores, once. Six of Rattle's sample programs then took 5 to 11 seconds each.
- **More to trust.** The contract has to say what you meant, and [the tools have known holes](docs/how-rattle-differs.md#what-to-know-before-trusting-it).

## Is the comparison fair?

- **Same source.** All 21 programs and the server are one `.rs` file for both compilers, and their answers match on every machine.
- **Same checks.** "Rust" above is at `-O3` with fat LTO, one codegen unit, `panic=abort`, AVX2 and overflow checks, as Rattle has them. Plain `--release` is in the results, and comes out about the same.
- **Generated code for builds.** The programs for the build times are up to 200 similar modules. Real projects, with macros and dependencies, may differ.
- **Shared machines.** We used GitHub's 4-core runners, which vary. Both languages take turns on one machine, and we compare only within it.
- **No proofs in these times.** Proved builds take seconds to minutes, as above.
- **No frontend in the browser.** Rattle has no WebAssembly target, so we measured server-rendered HTML, a virtual DOM diff and software rendering.

## Reproduce it

It needs only a GitHub account. `toolchain` builds Rattle's compiler from source on free runners in about three hours, and its last two stages came out identical, byte for byte. `bench` takes that run's number and measures both languages.

```bash
gh workflow run toolchain.yml
gh workflow run bench.yml -f toolchain_run=RUN_ID
```

Read more on [how Rattle differs from Rust](docs/how-rattle-differs.md).

This is independent of Anthropic's Rattle team. It was made with Claude, Anthropic's model, which also wrote the benchmarks. Rattle is pinned to commit `3237c14`.
