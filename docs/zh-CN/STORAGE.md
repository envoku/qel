# 磁盘格式说明

[English](../STORAGE.md) | 简体中文

本文说明 `qel` 如何读写 `$GIT_DIR` 中的各类产物。格式遵循 Git 上游 `Documentation/gitformat-*.txt`，仅在需要时标注差异。

## 对象（`objects/`）

```
payload = "<type> <size>\0" <raw>           # type ∈ blob|tree|commit|tag
oid     = SHA-1(payload) 或 SHA-256(payload)
file    = objects/<oid[0:2]>/<oid[2:]>      # zlib(payload)，Unix 权限 0444
```

- 写入使用原子操作（临时文件 + rename），并采用 `zlib::deflate_loose_parts` 分段压缩避免大对象整块拷贝。
- 读取优先查松散对象，再查 `objects/pack/*.idx`，最后递归查 `info/alternates`。
- tree 条目格式为 `<octal mode> <name>\0<20 或 32 字节 oid>`，随当前仓库 `extensions.objectformat` 动态切换。
- `cat-file -p` 对松散 blob 使用 `ZlibDecoder` + `BufWriter` 流式直写 stdout，避免大文件整块解压进内存。

## Pack 文件（`objects/pack/pack-*.{pack,idx,mtimes}`）

```
pack  = "PACK" u32(version=2) u32(count) entry* checksum
entry = varint(type|size) [ofs-varint | ref-oid] zlib(data)
        type: 1=commit 2=tree 3=blob 4=tag 6=OFS_DELTA 7=REF_DELTA
idx   = "\377tOc" u32(2) fanout[256] oids crc32s offsets [u64-ext] pack-sum idx-sum
```

- 读取器同时解析 `OFS_DELTA` 与 `REF_DELTA`（支持 thin pack 回调解析基对象）。
- 写入器支持并行 `OFS_DELTA` 压缩（跳过 `>16 MiB` 超大对象、收紧尺寸比门槛并支持高压缩率早停）与原样 pack-entry 复用（`write_pack_mixed`）。
- `.idx` 写出为 v2 格式，含 fanout 与 64 位大偏移表，末尾校验位跟随仓库哈希长度（20 或 32 字节）。
- `gc --cruft` 将不可达松散对象打包为独立 cruft pack，并按 `MTME` v1 格式写出伴生 `.mtimes` 文件（magic `MTME`、version `1`、hash_id `1`、排序后的对象 `u32` mtime、pack checksum 与自身校验和）。

## 索引（`index`）

```
hdr   = "DIRC" u32(version) u32(entries)
entry = ctime mtime dev ino mode uid gid size oid flags [ext-flags] path [pad]
        v4: path 采用 (strip-len varint + suffix) NUL 结尾前缀压缩
```

- 读取支持 v2、v3（`skip-worktree`、`intent-to-add`）、v4（前缀压缩）与 `TREE` cache 扩展。
- 写入使用 v2；当任一条目含扩展标志时升级为 v3。
- 完整保留冲突暂存区 stage（0/1/2/3），可被真实 `git status` / `ls-files -u` 识别。
- 末尾校验位支持 SHA-1（20 字节）与 SHA-256（32 字节）。

## 引用与辅助命名空间

- 支持松散引用、符号引用（`ref: <target>`）与 `packed-refs`（含 `^` peel 行），松散引用优先覆盖打包引用。
- reflog 按 `<old> <new> <ident>\t<msg>` 追加写入。
- `notes` 存储在 `refs/notes/commits` 的 Git tree 中。
- `replace` 存储在 `refs/replace/<oid>`。
- `bisect` 使用 `refs/bisect/<term>-<oid>` 及 `BISECT_START`/`BISECT_TERMS`/`BISECT_LOG`/`BISECT_RUN`。
- `rebase` 使用与 Git 兼容的 `rebase-merge/` 状态目录。

## 配置

支持标准 INI 语法（`[section]`、`[section "sub"]`、多值键、`#`/`;` 注释、引号字符串），并支持：

- `include.path`
- `includeIf.gitdir:<pat>` 与 `includeIf.gitdir/i:<pat>`（带防循环深度限制）
- 命令行全局 `-c key=val` 覆盖（最高优先级）
- 原地修改时保留现有布局与注释
