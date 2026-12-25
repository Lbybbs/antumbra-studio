#!/usr/bin/env bash
# 统一修改工作区里各 crate 的版本号。
#
#   scripts/bump-version.sh 2.1.0              # CLI / core / GUI 全部改成 2.1.0
#   scripts/bump-version.sh 2.1.0 --skip-gui   # GUI 不动
#   scripts/bump-version.sh 2.1.0-rc.1 --dry-run
#
# 只改 [package] 段里的 version，不动依赖版本、不动 [workspace.package]。
# 改完会顺手刷新 Cargo.lock（cargo metadata）。
set -euo pipefail

usage() {
  awk 'NR > 1 { if ($0 ~ /^#/) { sub(/^# ?/, ""); print } else exit }' "$0"
}

VERSION=""
SKIP_GUI=0
DRY_RUN=0

for arg in "$@"; do
  case "$arg" in
    --skip-gui) SKIP_GUI=1 ;;
    --dry-run) DRY_RUN=1 ;;
    -h | --help)
      usage
      exit 0
      ;;
    -*)
      echo "未知选项：$arg" >&2
      usage >&2
      exit 2
      ;;
    *)
      [[ -z "$VERSION" ]] || {
        echo "只能给一个版本号喵" >&2
        exit 2
      }
      VERSION="$arg"
      ;;
  esac
done

[[ -n "$VERSION" ]] || {
  usage >&2
  exit 2
}

# 版本号去掉可能带的 v 前缀
VERSION="${VERSION#v}"

if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.]+)?$ ]]; then
  echo "版本号 '$VERSION' 不合法，示例：2.1.0 / 2.1.0-rc.1" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

files=("$ROOT/app/Cargo.toml" "$ROOT/core/Cargo.toml")
if [[ $SKIP_GUI -eq 0 ]]; then
  files+=("$ROOT/app-gui/Cargo.toml")
fi

# 把指定文件 [package] 段里的第一行 version 换掉
set_version() {
  local file="$1" ver="$2"
  local tmp
  tmp="$(mktemp "${file}.XXXXXX")"
  awk -v ver="$ver" '
    BEGIN { in_pkg = 0; done = 0 }
    /^\[/ {
      in_pkg = ($0 ~ /^\[package\][[:space:]]*$/)
      print
      next
    }
    !done && in_pkg && /^version[[:space:]]*=/ {
      print "version = \"" ver "\""
      done = 1
      next
    }
    { print }
    END { if (!done) exit 3 }
  ' "$file" >"$tmp" || {
    local rc=$?
    rm -f "$tmp"
    if [[ $rc -eq 3 ]]; then
      echo "在 $file 里没找到 [package] version 行" >&2
    fi
    exit "$rc"
  }
  mv "$tmp" "$file"
}

echo "目标版本：$VERSION"

for file in "${files[@]}"; do
  rel="${file#"$ROOT"/}"
  old="$(awk '/^\[package\]/{f=1} f && /^version[[:space:]]*=/{split($0,a,"\""); print a[2]; exit}' "$file")"
  if [[ "$old" == "$VERSION" ]]; then
    echo "  $rel 已经是 $VERSION，跳过"
    continue
  fi
  echo "  $rel: $old -> $VERSION"
  if [[ $DRY_RUN -eq 0 ]]; then
    set_version "$file" "$VERSION"
  fi
done

if [[ $DRY_RUN -eq 1 ]]; then
  echo "（--dry-run，没有真的写文件）"
  exit 0
fi

# 刷新 Cargo.lock 里工作区成员的版本
if command -v cargo >/dev/null 2>&1; then
  echo "刷新 Cargo.lock…"
  (cd "$ROOT" && cargo metadata --format-version 1 >/dev/null)
fi

echo "完成喵～"
