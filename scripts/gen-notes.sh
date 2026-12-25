#!/usr/bin/env bash
# 生成一个 Release 的正文（Markdown），打印到 stdout。
#
#   scripts/gen-notes.sh --tag v2.1.0 --channel rc \
#       --custom notes.md --assets "dist/antumbra-2.1.0-linux-x86_64.tar.gz …" \
#       --repo Lbybbs/antumbra-studio > body.md
#
# 结构：RC 提示 → 自定义说明 → 自动变更列表 → 下载表格 → 校验方式 → 安装提示
set -euo pipefail

TAG=""
VERSION=""
CHANNEL="stable"
REPO=""
CUSTOM=""
ASSETS=""
LIMIT=80

usage() {
  awk 'NR > 1 { if ($0 ~ /^#/) { sub(/^# ?/, ""); print } else exit }' "$0"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --tag)
      TAG="${2:?}"
      shift 2
      ;;
    --version)
      VERSION="${2:?}"
      shift 2
      ;;
    --channel)
      CHANNEL="${2:?}"
      shift 2
      ;;
    --repo)
      REPO="${2:?}"
      shift 2
      ;;
    --custom)
      CUSTOM="${2:?}"
      shift 2
      ;;
    --assets)
      ASSETS="${2:?}"
      shift 2
      ;;
    --limit)
      LIMIT="${2:?}"
      shift 2
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "未知参数：$1" >&2
      exit 2
      ;;
  esac
done

[[ -n "$TAG" ]] || {
  echo "--tag 必填" >&2
  exit 2
}
[[ -n "$VERSION" ]] || VERSION="${TAG#v}"
[[ -n "$REPO" ]] && REPO="${REPO#https://github.com/}"

# ---------- RC 提示 ----------
if [[ "$CHANNEL" == "rc" ]]; then
  cat <<'EOF'
> ⚠️ **这是预发行（RC）版本**，功能和稳定性都还在打磨，日常请用稳定版。
> 欢迎把遇到的问题发到 Issues，帮我们把它推成正式版喵。

EOF
fi

# ---------- 自定义说明 ----------
if [[ -n "$CUSTOM" && -s "$CUSTOM" ]] && grep -q '[^[:space:]]' "$CUSTOM"; then
  echo "## 版本说明"
  echo
  cat "$CUSTOM"
  echo
fi

# ---------- 自动变更列表 ----------
echo "## 本次变更"
echo

prev=""
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null 2>&1; then
  prev="$(git describe --tags --abbrev=0 "$TAG^" 2>/dev/null || true)"
elif git rev-parse -q --verify "HEAD" >/dev/null 2>&1; then
  prev="$(git describe --tags --abbrev=0 HEAD 2>/dev/null || true)"
fi

if [[ -n "$prev" ]]; then
  range="$prev..$TAG"
  git rev-parse -q --verify "refs/tags/$TAG" >/dev/null 2>&1 || range="$prev..HEAD"
  echo "从 \`$prev\` 到 \`$TAG\`："
  echo
  git log --no-merges --pretty=format:'- %s（`%h`）' "$range" 2>/dev/null |
    grep -v 'chore(release)' | head -n "$LIMIT"
  echo
else
  echo "首个发行，没有可对比的历史喵。"
  echo
fi

# ---------- 下载表格 ----------
echo "## 下载"
echo
echo "| 平台 | 文件 |"
echo "| --- | --- |"

for path in $ASSETS; do
  name="$(basename "$path")"
  case "$name" in
    *SHA256SUMS*) continue ;;
  esac
  case "$name" in
    *linux-x86_64*) label="Linux x86_64" ;;
    *macos-aarch64* | *macos-arm64*) label="macOS arm64（Apple Silicon）" ;;
    *windows-x86_64*) label="Windows x86_64" ;;
    *) label="其他" ;;
  esac
  if [[ -n "$REPO" ]]; then
    echo "| $label | [$name](https://github.com/$REPO/releases/download/$TAG/$name) |"
  else
    echo "| $label | \`$name\` |"
  fi
done
echo

# ---------- 校验 ----------
if grep -q 'SHA256SUMS' <<<"$ASSETS"; then
  cat <<'EOF'
## 校验

```bash
# 下载 SHA256SUMS.txt 和对应压缩包到同一目录后：
sha256sum -c SHA256SUMS.txt      # macOS 用 shasum -a 256 -c SHA256SUMS.txt
```
EOF
  echo
fi

# ---------- 安装提示 ----------
readme_repo="${REPO:-Lbybbs/antumbra-studio}"
cat <<'EOF' | sed "s|@@REPO@@|$readme_repo|g"
<details>
<summary>怎么用 / 首次运行提示</summary>

- **Windows**：解压后双击 `antumbra-gui.exe`；命令行是 `antumbra.exe`。用 USB 刷机前需要先装驱动（MinGW/libusb），GUI 里有对应入口。
- **macOS**：压缩包没有签名，第一次打开会被拦。执行一次
  `xattr -dr com.apple.quarantine antumbra antumbra-gui`
  再运行即可；也可以右键 → 打开。
- **Linux**：给可执行权限 `chmod +x antumbra antumbra-gui`；需要能读写 USB 设备（一般要 udev 规则或 root）。

CLI 用法：

```bash
./antumbra --help
```

</details>

---

<sub>详细说明见仓库 [README](https://github.com/@@REPO@@#readme)。</sub>
EOF
