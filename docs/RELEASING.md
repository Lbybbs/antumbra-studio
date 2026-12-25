# 发行说明（Releasing）

这一页写给「要发版的人」看。CI 是自动的，发版是手动的——但也就一条命令。

---

## 一、自动 CI 做了什么

`.github/workflows/ci.yml`，每次 push 到 `main`、每个 PR 都会跑：

| Job | 内容 | 失败会怎样 |
| --- | --- | --- |
| `fmt` | `cargo fmt --all -- --check`（用 nightly rustfmt，因为 `rustfmt.toml` 里有 nightly 选项） | **只提示不拦**：nightly rustfmt 会随版本漂移，本地跑 `cargo +nightly fmt --all` 就能对齐 |
| `clippy` | `cargo clippy --workspace --all-targets`（只拦错误，不管 warning） | 修掉真正的编译/逻辑问题 |
| `test` | `cargo test --workspace --no-fail-fast` | 修测试 |
| `build` | Linux x86_64 / Windows x86_64 编译 CLI + GUI | 平台相关的编译问题 |
| `build-macos` | macOS arm64 编译（**尽力而为**） | **只提示不拦**：公共仓库的 macOS runner 排队超 15 分钟会被 GitHub 直接取消，不是代码问题 |

`build` 的产物会挂在 Actions 运行的 Artifacts 里，保留 7 天，PR 也能下载来试。

> 想让 clippy 更严格：把 `.github/workflows/ci.yml` 里那行改成
> `cargo clippy --workspace --all-targets -- -D warnings`。
> 现在不这么干是因为上游代码还有 20 多个 warning，一开就会红。
>
> 想让格式检查也严格：删掉 `fmt` job 里那行 `continue-on-error: true`，
> 然后本地先 `cargo +nightly fmt --all` 把现有代码格式化一遍再提交。

---

## 二、手动发行

### 方式 A：网页点（最省事）

1. 打开 `Actions` → 左边选 **Release** → 右上 `Run workflow`
2. 填：

| 输入 | 说明 |
| --- | --- |
| **version** | 版本号，不带 `v`。`2.1.0` 或 `2.1.0-rc.1` |
| **channel** | `stable` 常规版 / `rc` 预发行 |
| **notes** | 自定义发行说明（Markdown，可留空）。留空就只有自动生成的变更列表 |
| **draft** | 勾上 = 先存草稿，自己看过再点发布 |
| **dry_run** | 勾上 = 只编译打包，不创建 Release（第一次试流程用这个） |
| **targets** | `all`（默认）= Windows/Linux 编好就发，macOS 排到了再自动补；`no-macos` = 只发 Windows/Linux；`macos-only` = 只补一个 macOS 产物到已有 Release |

3. 点 Run。它会自己：改版本号 → 提交 `chore(release): vX.Y.Z` → 打 tag → 三平台构建打包 → 建 Release。

### 方式 B：本地一条命令

```bash
scripts/release.sh 2.1.0                      # 常规版
scripts/release.sh 2.1.0-rc.1 --rc            # RC
scripts/release.sh 2.1.0 --rc -notes-file notes.md
scripts/release.sh 2.1.0 --notes "修了天玑 9500 的 SLA 绕过" --draft
scripts/release.sh 2.1.0 --dry-run            # 只打包不发
```

脚本会检查：工作区干净、在 `main`、和 `origin/main` 同步、`gh` 已登录；然后弹一次确认（`--dry-run` 不弹），触发工作流并 `gh run watch` 等它跑完，最后打印 Release 链接。

想换仓库：`--repo owner/name`。

---

## 三、版本号怎么定

- 用的是 **语义化版本** `主.次.补丁`：
  - 修 bug / 小改动 → 补丁位 +1（`2.0.1`）
  - 加功能、不破坏兼容 → 次版本 +1（`2.1.0`）
  - 不兼容的大改 → 主版本 +1（`3.0.0`）
- **RC 版本**在版本号后面带后缀：`2.1.0-rc.1`、`2.1.0-rc.2`。同一个版本号的正式版发出来后，就别再往 `2.1.0` 上打 RC 了，直接下一个号。
- 通道和版本号要对得上：带 `-` 的版本号会被自动当成 RC（哪怕你在网页上选了 stable），会打一条 warning。

`scripts/bump-version.sh` 会同时改 `app`、`core`、`app-gui` 三个 crate 的版本（GUI 的「关于」页显示的就是这个号）。只想改 CLI 和 core：

```bash
scripts/bump-version.sh 2.1.0 --skip-gui
```

---

## 四、发出去的产物

每个平台一个压缩包，里面是 `antumbra`（CLI）、`antumbra-gui`（GUI）、`README.md`、`LICENSE`：

```
antumbra-2.1.0-linux-x86_64.tar.gz
antumbra-2.1.0-windows-x86_64.zip
antumbra-2.1.0-macos-aarch64.tar.gz   ← 排队排到了才补上，可能晚几分钟到几十分钟
SHA256SUMS.txt
```

发行分成两段跑：**Windows + Linux 一好就发 Release**（正文里会写一句「macOS 版还在排队」），
macOS 那边的 job 跑成功后由 `publish-macos` 自动把压缩包补进去、更新 `SHA256SUMS.txt`、
并把正文重新生成一遍（下载表里就有 macOS 了）。macOS 被取消也不会让整次发行失败。

Release 正文结构：RC 提示（如果是 RC）→ 自定义说明 → 自动变更列表（上个 tag 之后的提交）→ 下载表格 → 校验方式 → 首次运行提示（macOS 去隔离属性、Linux udev、Windows 驱动）。

> 注意：包里**不含** `all-in-one-signature.bin` 之类的授权/签名材料，那些不随发行分发。

---

## 五、常见问题

**想先看看打包结果，不惊动大家？**
勾 `dry_run`，或者本地 `scripts/package.sh`（会编译并生成 `dist/` 下的压缩包）。

**tag 已经存在了怎么办？**
如果 tag 指向的版本号和你要发的一致，工作流会直接复用它，不会重复提交；不一致会报错——换个版本号，或者先删掉旧 tag（`git push origin :v2.1.0`）。

**版本号提交失败了？**
多半是分支保护不让 bot 直接推 `main`。两种办法：给 GitHub Actions 开 bypass 权限，或者本地先 `scripts/bump-version.sh 2.1.0` + 提交推送，再来跑工作流（它会发现 tag 不存在但版本号已经是目标值，只补 tag）。

**macOS 改用 Cirrus CI 了**

GitHub 的 macOS runner 排队太凶（等满 15 分钟就被取消），所以 macOS 构建交给
[Cirrus CI](https://cirrus-ci.com)：配置在仓库根目录的 `.cirrus.yml`，只跑 macOS。

- 第一次要在仓库上装一次 Cirrus 的 GitHub App：https://github.com/apps/cirrus-ci
- 装好后，push 到 `main` 和打 `v*` tag 都会触发 macOS 构建
- 产物两种拿法：Cirrus 页面的 Artifacts；或者给 Cirrus 配一个 `GH_TOKEN`，
  它会等 Actions 建好 Release，再自动 `gh release upload` 挂上去
- 发版建议：`targets=no-macos`（Windows/Linux 先发），macOS 由 Cirrus 补；万一 Cirrus 也没跑，
  还能用 `targets=macos-only` 让 GitHub 托管 runner 兜底

想换掉 GitHub 的 macOS runner？
在仓库 `Settings → Secrets and variables → Actions → Variables` 里加一个
`MACOS_RUNNER`，值填 `self-hosted`（或者你自己给 runner 起的标签），CI 和发行里的 macOS job
就会改跑在你的机器上；删掉这个变量就回到 GitHub 托管的 `macos-latest`。

自托管 runner 装在自己 Mac 上（`./config.sh --url ... --token ...` 然后 `./run.sh` 或装成服务），
优点是几乎不排队、还有本地 cargo 缓存；注意：**别把自托管 runner 暴露给陌生 PR**，
工作流里已经用 `if` 把 PR 挡在外面了，保持这个习惯就行。

**macOS 的 job 一直在排队 / 直接被取消了？**
公共仓库的 macOS runner 池子很小，等满 **15 分钟**还没派到机器，GitHub 会直接把 job 判成 `cancelled`（日志里 `runner` 是空的、一个 step 都没跑）。这不是代码问题。

现在的处理方式：

- CI 里的 macOS 构建是**提示性**的，被取消不会把 PR 拖红；
- 发行时 Windows + Linux 先发，macOS 后补（见上面 `targets`）；
- 想补 macOS：`Actions → Release → Run workflow`，版本号填**同一个**，`targets` 选 `macos-only`，它会复用已有 tag、只构建 macOS 并挂到已有 Release 上；
- 或者过一段时间在失败的那次运行里点 **Re-run failed jobs**。

**构建失败但 tag 已经推上去了？**
修好代码后：`git tag -d v2.1.0 && git push origin :v2.1.0`，再重跑工作流；或者直接补丁位 +1。

**想加个新平台（比如 macOS Intel / Linux arm64）？**
在 `release.yml` 的 `build.matrix.include` 里加一行，然后在 `scripts/gen-notes.sh` 的下载表格映射里加个 `case` 就好。

---

## 六、本地要装什么

- Rust stable（`rustup show` 有就行）
- `gh`（`brew install gh` / `apt install gh`），已 `gh auth login`
- Linux 打包机还需要 `pkg-config libudev-dev libusb-1.0-0-dev libgtk-3-dev` 等 GUI 依赖
