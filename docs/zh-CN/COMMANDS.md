# 命令参考

[English](../COMMANDS.md) | 简体中文

调用方式与 Git 一致：`qel [-C <path>] [-c <key>=<value>] [--git-dir=<dir>] <command> [<args>]`。

## 全局选项

- `-C <path>`：执行前切换到指定工作目录。
- `-c <key>=<value>`：设置本次命令生效的最高优先级配置覆盖（如 `credential.helper`、`user.name`、`user.email`）。
- `--git-dir=<dir>` / `--git-dir <dir>`：指定 Git 目录。
- `--version` / `-V` / `version`：打印 `qel version 2.43.0-compatible`。
- `--help` / `-h` / `help`：列出全部受支持命令。

## Porcelain 命令

| 命令 | 说明与关键支持项 |
|---|---|
| `init` | 初始化仓库，支持 `--bare`、`-b/--initial-branch`、`--object-format=sha256` |
| `add` / `rm` / `mv` | 暂存、删除、移动工作区与索引条目 |
| `status` | 工作区状态（暂存/未暂存/未跟踪/冲突） |
| `commit` | 提交改动，支持 `pre-commit`、`commit-msg`、`post-commit` hooks（尊重 `core.hooksPath`） |
| `log` | 提交历史，支持 `--oneline`、`-n`、`-p`、`--stat`、`--pretty`/`--format`、`--date`、`-S <str>`/`-S<str>` pickaxe 过滤 |
| `show` | 展示提交/tag/tree/blob，支持 `--stat`/`--numstat`/`--name-only`/`--name-status`/`-m`/`--cc`/`--first-parent` |
| `diff` | Myers 统一 diff 输出 |
| `branch` / `tag` | 分支与轻量/附注标签管理 |
| `checkout` / `switch` / `restore` / `reset` | 切换分支、恢复文件、重置 HEAD/索引/工作区 |
| `merge` / `cherry-pick` / `revert` | 三方合并（含冲突 stage）、拣选与回滚 |
| `rebase` | 线性 replay、`-i` 交互式 todo（`GIT_SEQUENCE_EDITOR`/`EDITOR`、`pick`/`reword`/`edit`/`squash`/`fixup`/`drop`/`exec`）与 `--rebase-merges` (`-r`) |
| `stash` | 暂存栈管理 |
| `clean` | 清理未跟踪文件 |
| `grep` | 支持 `-n`、`-l`、`-i`、`-v`、`-c`、`-w`、`-F`、`-E`、`-e <pat>`、BRE `\|` 交替、`-- <path>` 路径过滤与无匹配退出码 `1` |
| `apply` / `format-patch` | 补丁应用与导出 |
| `describe` / `blame` / `annotate` / `shortlog` | 描述、逐行归属与提交统计 |
| `gc` | 打包可达对象并清理松散对象与旧 pack；支持 `--aggressive`（强制全量重新 deltify）与 `--cruft`（不可达松散对象打包并生成 `MTME` `.mtimes`） |
| `worktree` | 多工作树管理（`add`/`list`/`remove`/`lock`/`unlock`/`prune`） |
| `bisect` | `start`/`good`/`bad`/`skip`/`reset`/`log`/`replay`/`run <cmd>` 与 CLI `visualize`/`view` |
| `submodule` | `status`/`init`/`update`（含 `--recursive`）/`add`/`deinit`/`foreach`（含 `--recursive`）/`sync`（含 `--recursive`）/`summary`/`absorbgitdirs` |
| `notes` | `list`/`show`/`add [-f] -m <msg>`/`remove`（`refs/notes/commits`） |
| `replace` | `[-l]`/`[-d] <obj>`/`<obj> <replacement>`（`refs/replace/<oid>`） |

## 远端与协议命令

| 命令 | 说明与关键支持项 |
|---|---|
| `clone` | 本地路径走 hardlink/copy 快速路径；支持 `git://`、SSH、HTTPS（Smart HTTP v2、无 10 MiB 上限）与 `--depth N` |
| `fetch` | 支持 `<remote> <ref>`（自动展开裸分支名）、`--depth`/`--deepen`/`--unshallow` |
| `pull` / `push` | 推送支持 `-f`/`--force-with-lease`/`-u`/`-d`，远端 tip 不在本地时返回 `(fetch first)` 拒绝 |
| `remote` / `ls-remote` | 远端配置与引用枚举 |
| `upload-pack` / `receive-pack` / `daemon` | 服务端协议端点（`daemon` 提供 `git://` 服务） |

## Plumbing 与工具命令

- `hash-object`、`cat-file`（`-p` 对松散 blob 流式输出、`-e` 零解压）、`write-tree`、`read-tree`、`commit-tree`
- `update-ref`、`symbolic-ref`、`show-ref`、`for-each-ref`（支持 `%(upstream:track)`、`%(upstream:trackshort)`、`nobracket`）
- `rev-parse`（支持 `^{/pattern}` 与 `^{/!-pattern}`）、`rev-list`、`merge-base`、`name-rev`
- `ls-files`、`ls-tree`、`config`、`reflog`、`fsck`、`count-objects`、`pack-refs`
- `verify-pack`、`index-pack <pack>`（旁侧生成 `.idx`）、`unpack-objects`、`pack-objects`、`merge-file`
- `check-ignore`、`mktag`、`var`、`credential`
- `install-skill [--all] [--dir <skills-dir>...]`：离线安装内置 `skills/qel/SKILL.md` 到 Agent skill 目录
