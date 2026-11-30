# NeoRadar

World of Warships 对局伴侣重制版：自动发现对局、取回公开战绩、计算双方战力，并支持按玩家复制战绩。使用 Tauri
与 Svelte 5 开发，仅支持 Windows。

## 快速开始

构建需要在支持 Rust 和 pnpm 的 Windows 11 平台上。在仓库根目录执行：

### 同步 pnpm 包

```powershell
pnpm --dir apps/desktop install
```

### 从源码运行

```powershell
pnpm --dir apps/desktop tauri dev
```

`tauri dev` 会自动启动 Vite（`http://127.0.0.1:1420`），不需要另开 `pnpm dev`。

### 编译桌面程序

```powershell
pnpm --dir apps/desktop tauri build --no-bundle
```

产物：

```text
target\release\neoradar.exe
```

### 发布新版本

一条命令完成发布：预检（main 同步、fmt/clippy/test/svelte-check 全绿）→ 升版本 → 生成 CHANGELOG → 本地带资产构建 → 推送并创建 GitHub Release：

```powershell
# 前置（各做一次）：updater 密钥、gh 登录；详见 docs/releasing.md
pnpm --dir apps/desktop tauri signer generate -w "$env:USERPROFILE\.tauri\neoradar-updater.key"
gh auth login

$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'   # 每个会话设一次
pwsh scripts/release/publish.ps1 patch                    # 先 -DryRun 可预演；或 minor / major
```

### 手动构建 NSIS 安装包

安装包由 Tauri 原生 NSIS 生成，更新源是 GitHub Releases：

```powershell
pwsh -NoProfile -File .\scripts\release\build-release.ps1 -Repo Joxos/NeoRadar
```

产物：

```text
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe.sig
target/release/bundle/nsis/latest.json
```

日常发布用上面的 `publish.ps1`；手动构建的这三个文件也可自行上传到 GitHub Release。`.github/workflows/release.yml` 只是手动触发的备用通道（无游戏资产、以 prerelease 发布），完整流程见 [docs/releasing.md](docs/releasing.md)。

普通 `pnpm tauri build` 只生成 NSIS 安装器，不生成 updater 签名/`latest.json`；正式发布必须走 `publish.ps1` 或 `build-release.ps1`。

应用版本只在根目录 `Cargo.toml` 的 `[workspace.package] version` 维护；`tauri.conf.json` 和 `package.json` 不再重复写版本。

### 首次使用

1. 点右上角齿轮，选择 **游戏根目录**（包含 `replays` 与 `profile/clientrunner.log` 的 World of Warships 目录）。
2. 服务器会在加载对局时自动读取 `profile/clientrunner.log`；如果识别失败，先启动一次游戏再重试。

## 功能

- 对局中账号与单船数据查询展示
- 双方战绩可视化
- 离线保存的黑名单和关注名单
- 战斗结算

## 常用命令

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
pnpm --dir apps/desktop check
pnpm --dir apps/desktop build
```

真实网络/文件链路探测：

```powershell
cargo run -p neoradar-providers --example live_probe
cargo run -p neoradar-providers --example live_vortex_probe
cargo run -p neoradar --example live_file_probe
cargo run -p neoradar-infrastructure --example replay_results -- <path-to-wowsreplay>
cargo run -p neoradar-infrastructure --example dump_economy -- "D:\Games\World_of_Warships_CN360\replays"
cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets
$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'; cargo run -p neoradar-asset-extractor
```

## 工程结构

```text
crates/
  domain/            Battle / Participant / 账号与单船统计 / 聚合
  application/       BattleIntake、BattleSource / StatsProvider / WatchList 端口
  game-assets/       资产包清单格式 + 读取层（程序唯一资产目录的解析）
  infrastructure/    replay 读取、资产接口（GameAssetStore）、船只目录、服务器判定、设置、关注名单
  providers/         WG Public、Vortex、HTTP 限流/重试、fallback
apps/
  asset-extractor/   唯一解包入口：客户端 idx/res_packages → apps/desktop/game-assets
  desktop/
    src/             Svelte 5 Quiet Bridge UI
    src-tauri/       Tauri shell、命令/事件、watcher、托盘、NSIS/updater 资源
    game-assets/     抽取产物（生成物，不入 git，见 docs/game-assets.md）
scripts/release/     NSIS 发布脚本、GitHub Release 更新清单、版本读取
assets/brand/        图标源文件与 ICO 生成脚本
docs/                ADR、设计规范与回放结构文档
```

### 包职责

| 包 | 职责 | 文档 |
| --- | --- | --- |
| `crates/domain` | 纯领域模型、统计三态、分队/排序/聚合规则 | [README](crates/domain/README.md) |
| `crates/application` | 端口、`BattleIntake` 加载编排、应用错误 | [README](crates/application/README.md) |
| `crates/game-assets` | 资产包清单格式与读取（无解包代码） | [README](crates/game-assets/README.md) |
| `crates/infrastructure` | 回放/arena、资产接口 `GameAssetStore`、设置、关注名单、路径 | [README](crates/infrastructure/README.md) |
| `crates/providers` | WG Public / Vortex、HTTP、fallback、进度 | [README](crates/providers/README.md) |
| `apps/asset-extractor` | 唯一解包入口：客户端 → `apps/desktop/game-assets`；[文档](docs/game-assets.md) |
| `apps/desktop` | Svelte UI、Tauri 壳、命令/事件/托盘 | — |

## 已知限制

- **CN / RU 的 Vortex 真实链路**：CN 已用真实玩家验证；RU 仍未在本机验证（仅 fixture 覆盖）。本机验证的是 WG Public ASIA、CN Vortex 与 Vortex search/account/ship 结构。
- 解包信息可能随游戏版本升级而失效
- 结算四页按 replay 数据还原，但不是客户端 UI 的完整复刻
- 无法获取的信息
  - 对局中的组队信息
  - 游戏内的舰船排序
  - 效率徽章
- NSIS 安装包已支持应用内更新检查，更新源为 GitHub Releases 的 `latest.json`；需要仓库 Secrets 配置 updater 私钥。未做 Authenticode 签名时，首次运行 setup 可能有 SmartScreen 提示。

## 文档

- [ADR-0001：技术栈、架构与早期 MSIX 决策](docs/ADR-0001-stack-and-packaging.md)
- [ADR-0002：NSIS + GitHub Release 更新](docs/ADR-0002-nsis-github-releases.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [回放（demo）结构全解](docs/replay-demo-structure.md)
- [结算四页与“银币与经验”公式](docs/settlement-economy-formulas.md)
- [基础银币/经验的可拟合模型（30 局研究）](docs/base-earnings-fit.md)
- [NSIS 打包与 GitHub Release 更新](docs/releasing.md)
- [品牌图标源文件与再生成脚本](assets/brand/README.md)
- [发布前代码审查阅读指南](docs/code-review-guide.md)

## License

MIT。领域行为参考自 [ApeRadar](https://github.com/iwvw-per/ApeRadar)（MIT）；NeoRadar 的图标、界面与重写代码归本项目贡献者。
