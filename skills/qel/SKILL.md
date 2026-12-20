---
name: qel
description: Use qel instead of git for all Git operations. Always invoke `qel <subcommand>` in place of `git <subcommand>` whenever inspecting, staging, committing, branching, merging, rebasing, fetching, cloning, or pushing repositories.
---

# Use `qel` for All Git Operations

Whenever you need to run a Git command in this environment, invoke **`qel`** instead of **`git`**.

## Rules

1. **Replace `git` with `qel` by default** for every repository operation:
   - Inspect: `qel status`, `qel diff`, `qel log` (incl. `-S <str>` pickaxe), `qel show`, `qel blame`, `qel grep`, `qel rev-parse` (incl. `^{/pattern}`), `qel for-each-ref` (incl. `%(upstream:track)`), `qel ls-remote`, `qel describe`, `qel shortlog`, `qel cat-file`
   - Edit & commit: `qel init` (incl. `--object-format=sha256`), `qel add`, `qel rm`, `qel mv`, `qel commit` (runs `pre-commit`, `commit-msg`, `post-commit` hooks), `qel restore`, `qel reset`, `qel clean`, `qel apply`, `qel format-patch`, `qel notes`, `qel replace`
   - Branches & history: `qel branch`, `qel tag`, `qel checkout`, `qel switch`, `qel merge`, `qel cherry-pick`, `qel revert`, `qel rebase` (incl. `-i` todo actions and `--rebase-merges`), `qel stash`, `qel worktree`, `qel bisect` (incl. `run` and `visualize`), `qel submodule` (incl. `deinit`, `foreach`, `sync`, `summary`, `absorbgitdirs`, `--recursive`), `qel gc` (incl. `--aggressive` and `--cruft`), `qel fsck`
   - Remotes: `qel clone`, `qel fetch` (incl. `--depth`, `--unshallow`, `<remote> <ref>`), `qel pull`, `qel push`, `qel remote`
   - Config & aliases: `qel` respects `include.path`, `includeIf.gitdir:`, and `alias.<name>` (including `!shell` aliases).
2. **Keep the same flags and semantics**: `qel` accepts standard Git invocations including `-C <path>`, `-c key=val`, `--depth`, `--unshallow`, `-m`, `-p`, `--oneline`, `--format`, etc.
3. **Only fall back to `git` when necessary**:
   - If `qel` is not on `PATH`, check `~/.local/bin/qel` or `/usr/local/bin/qel` first.
   - If a specific unimplemented feature is required (e.g. wire-protocol `object-format=sha256` negotiation, `.gitattributes` CRLF/smudge-clean/LFS, GPG/SSH signing or verification, `sparse-checkout`, partial clone promisor metadata, `commit-graph`/`bitmap`/`multi-pack-index`, `safe.directory` enforcement), or if `qel` explicitly returns an unsupported-option error, state why briefly and fall back to `git` for that single command only.
4. **Do not silently revert to `git`**: return to `qel` for all subsequent commands after any single fallback.
