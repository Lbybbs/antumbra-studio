#!/usr/bin/env bash
# 本地一键发行：推 tag + 触发 GitHub Actions 的 Release 工作流 + 等它跑完。
#
#   scripts/release.sh 2.1.0                       # 常规版
#   scripts/release.sh 2.1.0 --rc                  # RC（自动标 Pre-release）
#   scripts/release.sh 2.1.0 --rc --notes-file notes.md
#   scripts/release.sh 2.1.0 --notes "修了 XXX" --draft
#   scripts/release.sh 2.1.0 --dry-run             # 只打包，不发 Release
#   scripts/release.sh 2.1.0 --no-macos            # 只发 Windows + Linux
#   scripts/release.sh 2.1.0 --macos-only          # 只往已有 Release 补 macOS 产物
#   scripts/release.sh 2.1.0 --no-watch            # 触发后立刻返回
#
# 也可以直接在网页上跑：Actions → Release → Run workflow
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORKFLOW="release.yml"

VERSION=""
CHANNEL=""
NOTES=""
NOTES_FILE=""
DRAFT=false
DRY_RUN=false
WATCH=1
REPO=""
TARGETS="all"

usage() {
  awk 'NR > 1 { if ($0 ~ /^#/) { sub(/^# ?/, ""); print } else exit }' "$0"
}

die() {
  echo "✗ $*" >&2
  exit 1
}

info() { echo "· $*"; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --rc) CHANNEL="rc"; shift ;;
    --stable) CHANNEL="stable"; shift ;;
    --notes)
      NOTES="${2:?--notes 需要内容}"
      shift 2
      ;;
    --notes-file)
      NOTES_FILE="${2:?--notes-file 需要路径}"
      shift 2
      ;;
    --draft) DRAFT=true; shift ;;
    --no-macos) TARGETS="no-macos"; shift ;;
    --macos-only) TARGETS="macos-only"; shift ;;
    --targets)
      TARGETS="${2:?--targets 需要值}"
      shift 2
      ;;
    --dry-run) DRY_RUN=true; shift ;;
    --no-watch) WATCH=0; shift ;;
    --repo)
      REPO="${2:?--repo 需要 owner/name}"
      shift 2
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    -*)
      die "未知选项：$1"
      ;;
    *)
      [[ -z "$VERSION" ]] || die "只能给一个版本号"
      VERSION="${1#v}"
      shift
      ;;
  esac
done

[[ -n "$VERSION" ]] || {
  usage >&2
  exit 2
}

# ---- 通道：没指定就按版本号推 ----
if [[ -z "$CHANNEL" ]]; then
  case "$VERSION" in
    *-*) CHANNEL="rc" ;;
    *) CHANNEL="stable" ;;
  esac
elif [[ "$CHANNEL" == "stable" && "$VERSION" == *-* ]]; then
  info "版本号带预发行后缀，通道自动改成 rc"
  CHANNEL="rc"
fi

[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.]+)?$ ]] ||
  die "版本号 '$VERSION' 不合法，示例：2.1.0 / 2.1.0-rc.1"

# ---- 自定义说明 ----
if [[ -n "$NOTES_FILE" ]]; then
  [[ -f "$NOTES_FILE" ]] || die "找不到 $NOTES_FILE"
  NOTES="$(cat "$NOTES_FILE")"
fi

# ---- 前置检查 ----
command -v gh >/dev/null 2>&1 || die "没装 gh，先装 GitHub CLI 喵"
gh auth status >/dev/null 2>&1 || die "gh 还没登录，先 gh auth login"

cd "$ROOT"

if [[ -z "$REPO" ]]; then
  REPO="$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null || true)"
fi
[[ -n "$REPO" ]] || die "认不出仓库，用 --repo owner/name 指定"

if [[ -n "$(git status --porcelain)" ]]; then
  git status --short >&2
  die "工作区不干净，先提交或 stash 喵（版本号由 CI 改并提交）"
fi

branch="$(git rev-parse --abbrev-ref HEAD)"
[[ "$branch" == "main" ]] || die "当前在 $branch 分支，发行请切回 main"

git fetch --quiet origin main
if ! git merge-base --is-ancestor origin/main HEAD; then
  die "本地 main 落后于 origin/main，先 git pull 喵"
fi
if ! git merge-base --is-ancestor HEAD origin/main; then
  info "本地 main 比 origin/main 新，会一起推上去"
fi

# ---- 确认 ----
tag="v$VERSION"
echo
echo "  仓库：$REPO"
echo "  版本：$tag（$([[ "$CHANNEL" == "rc" ]] && echo RC 预发行 || echo 常规版)）"
echo "  草稿：$([[ "$DRAFT" == true ]] && echo 是 || echo 否)"
echo "  平台：$TARGETS"
echo "  模式：$([[ "$DRY_RUN" == true ]] && echo dry-run（只打包） || echo 正式发布)"
if [[ -n "$NOTES" ]]; then
  echo "  自定义说明："
  printf '%s\n' "$NOTES" | sed 's/^/    /'
else
  echo "  自定义说明：（无，用自动生成的变更列表）"
fi
echo

if [[ "$DRY_RUN" != true ]]; then
  read -r -p "确认发布？[y/N] " ok
  [[ "$ok" == "y" || "$ok" == "Y" ]] || die "已取消"
fi

# ---- 触发 ----
info "触发 $WORKFLOW…"
gh workflow run "$WORKFLOW" \
  --repo "$REPO" \
  --ref main \
  -f "version=$VERSION" \
  -f "channel=$CHANNEL" \
  -f "notes=$NOTES" \
  -f "draft=$DRAFT" \
  -f "dry_run=$DRY_RUN" \
  -f "targets=$TARGETS"

# ---- 找到刚刚这次 run ----
started="$(date -u +%s)"
run_id=""
for _ in $(seq 1 30); do
  sleep 2
  run_id="$(
    gh run list --repo "$REPO" --workflow "$WORKFLOW" --limit 5 \
      --json databaseId,createdAt,status \
      -q '.[] | select((.createdAt | fromdateiso8601) > ('"$((started - 60))"')) | .databaseId' |
      head -n 1
  )"
  [[ -n "$run_id" ]] && break
done

[[ -n "$run_id" ]] || die "没找到刚触发的运行，去网页看一下：https://github.com/$REPO/actions"

echo "  Run: https://github.com/$REPO/actions/runs/$run_id"

if [[ $WATCH -eq 0 ]]; then
  info "已触发，先不等了喵～"
  exit 0
fi

gh run watch "$run_id" --repo "$REPO" --interval 10 --exit-status || {
  die "这次运行失败了，日志：gh run view $run_id --repo $REPO --log-failed"
}

if [[ "$DRY_RUN" == true ]]; then
  info "dry-run 跑完了，产物在 Actions 页面的 Artifacts 里喵"
else
  echo "✓ 发布完成：https://github.com/$REPO/releases/tag/$tag"
fi
