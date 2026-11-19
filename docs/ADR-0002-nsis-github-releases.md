# ADR-0002：NSIS + GitHub Releases 更新

- 状态：已接受（2026-11-19）
- 取代：ADR-0001 的“打包与更新（MSIX）”部分
- 决策者：用户（发布方式）、lead（实现）

## 背景

ADR-0001 选择 MSIX 侧载 + App Installer，理由包括包身份、干净卸载和 Store 路径。但首版实际发布前暴露出几个成本：

- 自签证书首次安装需要管理员把证书放进 `LocalMachine\Root`；`CurrentUser\Root` 实测仍报 `0x800B0109`。
- 当前 MSIX 输出没有 `.appinstaller`，自动更新并未真正启用；补齐需要稳定的 HTTPS 目录和固定包身份。
- MSIX 的 Identity/Publisher 一旦发布就冻结，品牌/证书调整会打断原地升级。
- 当前 manifest 使用 `unvirtualizedResources` 和真实 `%LOCALAPPDATA%`，是 sideload profile，不是 Store-ready；上架 Store 需要另一套数据路径方案。
- 项目是个人/社区向的 Windows 桌面伴侣，首版没有 Store 计划。

## 决策

1. **移除 MSIX 打包**：删除 `AppxManifest.xml`、`.appinstaller`、`pack-msix.ps1` 和 MSIX tile 资源；不维护双安装器。
2. **使用 Tauri 原生 NSIS**：`bundle.targets = ["nsis"]`，`installMode = "currentUser"`，安装到 `%LOCALAPPDATA%\NeoRadar`，普通安装/更新不需要管理员。
3. **用户数据与安装目录分离**：数据放在 `%LOCALAPPDATA%\com.joxos.neoradar`，避免卸载器删除安装目录时一并删除设置/关注名单。
4. **App 内更新**：使用 `tauri-plugin-updater`；启动时检查，原生确认后下载并安装，Windows NSIS 更新器负责重启。
5. **更新源为 GitHub Releases**：发布 `NeoRadar_<version>_x64-setup.exe`、`.sig` 和 `latest.json`；客户端端点：
   `https://github.com/<owner>/<repo>/releases/latest/download/latest.json`。
6. **签名分离**：Windows 安装器 Authenticode 可选；updater 使用独立的 minisign 私钥，公钥写入 `tauri.conf.json`，私钥只存本机和 GitHub Secrets。
7. **发布自动化**：`.github/workflows/release.yml` 在 `v*` tag 上校验版本、构建 NSIS + updater artifacts、生成 `latest.json` 并发布 GitHub Release。
8. **版本规则**：根目录 `Cargo.toml` 的 `[workspace.package] version` 是唯一来源；`tauri.conf.json` / `package.json` 不重复维护版本。tag 为 `v<version>`；NSIS/updater 只接受更高版本。

## 后果

正面：

- 用户无需信任自签根证书，currentUser 安装通常无 UAC。
- 更新体验在应用内可控，可显示确认/版本信息，不依赖 App Installer。
- 没有包身份/Publisher 冻结，品牌调整成本低。
- Tauri 原生构建，打包链比自定义 MSIX 简单。

负面：

- 不再支持 Microsoft Store；未来上 Store 需要单独 MSIX/Store 方案。
- 无 Authenticode 时首次运行 setup 可能有 SmartScreen 提示。
- updater 私钥/密码丢失将无法继续给老用户发更新；必须离线备份。
- GitHub Releases 有匿名下载限流；更新失败只记日志，用户仍可手动下载。
- NSIS 卸载器/注册表残留多于 MSIX；安装目录固定为 currentUser 路径。
- 安装器和 updater 全量下载，无增量包。

## 迁移

首版尚未公开发布，不存在需要兼容的公开 MSIX 用户：

- 旧测试 MSIX/旧测试便携版由测试者手动卸载；
- 旧 `%LOCALAPPDATA%\NeoRadar\settings.json` / `watchlist.json` 如需保留，手动复制到 `%LOCALAPPDATA%\com.joxos.neoradar`；
- 应用不内置自动迁移。

## 相关文件

- `apps/desktop/src-tauri/tauri.conf.json`：NSIS + updater 配置。
- `apps/desktop/src/lib/updater.ts`：启动时更新检查。
- `scripts/release/build-release.ps1`：本地 NSIS 发布构建。
- `scripts/release/make-latest-json.ps1`：生成 GitHub Release 更新清单。
- `.github/workflows/release.yml`：tag 触发的自动发布。
- `docs/releasing.md`：完整发布步骤和密钥管理。
