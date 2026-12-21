# 线协议与传输层（v0 / v2）

[English](../PROTOCOL.md) | 简体中文

`qel` 完整实现了 Git "smart" 线协议的客户端与服务端（v0 与 v2），并内置原生 HTTP(S) 与 SSH 传输层。

## 协议 v2 协商

- **`git://`**：客户端在服务请求 pkt-line 后附加 `\0\0version=2\0`；服务端通过 `PeekConn` 预读缓冲判断版本，回退 v0 时不丢失字节。
- **`http(s)://`**：请求携带 `Git-Protocol: version=2`。服务端返回的 `info/refs` 会先带 `# service=git-upload-pack\n0000` 前缀，`open_fetch_session` 跳过该前缀与 flush 后再识别 `version 2`，随后以无状态 POST 执行 `ls-refs` 与 `fetch`。
- **`ssh://`**：在远端环境变量设置 `GIT_PROTOCOL=version=2`。
- **回退机制**：若服务端未返回 `version 2`，客户端自动回退 v0（也可通过 `GIT_PROTOCOL=version=0` 固定版本）。

## v2 消息结构

- 服务端广告能力包含：`agent=…`、`ls-refs=unborn`、`fetch=shallow filter wait-for-done`、`server-option`、`object-format=sha1`、`object-info`。
- 请求格式为 `command=<name>` + 逐行能力 pkt-line + `0001` delim + 逐行参数 + `0000` flush。
- `fetch` 支持参数：`want`、`have`、`done`、`deepen`、`shallow`、`deepen-since`、`deepen-not`、`filter`（`blob:none`、`blob:limit=<N>`，支持 `k`/`m`/`g` 后缀）、`server-option`。
- `read_v2_fetch_response` 通过 `in_packfile` 状态机严格区分 `shallow-info`/`acknowledgments`/`wanted-refs` 与 `packfile` 数据段，遇到 `0002`（response-end）停止，遇到 `ERR ` 直接返回协议错误。
- HTTP v2 `fetch` POST 会显式校验 `status == 200`，避免将 HTTP 错误体误喂给 pkt-line 解析器。

## Shallow / Unshallow 行为

- **浅克隆**：`clone --depth N` 对齐 `git clone --depth N`，仅请求默认/指定分支 tip，并在建本地 ref 时过滤掉无对象的悬空引用。
- **`fetch --unshallow`**：客户端发送 `INFINITE_DEPTH (2147483647)`，将当前 shallow boundary 放进 `wants` 并移出 `haves`，确保服务端返回全部缺失祖先提交。
- 服务端 `deepen_depth` 使用 `saturating_add` 防止 `INFINITE_DEPTH` 溢出。

## 传输层

- **原生 HTTPS**：基于 `ureq` + `rustls`（`rustls-platform-verifier` 使用系统信任库），连接复用、支持环境变量代理；通过 `.with_config().limit(u64::MAX)` 解除 `ureq` 默认 10 MiB 响应体限制。
- **原生 SSH**：基于 `russh` + 单线程 `tokio` runtime 桥接同步 I/O；Unix 下支持 `ssh-agent`，各平台支持 `~/.ssh/id_*` 密钥与 `known_hosts`（accept-new，指纹变化硬拒绝），保留 `GIT_SSH`/`GIT_SSH_COMMAND` 覆盖。
- **本地路径**：`clone` 在源仓库无 `info/alternates` 时直接 `hard_link`（跨文件系统回退 `copy`）现有 packfile 与松散对象。
- **推送（`receive-pack`）**：保持协议 v0（与 Git 一致）；远端 tip 不在本地 ODB 时直接返回 `(fetch first)` 拒绝而非 `object not found`。
