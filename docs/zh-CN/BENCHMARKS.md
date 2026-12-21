# 基准测试报告

[English](../BENCHMARKS.md) | 简体中文

同机对比 `qel v0.4.3` 与 GNU git `2.56.1`（`/usr/bin/git`）在相同仓库与负载下的耗时。

## 测试方法

- 环境：Linux x86-64，热文件系统缓存。
- 只读与历史遍历命令取 `best of 3` 墙钟耗时；写操作与克隆命令为单次实测。
- `qel` 二进制：GitHub Actions 构建的 `x86_64-unknown-linux-gnu` release 包（`flate2`/`zlib-rs`、RustCrypto `sha1`/`sha2`、`crc32fast`）。
- 主仓库：301 个提交，包含一个持续变更的多行文本文件（用于 delta/blame 压测），测前先执行 `git gc`。
- 大对象测试：20 MB 可压缩 blob（`hash-object -w`、`cat-file -p`）。
- 网络测试：本机 `127.0.0.1` 启动 `git daemon`。

## 结果（`qel v0.4.3` vs `git 2.56.1`）

| 操作 | `git 2.56.1` | `qel v0.4.3` | 对比 |
|---|---:|---:|---|
| `status` | 10 ms | **9 ms** | qel 略快 |
| `add -A` | **7 ms** | 10 ms | ~持平 |
| `diff` | **8 ms** | 9 ms | 持平 |
| `log --oneline` (301) | **12 ms** | 15 ms | 1.25x |
| `log -p -20` | **10 ms** | 17 ms | 1.7x |
| `rev-list --all` (301) | **10 ms** | 14 ms | 1.4x |
| `blame` (`churn.txt`) | **18 ms** | 24 ms | 1.3x |
| `checkout` (2 switches) | **27 ms** | 31 ms | 1.15x |
| `hash-object -w` (20 MB) | 355 ms | **247 ms** | **qel 快 1.44x** |
| `cat-file -p` (20 MB) | 24 ms | **15 ms** | **qel 快 1.60x** |
| `fsck` (301 commits) | **44 ms** | 61 ms | 1.39x |
| `gc --aggressive` | 308 ms | **155 ms** | **qel 快 1.99x** |
| `index-pack` | 27 ms | **8 ms** | **qel 快 3.38x** |
| `clone` (local) | 59 ms | **52 ms** | **qel 快 1.13x** |
| `clone` (`git://`) | 171 ms | **117 ms** | **qel 快 1.46x** |
| `clone --depth=50` | 173 ms | **106 ms** | **qel 快 1.63x** |

说明：除 `clone` (local) 外其余行测于 `v0.4.2`；`clone` (local) 在 `v0.4.3` 引入 hardlink/copy 快速路径后从 `186 ms` 降至 **`52 ms`**（对比 `git 2.56.1` `59 ms`，903 objects，`git fsck --strict` 通过）。

## 关键优化记录

| 领域 | 优化前 | 优化后 |
|---|---|---|
| `cat-file -p`（20 MB 松散 blob） | 107 ms（整块解压） | **15–16 ms** — `ZlibDecoder` + `BufWriter` 流式直写 stdout |
| `Odb::has()` / `cat-file -e` | 整对象解压后丢弃 | **零解压**（`Odb::locate()`） |
| `Odb::write_with_oid()` | 拼接 header+body 复制 | `zlib::deflate_loose_parts()` 分段流式压缩 |
| `clone` (local) | 186 ms（全量解压重 deltify） | **52 ms** — 无 alternates 时直接 hardlink/copy pack 与松散对象 |
| `pack::deltify_chunk()` | 宽松尺寸比/无早停 | 跳过 `>16 MiB` 对象、3x/4x 尺寸比门槛、>87.5% 压缩率提前退出 |
| `index-pack` | ~31 s（早期自研 codec） | **8 ms** — 原样存储 pack + 偏移表写 `.idx` |

## 正确性校验

- `qel clone`（local 与 `git://`）、`qel gc --aggressive`/`--cruft`、`qel rebase -i`/`--rebase-merges`、`qel init --object-format=sha256` + `commit` 产出的仓库均通过 `git fsck --strict`。
- 已针对真实 GitHub HTTPS 远端实测 `qel clone --depth 1`（Smart HTTP v2 协商与 `>10 MiB` 响应体）。

## 当前差距

- 小型历史命令（`log -p -20`、`rev-list --all`、`fsck`）仍比 `git 2.56.1` 慢 1.25x–1.7x，主要来自启动开销以及缺少 `commit-graph`/bitmap/`.rev` 等辅助索引。
- 大规模松散对象的 `pack-objects` 仍采用相对简化的 delta 搜索策略。
