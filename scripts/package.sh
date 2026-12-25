#!/usr/bin/env bash
# 把编译好的 CLI + GUI 打成一个可直接发给用户的压缩包。
#
#   scripts/package.sh                          # 自动识别平台，先编译再打包
#   scripts/package.sh --no-build               # 用现成的 target/release 打包（CI 里用）
#   scripts/package.sh --platform windows-x86_64 --version 2.1.0 --out dist
#
# 输出：<out>/antumbra-<version>-<platform>.tar.gz（Windows 是 .zip）
# 打包内容：antumbra、antumbra-gui、README.md、LICENSE
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

PLATFORM=""
VERSION=""
OUT="$ROOT/dist"
DO_BUILD=1
PROFILE="release"

usage() {
  awk 'NR > 1 { if ($0 ~ /^#/) { sub(/^# ?/, ""); print } else exit }' "$0"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --platform)
      PLATFORM="${2:?--platform 需要值}"
      shift 2
      ;;
    --version)
      VERSION="${2:?--version 需要值}"
      shift 2
      ;;
    --out)
      OUT="${2:?--out 需要值}"
      shift 2
      ;;
    --profile)
      PROFILE="${2:?--profile 需要值}"
      shift 2
      ;;
    --no-build)
      DO_BUILD=0
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "未知参数：$1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

log() { echo "· $*" >&2; }

detect_platform() {
  local os arch
  case "$(uname -s)" in
    Darwin) os="macos" ;;
    Linux) os="linux" ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT) os="windows" ;;
    *)
      echo "认不出系统：$(uname -s)" >&2
      exit 1
      ;;
  esac
  case "$(uname -m)" in
    arm64 | aarch64) arch="aarch64" ;;
    x86_64 | amd64) arch="x86_64" ;;
    *)
      echo "认不出架构：$(uname -m)" >&2
      exit 1
      ;;
  esac
  echo "$os-$arch"
}

if [[ -z "$PLATFORM" ]]; then
  PLATFORM="$(detect_platform)"
fi

if [[ -z "$VERSION" ]]; then
  # 发行号以 CLI（antumbra）为准
  VERSION="$(awk '/^\[package\]/{f=1} f && /^version[[:space:]]*=/{split($0,a,"\""); print a[2]; exit}' "$ROOT/app/Cargo.toml")"
fi

[[ -n "$VERSION" ]] || {
  echo "拿不到版本号，用 --version 指定" >&2
  exit 1
}

case "$PLATFORM" in
  *windows*) EXT=".exe" ;;
  *) EXT="" ;;
esac

if [[ $DO_BUILD -eq 1 ]]; then
  log "cargo build --profile $PROFILE -p antumbra -p antumbra-gui"
  (cd "$ROOT" && cargo build --profile "$PROFILE" -p antumbra -p antumbra-gui)
fi

BIN_DIR="$ROOT/target/$PROFILE"
NAME="antumbra-$VERSION-$PLATFORM"

# OUT 必须是绝对路径：打包时要 cd 进 stage 目录，相对路径会失效
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
STAGE="$OUT/stage/$NAME"

log "整理 $NAME"
rm -rf "$STAGE"
mkdir -p "$STAGE"

for bin in "antumbra$EXT" "antumbra-gui$EXT"; do
  if [[ ! -f "$BIN_DIR/$bin" ]]; then
    echo "找不到 $BIN_DIR/$bin，先编译一下喵" >&2
    exit 1
  fi
  cp "$BIN_DIR/$bin" "$STAGE/$bin"
  chmod +x "$STAGE/$bin" 2>/dev/null || true
done

for doc in README.md LICENSE; do
  [[ -f "$ROOT/$doc" ]] && cp "$ROOT/$doc" "$STAGE/$doc"
done

case "$PLATFORM" in
  *windows*)
    archive="$OUT/$NAME.zip"
    rm -f "$archive"
    if command -v zip >/dev/null 2>&1; then
      (cd "$OUT/stage" && zip -qr "$archive" "$NAME")
    else
      # Git Bash 里通常没有 zip，但自带的 bsdtar 能用 -a 生成 zip
      (cd "$OUT/stage" && tar -a -cf "$archive" "$NAME")
    fi
    ;;
  *)
    archive="$OUT/$NAME.tar.gz"
    rm -f "$archive"
    (cd "$OUT/stage" && tar -czf "$archive" "$NAME")
    ;;
esac

log "打包完成：$archive"
echo "$archive"
