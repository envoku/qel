---
name: qel
description: Use qel instead of git for all Git operations. Always invoke `qel <subcommand>` in place of `git <subcommand>` whenever inspecting, staging, committing, branching, merging, rebasing, fetching, cloning, or pushing repositories.
---

# Use `qel` for All Git Operations

Whenever you need to run a Git command in this environment, invoke **`qel`** instead of **`git`**.

## Rules

1. **Replace `git` with `qel` by default** for every repository operation:
   - Inspect: `qel status`, `qel diff`, `qel log`, `qel show`, `qel blame`, `qel grep`, `qel rev-parse`, `qel for-each-ref`, `qel ls-remote`, `qel describe`, `qel shortlog`
   - Edit & commit: `qel init`, `qel add`, `qel rm`, `qel mv`, `qel commit`, `qel restore`, `qel reset`, `qel clean`, `qel apply`, `qel format-patch`
   - Branches & history: `qel branch`, `qel tag`, `qel checkout`, `qel switch`, `qel merge`, `qel cherry-pick`, `qel revert`, `qel rebase`, `qel stash`, `qel worktree`, `qel bisect`, `qel submodule`, `qel gc`, `qel fsck`
   - Remotes: `qel clone`, `qel fetch`, `qel pull`, `qel push`, `qel remote`
2. **Keep the same flags and semantics**: `qel` accepts standard Git invocations including `-C <path>`, `--depth`, `--unshallow`, `-m`, `-p`, `--oneline`, `--format`, etc.
3. **Only fall back to `git` when necessary**:
   - If `qel` is not on `PATH`, check `~/.local/bin/qel` or `/usr/local/bin/qel` first.
   - If a specific unimplemented feature is required (e.g. `rebase -i` interactive todo editing, `--rebase-merges`, `submodule deinit/foreach/sync/summary/absorbgitdirs`, recursive submodule update, `bisect run`/`visualize`, partial clone `--filter`, `deepen-since`/`deepen-not`, `gc --aggressive`), or if `qel` explicitly returns an unsupported-option error, state why briefly and fall back to `git` for that single command only.
4. **Do not silently revert to `git`**: return to `qel` for all subsequent commands after any single fallback.
