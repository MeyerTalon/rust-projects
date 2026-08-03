# benchmarking

Benchmarks Rust against other languages on the same tasks: how long each
implementation takes to compile, how long it takes to run, and the total
time from a cold start (compile + run). Every implementation is a
straightforward, idiomatic solution in each language — no language gets a
custom-tuned "unfair" version of the algorithm.

## Usage

Run from inside this directory:

```sh
cargo run --release --                          # all languages, all tasks
cargo run --release -- --languages rust,python   # just these languages
cargo run --release -- --tasks fibonacci,sorting # just these tasks
cargo run --release -- --runs 5                  # repeat each run 5x, report the min
cargo run --release -- --output json > out.json  # machine-readable output on stdout
cargo run --release -- --list                    # show available languages/tasks
```

`--languages` and `--tasks` accept a comma-separated list of ids or the
literal `all` (the default). Progress messages go to stderr, so `--output
json` on stdout can be piped or redirected without interference.

A language that isn't installed is reported as `unavailable` and skipped
rather than failing the run — useful since not every machine has every
toolchain.

## Tasks

| id | what it does | parameters |
|---|---|---|
| `count` | sum integers 1..N in a loop | N = 100,000,000 |
| `fibonacci` | naive recursive Fibonacci (no memoization) | n = 32 |
| `matrix_multiply` | multiply two N×N integer matrices, naive triple loop | N = 150 |
| `prime_sieve` | Sieve of Eratosthenes | limit = 10,000,000 |
| `sorting` | generate N pseudo-random integers, sort with the language's standard sort | N = 500,000 |
| `mandelbrot` | escape-time Mandelbrot set over a grid | 300×300, max 500 iterations |

Every task prints a single checksum integer as its last line of output.
The runner treats Rust's checksum as the reference for each task and
compares every other language's checksum against it — if a language's
"correct-looking" implementation doesn't produce numerically identical
output, it's flagged as `MISMATCH` rather than silently reported as fast.
(`sorting`'s checksum is a position-weighted sum mod 1e9+7, so it actually
verifies the data got sorted rather than just checking a sum that would be
invariant under sorting; `count`, `matrix_multiply`, and `sorting` use only
integer arithmetic bounded well under 2^53 so the checksum comparison holds
exactly even in JavaScript's float64 numbers.)

## Languages

Rust, C, C++, Python, JavaScript (Node), Java — chosen because they're all
installed and testable on this machine. `src/model.rs` is the extension
point: add a `Language` entry plus a `tasks/<task>/<new-lang>/` source file
per task to add another language.

## How timing works

For each (task, language) pair the runner:

1. Compiles the source (skipped for Python/JavaScript, which are
   interpreted) and times the compile.
2. Runs the program once, untimed, as a warm-up. On macOS a freshly
   compiled, unsigned binary can pay a one-time OS validation cost on its
   *first* launch that has nothing to do with the program's real
   performance — the warm-up absorbs that before anything is measured.
3. Runs the program `--runs` times (default 1) and records the minimum,
   which is the standard way to reduce scheduler/noise skew in
   microbenchmarks.

`total time` = compile time + minimum run time, i.e. the time from a cold
checkout to a finished run.

## Layout

```
benchmarking/
  src/            the CLI runner (this crate)
  tasks/<task>/<language>/   one source file per task per language
  build/          compiled binaries/.class files (gitignored, created on demand)
```
