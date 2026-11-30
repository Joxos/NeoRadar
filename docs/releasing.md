# NSIS 打包与 GitHub Release 更新

目标：用 Tauri 原生 NSIS 生成按用户安装的 `NeoRadar_<version>_x64-setup.exe`，更新通过 GitHub Releases 的 `latest.json` 分发；不再生成或安装 MSIX。

## 1. 当前发布形态

| 项 | 值 |
| --- | --- |
| 安装器 | Tauri NSIS，`installMode = currentUser` |
| 安装目录 | `%LOCALAPPDATA%\NeoRadar` |
| 用户数据 | `%LOCALAPPDATA%\com.joxos.neoradar` |
| 日志 | `%LOCALAPPDATA%\com.joxos.neoradar\logs\NeoRadar.log` |
| 更新源 | `https://github.com/<owner>/<repo>/releases/latest/download/latest.json` |
| 更新校验 | Tauri updater 的 minisign 签名（`*.sig`），不是 Authenticode |
| 管理员权限 | 安装、更新通常不需要；未做 Authenticode 签名时首次运行会有 SmartScreen 提示 |

安装目录和用户数据分开，是因为 NSIS 卸载器会删除 `%LOCALAPPDATA%\NeoRadar`；不要把这个目录同时当数据目录。

`tauri.conf.json` 里的 `bundle.active`、`targets: ["nsis"]` 已经配置好；`createUpdaterArtifacts` 在普通构建中为 `false`，由 `build-release.ps1` / GitHub Actions 在构建时覆盖为 `true`。`OWNER/REPO` 是占位符；正式构建由 `build-release.ps1 -Repo OWNER/REPO` 或 GitHub Actions 注入真实仓库。

## 2. 更新签名密钥（一次性）

Tauri updater 用独立的 minisign 密钥对，和 Windows 代码签名证书不是一回事。

```powershell
pnpm --dir apps/desktop tauri signer generate `
  -w "$env:USERPROFILE\.tauri\neoradar-updater.key"
```

- 私钥：`%USERPROFILE%\.tauri\neoradar-updater.key`，**不要提交、不要泄露**。
- 公钥：已经写入 `apps/desktop/src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`；换密钥时必须同步更新。
- 密码：本机生成时存在 `%USERPROFILE%\.tauri\neoradar-updater.password`；CI 用 GitHub Secrets 保存。
- 丢失私钥或密码后，已经发布的客户端无法验证新更新，只能让用户重新安装新版本并更换公钥。

GitHub Actions 需要两个 Secrets：

- `TAURI_SIGNING_PRIVATE_KEY`：私钥文件内容。
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`：私钥密码（如果密钥没有密码可以为空）。

## 3. 发布：一条命令

日常发布只需要一条命令（预检 → 升版本 → 生成 CHANGELOG → 本地带资产构建 → 推送并创建 GitHub Release）：

```powershell
$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'   # 每个会话设一次
pwsh scripts/release/publish.ps1 patch                    # 或 minor / major；先 -DryRun 看计划
```

`publish.ps1` 依次执行：

1. **预检**：main 干净且与 origin 同步、gh 已登录、更新签名私钥存在，fmt / clippy / test / svelte-check 全绿；
2. **升版本**：按 patch/minor/major 递增根 `Cargo.toml` 的 `[workspace.package] version` 并刷新 `Cargo.lock`；
3. **CHANGELOG**：把上个 tag 以来的 conventional commits 归类成段落，同时用作 Release notes；
4. **提交**：`chore(release): vX.Y.Z`（只含 Cargo.toml / Cargo.lock / CHANGELOG.md）；
5. **构建**：调 `build-release.ps1` 生成 NSIS + minisign 签名 + `latest.json`，`WOWS_GAME_PATH` 存在时自动重抽资产；未设置时**直接失败**（除非显式 `-AllowNoAssets`），不会静默发出降级包；
6. **发布**：推送 main 和 tag，`gh release create` 上传 setup.exe / `.sig` / `latest.json`。

构建失败会自动回滚 release 提交，不会留下半发布状态；tag 推送不触发任何 workflow。发布所需的 minisign 私钥只在本机，GitHub Secrets 不参与正式发布。

## 3b. 手动构建（备用）

发布前先确认游戏资产包是最新的（客户端大版本更新后必须重抽，否则安装包里是旧图标/旧文案）：

```powershell
$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'
cargo run -p neoradar-asset-extractor
cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets
```

资产包（`apps/desktop/game-assets/`：`manifest.json` + 镜像的 `gui/` 文件）由抽取应用生成，**不入 git**，由 `tauri.conf.json` 的 `bundle.resources` 以 `game-assets/` 打进安装包；它只是数据，不要在代码里手写船名或游戏文案。`build-release.ps1` 在 `WOWS_GAME_PATH` 已设置时会自动重抽，否则告警并发布不含资产的安装包（界面降级为无图标/文案、船名 `#id`）。GitHub Actions 没有游戏安装，因此 CI 产物默认不含资产；需要带资产的发布请在本地执行上述步骤后再打包。详见[游戏资产文档](game-assets.md)。

```powershell
# 需要先安装前端依赖
pnpm --dir apps/desktop install

# 构建 NSIS + 更新签名 + latest.json
pwsh -NoProfile -File .\scripts\release\build-release.ps1 -Repo <owner>/<repo>
```

产物：

```text
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe.sig
target/release/bundle/nsis/latest.json
```

脚本会：

1. 读取本机 updater 私钥和密码；
2. 用 `--config` 覆盖 `plugins.updater.endpoints` 为真实 GitHub 仓库；
3. 执行 `pnpm tauri build`；
4. 从 `Cargo.toml` 的 `[workspace.package] version` 读取版本；
5. 生成 `latest.json`（`windows-x86_64` 的 signature / url）。

如果私钥或密码不对，Tauri 会在打包 NSIS 之后报 “A public key has been found, but no private key”，不会生成 `.sig`。

## 4. GitHub Release 备用通道（CI）

`.github/workflows/release.yml` 只在**手动触发**（`workflow_dispatch`）时运行，产物不含游戏资产、以 prerelease 发布——用于在无游戏安装的环境中验证构建链路，不与 `publish.ps1` 的正式发布竞争（`ci-<run_id>` 临时 tag，不占据 `releases/latest`）：

1. 用 Secrets 构建 NSIS + updater artifacts；
2. 用 `scripts/release/make-latest-json.ps1` 生成 `latest.json`；
3. 创建 prerelease，上传 setup exe、`.sig` 和 `latest.json`。

发布前：

版本唯一来源是根目录 `Cargo.toml`：

```toml
[workspace.package]
version = "0.1.0"
```

`tauri.conf.json` 不写 `version`，Tauri 会回退到 Cargo package version；`apps/desktop/package.json` 也不写 `version`。升级时只改 `Cargo.toml` 这一处，再打对应 tag：

```powershell
git tag v0.1.0
git push origin v0.1.0
```

GitHub Release 必须是**最新正式 release**（不是 draft/prerelease），`releases/latest/download/latest.json` 才会指向它。

## 5. 安装、卸载与数据

安装：

```powershell
.\NeoRadar_0.1.0_x64-setup.exe
```

默认安装到 `%LOCALAPPDATA%\NeoRadar`，开始菜单创建快捷方式，不触发 UAC。卸载：

- Windows 设置 → 应用 → 已安装的应用 → NeoRadar；或
- `%LOCALAPPDATA%\NeoRadar\uninstall.exe`。

卸载器会删除安装目录，但不会删除 `%LOCALAPPDATA%\com.joxos.neoradar` 里的 `settings.json` / `watchlist.json`；重装后可以继续使用。

> 之前 MSIX 版本的数据目录是 `%LOCALAPPDATA%\NeoRadar`；NSIS 版本改到 `%LOCALAPPDATA%\com.joxos.neoradar`，避免和安装目录冲突。首版尚未发布，没有需要自动迁移的公开用户数据。如果你本机有旧测试数据，手动复制即可：
>
> ```powershell
> New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\com.joxos.neoradar"
> Copy-Item "$env:LOCALAPPDATA\NeoRadar\settings.json","$env:LOCALAPPDATA\NeoRadar\watchlist.json" `
>   "$env:LOCALAPPDATA\com.joxos.neoradar\"
> ```

## 6. 更新体验

应用启动时 `apps/desktop/src/lib/updater.ts` 调用 `check()`：

- 没有更新：静默返回；
- 有更新：原生确认对话框显示新版本，用户选择“更新”后下载并安装；
- 安装完成后 Windows NSIS 更新器会退出并重启应用；
- 离线、GitHub 限流、签名校验失败：只写 RUN LOG，不阻塞应用启动。

更新源是 GitHub Releases 的 `latest.json`；客户端配置的端点来自 `plugins.updater.endpoints`。本地 `pnpm tauri build` 使用仓库里的占位符；发布构建必须用 `build-release.ps1 -Repo` 或 GitHub Actions 覆盖。

## 7. 已知限制

- 没有 Authenticode 签名时，首次运行 `setup.exe` 可能有 SmartScreen 提示；这是 NSIS 与 MSIX 的主要体验差异。若需要消除，购买代码签名证书并在 Tauri `bundle.windows` 里配置。
- 更新签名私钥丢失 = 无法继续给老用户发更新；务必离线备份。
- GitHub Releases 对匿名下载有限流；更新失败会安静跳过，用户仍可手动下载新 setup。
- WebView2 采用 `downloadBootstrapper`：安装/首次启动需要联网；Win11 通常已内置。
- 当前只支持 `currentUser`；不支持 per-machine、GPO 或 Microsoft Store。
- GitHub Actions 需要仓库 Secrets；没有配置时构建会在 updater 签名步骤失败。
