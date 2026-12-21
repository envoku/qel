# Benchmarks

Performance comparison of `qel v0.4.3` against GNU git `2.56.1`
(`/usr/bin/git`), measured on identical repositories and workloads.

## Methodology

- Hardware/OS: Linux x86-64, warm filesystem cache.
- Read-only / history operations report `best of 3` wall-clock runs;
  write / clone operations are single runs.
- `qel` binary: `x86_64-unknown-linux-gnu` release build from GitHub Actions
  (codec is `flate2` on the `zlib-rs` backend, plus RustCrypto `sha1`/`sha2`
  and `crc32fast`).
- Primary repository: 301 commits with a churned multi-line file for
  delta/blame testing, packed via `git gc` before benchmarking.
- Secondary workload: a 20 MB compressible blob for `hash-object -w` and
  `cat-file -p`.
- Network tests run `git daemon` on `127.0.0.1`, cloning the same repository.

## Results (qel v0.4.3 vs git 2.56.1)

| Operation                | git 2.56.1 | qel v0.4.3 | Comparison          |
|--------------------------|-----------:|-----------:|---------------------|
| `status`                 |      10 ms |       9 ms | qel slightly faster |
| `add -A`                 |       7 ms |      10 ms | ~tie                |
| `diff`                   |       8 ms |       9 ms | tie                 |
| `log --oneline` (301)    |      12 ms |      15 ms | 1.25x               |
| `log -p -20`             |      10 ms |      17 ms | 1.7x                |
| `rev-list --all` (301)   |      10 ms |      14 ms | 1.4x                |
| `blame` (`churn.txt`)    |      18 ms |      24 ms | 1.3x                |
| `checkout` (2 switches)  |      27 ms |      31 ms | 1.15x               |
| `hash-object -w` (20 MB) |     355 ms |     247 ms | qel 1.44x faster    |
| `cat-file -p` (20 MB)    |      24 ms |      15 ms | qel 1.60x faster    |
| `fsck` (301 commits)     |      44 ms |      61 ms | 1.39x               |
| `gc --aggressive`        |     308 ms |     155 ms | qel 1.99x faster    |
| `index-pack`             |      27 ms |       8 ms | qel 3.38x faster    |
| `clone` (local)          |      59 ms |      52 ms | qel 1.13x faster    |
| `clone` via `git://`     |     171 ms |     117 ms | qel 1.46x faster    |
| `clone --depth=50`       |     173 ms |     106 ms | qel 1.63x faster    |

Note: all rows except `clone` (local) were measured on `v0.4.2`; `clone`
(local) improved from `186 ms` (`v0.4.2`) to `52 ms` (`v0.4.3`) after adding
the hardlink/copy fast path (vs `git 2.56.1` at `59 ms`, 903 objects,
`git fsck --strict` clean).

## Key optimizations applied

| Area | Before | After |
|---|---|---|
| `cat-file -p` (20 MB loose blob) | 107 ms (full-buffer inflate) | **15–16 ms** — streamed directly to stdout via `ZlibDecoder` + `BufWriter` |
| `Odb::has()` / `cat-file -e` | full object decompression | **zero inflate** via `Odb::locate()` |
| `Odb::write_with_oid()` | concatenated header+body copy | streamed via `zlib::deflate_loose_parts()` |
| `clone` (local) | 186 ms (inflate + re-deltify all objects) | **52 ms** — hardlink/copy packfiles and loose objects directly (when no alternates) |
| `pack::deltify_chunk()` | unbounded / loose ratios | skip >16 MiB objects, 3x/4x size ratios, early exit on >87.5% deltas |
| `index-pack` | ~31 s (early codec era) | **8 ms** — verbatim pack storage with offsets-based idx |

## Correctness checks

- `git fsck --strict` passes on repositories produced by `qel clone`
  (local and `git://`), `qel gc --aggressive`, `qel gc --cruft`,
  `qel rebase -i`, `qel rebase --rebase-merges`, and
  `qel init --object-format=sha256` + `qel commit`.
- `qel clone --depth 1` verified against real GitHub HTTPS remotes
  (Smart HTTP v2 negotiation and responses >10 MiB).

## Remaining gaps

- Small history commands (`log -p -20`, `rev-list --all`, `fsck`) are
  1.25x–1.7x behind `git 2.56.1`, largely due to startup overhead and lack
  of auxiliary indexes (`commit-graph`, reachability bitmaps, `.rev` files).
- `pack-objects` on large loose inputs uses a simpler delta search than
  Git's size-bucketed multi-window search.
