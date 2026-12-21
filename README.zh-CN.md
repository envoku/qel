# qel

[English](README.md) | 简体中文

一个自包含的纯 Rust Git 实现，覆盖核心客户端、对象存储、索引、packfile 与 delta 链、wire protocol v0 **和 v2**，以及原生 SSH/HTTPS 传输层。仅引入字节级与传输层基础 crate：zlib 压缩（`flate2`/`zlib-rs`）、SHA-1/SHA-256（RustCrypto `sha1`/`sha2`）、CRC32（`crc32fast`）、TLS+HTTP（`ureq`+`rustls`）与 SSH（`russh`+`tokio`）。对象格式、协议协商与核心 Git 语义均在仓库内实现，无需安装 `curl`、`ssh` 或 OpenSSL。

## 与真实 Git 双向互通

- `qel` 读写的仓库（含 SHA-1 与 SHA-256 本地仓库）可通过 `git fsck --strict` 校验。
- 真实 `git` 可向 `qel daemon`、`qel upload-pack`、`qel receive-pack` 克隆、拉取与推送。
- `qel` 可通过 `git://`、SSH、HTTP(S) 与本地路径克隆、拉取与推送真实 Git 服务端（含 GitHub Smart HTTP v2）。
- 真实 `git` 可直接读取 `qel` 写入的 index、pack、reflog、stash、tag、`notes`、`replace` 与 cruft `.mtimes`。

## 一键安装

```sh
curl -fsSL https://raw.githubusercontent.com/envoku/qel/main/install.sh | sh
```

脚本自动识别 Linux/macOS (`x86_64`/`aarch64`)，下载最新 Release、校验 SHA-256、安装到 `~/.local/bin`（可通过 `QEL_INSTALL_DIR` 覆盖），并将 `qel` Agent Skill 安装到检测到的 skill 目录（`--no-skill` 可跳过）。

Windows 用户可直接从 [GitHub Releases](https://github.com/envoku/qel/releases) 下载 `x86_64-pc-windows-msvc.zip`。

内置离线 skill 安装命令：

```sh
qel install-skill            # 自动检测已存在的 agent skill 目录
qel install-skill --all      # 安装到全部 5 个常见目录
qel install-skill --dir DIR  # 安装到指定目录
```

## 从源码构建

```sh
cargo build --release
# 产物：target/release/qel
```

需要较新的 stable Rust 工具链（edition 2024）。

## 快速上手

```sh
qel init myrepo && cd myrepo
qel add file.txt
qel commit -m "first commit"
qel log --oneline
qel push https://github.com/me/repo.git main:main
```

### 命令概览

**Porcelain**

```
init add rm mv status commit log show diff branch tag checkout switch
restore reset merge cherry-pick revert rebase stash clean grep apply
format-patch describe blame annotate shortlog gc worktree bisect submodule
notes replace
```

**远端与协议**

```
clone fetch pull push remote ls-remote upload-pack receive-pack daemon
```

**Plumbing 与工具**

```
hash-object cat-file write-tree read-tree commit-tree update-ref
symbolic-ref rev-parse rev-list merge-base ls-files ls-tree config
reflog fsck count-objects pack-refs verify-pack index-pack unpack-objects
pack-objects merge-file for-each-ref check-ignore show-ref name-rev
mktag var credential install-skill
```

完整参数与兼容说明见 [docs/zh-CN/COMMANDS.md](docs/zh-CN/COMMANDS.md)。

## 已知边界

- **对象格式**：本地操作支持 SHA-1 与 SHA-256（`init --object-format=sha256`、index、tree、pack/idx v2）；线上协议 `object-format=sha256` 协商尚未广告。
- **工作区与属性**：`.gitattributes`（CRLF 规范化、smudge/clean 过滤器、LFS、diff driver）、`sparse-checkout` 以及 GPG/SSH 签名与验证尚未实现。
- **辅助索引与部分克隆**：`commit-graph`、`bitmap`、`multi-pack-index` 以及客户端 promisor 元数据尚未写入。
- **配置与 hooks**：已支持 `include.path`、`includeIf.gitdir:`/`gitdir/i:`、`-c key=val` 全局覆盖、`alias.<name>`（含 `!shell`）以及基础提交 hooks（`pre-commit`、`commit-msg`、`post-commit`，支持 `core.hooksPath`）；`safe.directory` 强制校验、服务端 hook 隔离与完整终端分页/配色尚未实现。
- **协议与服务端定位**：`receive-pack`（push）保持 v0（与 Git 一致）；服务端 v2 `filter` 支持 `blob:none` 与 `blob:limit=<N>`。`qel daemon` 提供无认证/无 TLS 的 `git://` 协议端点，定位不是多租户 Git 托管平台。
- **格式差异**：`show`/`for-each-ref` 在少数边缘场景下与 Git 输出略有差异。
- **Windows 安装脚本**：每次发版均在原生 Windows CI 构建并发布 `x86_64-pc-windows-msvc.zip`，但 `install.sh` 目前仅覆盖 Linux/macOS。

## 文档导航

- [docs/zh-CN/README.md](docs/zh-CN/README.md) — 中文文档总索引
- [docs/zh-CN/COMMANDS.md](docs/zh-CN/COMMANDS.md) — 命令参考与兼容说明
- [docs/zh-CN/ARCHITECTURE.md](docs/zh-CN/ARCHITECTURE.md) — 模块分层与内部实现
- [docs/zh-CN/PROTOCOL.md](docs/zh-CN/PROTOCOL.md) — wire protocol v0/v2 与传输层
- [docs/zh-CN/STORAGE.md](docs/zh-CN/STORAGE.md) — 磁盘格式（对象、pack/idx、index、refs、cruft）
- [docs/zh-CN/BENCHMARKS.md](docs/zh-CN/BENCHMARKS.md) — `qel v0.4.3` vs `git 2.56.1` 基准测试报告
- [CONTRIBUTING.md](CONTRIBUTING.md) — 贡献指南（英文）
- [SECURITY.md](SECURITY.md) — 安全说明（英文）
- [CHANGELOG.md](CHANGELOG.md) — 版本变更日志（英文）

## 许可证

采用双许可协议，任选其一：

- Apache License, Version 2.0（[LICENSE-APACHE](LICENSE-APACHE)）
- MIT license（[LICENSE-MIT](LICENSE-MIT)）
