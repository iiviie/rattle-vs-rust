# How Rattle differs from Rust

This is from reading Rattle's source and documents at the commit that we pin. It quotes their claims as claims; what we measured is in the results.

## The main difference

A Rust compiler checks that a program follows the rules of its types and its borrows. Rattle's checks that a program **does what its contract says**, for every input, and then that the executable does what the program says.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
```

`requires` and `ensures` are propositions in AnTT, Rattle's proof assistant. They never run. A caller that can't prove `index < length` doesn't build, so the bounds check isn't needed at run time.

Proof languages such as Lean, Rocq and F\*, verifiers for Rust such as Verus, Creusot and Kani, and verified compilers such as CompCert each have a part of this. What is unusual is to have all of it in one tool: a systems language with Rust's syntax and borrow checker, a proof assistant for its contracts, and an optimizing backend that is itself proved, down to a model of x86 and Linux.

## What changes for the programmer

| | Rust | Rattle |
|---|---|---|
| `a + b` overflows | Panics in debug, wraps in release | You prove that it can't |
| `a[i]` is out of bounds | Panics | You prove that it can't |
| `unsafe` | The author promises that it is sound | It has to be proved |
| A value goes out of scope | It is dropped | An error, unless its type implements `Drop` |
| A panic | Unwinds by default | Aborts |
| Generics | Always compiled for each type | Can be compiled once, and specialized as an optimization |
| An `Ord` that isn't an order | Compiles | Its laws have to be proved |
| One type, two impls of a trait | Not allowed | Allowed, if they are named |
| Never panics, always ends | Can't be said | `#[never_panics]`, `#[total]` |
| `HashMap::new()` | SipHash with random keys | A faster hash with a fixed seed |

Rattle also has [a Rust dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md) for `.rs` files. There, overflows and bad indices panic, and there is nothing to prove by hand for most safe code. It shows only that a program is memory safe, not that it is right. Our benchmarks use this dialect, so that both compilers get the same file.

## What to know before trusting it

From [Rattle's own threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md), unless it says otherwise:

- **Skipping the proofs skips the safety.** There are no guarantees for a program that is built without proofs, "where even safe code can corrupt memory". The fast builds are the ones that skip them.
- **The front end is trusted, and has known miscompiles.** Proofs are about the compiler's intermediate form, so they hold for what the front end made of the source, even if that isn't what you wrote.
- **A verified program can still abort** when it runs out of stack or heap.
- **The `rattle` executable isn't itself verified,** though its backend's source is.
- **The proof checker is new.** No person has read its kernel line by line, and it has accepted false statements because of stale caches.
- **A server has to ask for `RandomState`.** [The dialect's README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md#comparisons) says that the default map can be made quadratic by whoever picks its keys. Rust's default resists that.

It is a research preview for x86-64 Linux only. There is no package registry, debugger line information, WebAssembly or release to download.

## Things we found interesting

- **It is bootstrapped from its proof assistant.** AnTT runs a small Rattle compiler written in AnTT, which compiles the real one. The last two builds have to match byte for byte.
- **AI agents wrote part of it.** [The threat model's details](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md) say so of AnTT's elaborator, in December 2026. Agents also attacked and audited most of the rest.
- **Its processor model boots Linux,** according to [the README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md#demos), and runs GCC, Python and Doom. We haven't tried that.
- **The speed claims are mostly goals.** "10x faster debug builds than Rust" and "less than 100ms from an edit to a binary" are in the README's list of goals.
