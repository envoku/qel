#!/bin/sh
set -eu

REPO="${QEL_REPO:-envoku/qel}"
VERSION="${QEL_VERSION:-latest}"
INSTALL_DIR="${QEL_INSTALL_DIR:-$HOME/.local/bin}"
SKIP_SKILL="${QEL_SKIP_SKILL:-0}"

for arg in "$@"; do
  case "$arg" in
    --no-skill) SKIP_SKILL=1 ;;
    --help|-h)
      cat <<'EOF'
Usage: install.sh [--no-skill]

Environment variables:
  QEL_VERSION       Release tag to install (default: latest)
  QEL_INSTALL_DIR   Destination directory for qel binary (default: ~/.local/bin)
  QEL_SKIP_SKILL    Set to 1 to skip installing the qel agent skill
  QEL_SKILL_DIRS    Space-separated skill root directories (auto-detected if unset)
EOF
      exit 0
      ;;
    *)
      printf 'Unknown option: %s\n' "$arg" >&2
      exit 1
      ;;
  esac
done

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Linux)  os_part="unknown-linux-gnu" ;;
    Darwin) os_part="apple-darwin" ;;
    *)
      printf 'Unsupported OS: %s (Windows users can download the zip from GitHub Releases)\n' "$os" >&2
      exit 1
      ;;
  esac

  case "$arch" in
    x86_64|amd64)   arch_part="x86_64" ;;
    arm64|aarch64)  arch_part="aarch64" ;;
    *)
      printf 'Unsupported architecture: %s\n' "$arch" >&2
      exit 1
      ;;
  esac

  printf '%s-%s\n' "$arch_part" "$os_part"
}

resolve_version() {
  if [ "$VERSION" != "latest" ]; then
    printf '%s\n' "$VERSION"
    return
  fi
  tag="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n1)"
  if [ -z "$tag" ]; then
    printf 'Failed to resolve latest release tag for %s\n' "$REPO" >&2
    exit 1
  fi
  printf '%s\n' "$tag"
}

verify_sha256() {
  file="$1"
  sums="$2"
  expected="$(grep " ${file}$" "$sums" | awk '{print $1}' | head -n1)"
  if [ -z "$expected" ]; then
    printf 'Checksum entry not found for %s\n' "$file" >&2
    exit 1
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$file" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$file" | awk '{print $1}')"
  else
    printf 'Warning: neither sha256sum nor shasum found; skipping checksum verification\n' >&2
    return 0
  fi
  if [ "$actual" != "$expected" ]; then
    printf 'SHA256 mismatch for %s\n  expected: %s\n  actual:   %s\n' "$file" "$expected" "$actual" >&2
    exit 1
  fi
}

install_skill() {
  tag="$1"
  tmpdir="$2"
  skill_src="$tmpdir/SKILL.md"

  script_dir=""
  case "$0" in
    */*) script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)" ;;
  esac

  if [ -n "$script_dir" ] && [ -f "$script_dir/skills/qel/SKILL.md" ]; then
    cp "$script_dir/skills/qel/SKILL.md" "$skill_src"
  else
    skill_url="https://raw.githubusercontent.com/${REPO}/${tag}/skills/qel/SKILL.md"
    if ! curl -fsSL "$skill_url" -o "$skill_src" 2>/dev/null; then
      curl -fsSL "https://raw.githubusercontent.com/${REPO}/main/skills/qel/SKILL.md" -o "$skill_src"
    fi
  fi

  dirs="${QEL_SKILL_DIRS:-}"
  if [ -z "$dirs" ]; then
    for candidate in \
      "$HOME/.agents/skills" \
      "$HOME/.claude/skills" \
      "$HOME/.codex/skills" \
      "$HOME/.gemini/config/skills"
    do
      if [ -d "$candidate" ]; then
        dirs="${dirs} ${candidate}"
      fi
    done
    if [ -z "$dirs" ]; then
      dirs="$HOME/.agents/skills"
    fi
  fi

  for root in $dirs; do
    dest="$root/qel"
    mkdir -p "$dest"
    cp "$skill_src" "$dest/SKILL.md"
    printf 'Installed skill: %s/SKILL.md\n' "$dest"
  done
}

main() {
  target="$(detect_target)"
  tag="$(resolve_version)"
  archive="qel-${tag}-${target}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${tag}"

  tmpdir="$(mktemp -d)"
  trap 'rm -rf "$tmpdir"' EXIT

  printf 'Downloading %s ...\n' "$archive"
  curl -fsSL "${base_url}/${archive}" -o "${tmpdir}/${archive}"
  curl -fsSL "${base_url}/SHA256SUMS.txt" -o "${tmpdir}/SHA256SUMS.txt"

  (cd "$tmpdir" && verify_sha256 "$archive" "SHA256SUMS.txt")
  printf 'SHA256 verified.\n'

  tar -C "$tmpdir" -xzf "${tmpdir}/${archive}"
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "${tmpdir}/qel-${tag}-${target}/qel" "${INSTALL_DIR}/qel"
  printf 'Installed binary: %s/qel\n' "$INSTALL_DIR"

  if [ "$SKIP_SKILL" != "1" ]; then
    install_skill "$tag" "$tmpdir"
  fi

  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *) printf 'Note: add %s to your PATH to run `qel` directly.\n' "$INSTALL_DIR" ;;
  esac

  "${INSTALL_DIR}/qel" --version
}

main
