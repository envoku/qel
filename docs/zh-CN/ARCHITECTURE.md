# 架构设计

[English](../ARCHITECTURE.md) | 简体中文

`src/` 按自底向上的方式分层：基础原语 -> 存储层 -> 索引/引用 -> 算法 -> 命令 -> 线协议与传输层。

```
main.rs        入口：Unix 下恢复 SIGPIPE 默认行为，argv -> commands::dispatch
util.rs        hex、crc32 (crc32fast)、大端编解码、GitError、原子写文件
sha1.rs        SHA-1 封装（RustCrypto `sha1`）
zlib.rs        基于 `flate2`/`zlib-rs` 的 zlib 编解码；提供 `inflate`（返回已消费
               字节数）和 `deflate_loose_parts`（分两段零拷贝流式压缩）
```

## 对象层

```
object.rs      HashAlgo (Sha1/Sha256)、变长 Oid (20 或 32 字节)、ObjType、
               对象头 ("<type> <len>\0")、Commit/Tag/tree 编解码与 Ident 时间解析
pack.rs        pack + .idx v2 读写、EntryHeader 解析、OFS_DELTA/REF_DELTA 解析
               （含 thin pack 回调）、并行 delta 压缩、原样 pack-entry 复用
               (write_pack_mixed)、store_pack_bytes 与 write_idx_offsets
odb.rs         对象数据库：松散对象 + objects/pack/*.idx + info/alternates 链；
               Odb::locate/has 零解压查询、stream_loose_blob 流式输出、
               store_pack_inputs（复用优先）与 store_pack_fresh（--aggressive）
```

## 仓库状态层

```
config.rs      INI 解析与原地写回（保留注释）：支持 include.path、
               includeIf.gitdir:/gitdir/i:（带防循环）以及全局 -c key=val 覆盖
repo.rs        Repo::discover/.open（处理 bare、linked worktree 的 commondir、
               自动读取 extensions.objectformat 切换 SHA-1/SHA-256）、HEAD/symref、
               list_refs、TZif 本地时区解析
index.rs       index v2/v3/v4 读取（含 v4 前缀压缩）、v2/v3 写入、
               兼容 20/32 字节 OID 与非 Unix stat_matches/entry_from_stat
refs.rs        update_ref（loose 覆盖 packed）、reflog 追加、delete_ref、pack_refs
tree.rs        index -> 嵌套 tree（write-tree）、tree -> 扁平路径表、
               checkout_tree（含本地修改保护、symlink 与执行位）
```

## 算法层

```
revwalk.rs     按 commit-date 顺序遍历、reachable_objects 闭包、
               merge-base (PARENT1/2/STALE/RESULT)
revision.rs    rev_parse：hex 前缀（40/64 位）、^N、~N、^{type}、^{}、
               ^{/pattern}（含 !- 否定）、@{n}、@{u}/@{upstream}、:path
ignore.rs      .gitignore：**、字符类、仅目录、取反、嵌套覆盖与父目录传播
diff.rs        带成本上限保护的 Myers diff、统一 diff 输出、diff3 三方合并
worktree.rs    遵守 ignore 的工作区扫描、status 计算与工作区文件写入
```

## 命令与协议层

```
commands/mod.rs     全局选项（-C/-c/--git-dir）、alias.<name> 展开（含 !shell）、
                    内置 install-skill 子命令（include_str! 嵌入 SKILL.md）
commands/local.rs   本地 porcelain/plumbing（含 commit hooks、notes、replace、
                    log -S、grep -E/\|、bisect run、rebase -i/--rebase-merges、
                    submodule 全套、gc --aggressive/--cruft、cat-file 流式输出）
commands/remote.rs  clone（无 alternates 时走 hardlink/copy 快速路径）、fetch
                    （含 --depth/--unshallow、bare branch refspec）、pull、push
                    （fetch-first 拒绝与 --force-with-lease）、daemon
pktline.rs          4 位 hex 长度帧、0000 flush、0001 delim、0002 response-end
transport.rs        git://、ssh://、scp-like、http(s)://、file://；原生 SSH
                    (russh+tokio) 与 HTTP(S) (ureq+rustls，无 10 MiB 响应体限制)
protocol.rs         wire protocol v0/v2 双端：Smart HTTP v2 协商、ls-refs、
                    fetch（deepen/deepen-since/deepen-not/filter/object-info）、
                    upload-pack 与 receive-pack
```
