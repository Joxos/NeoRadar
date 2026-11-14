# NeoApeRadar

World of Warships 对局伴侣的 Windows 重写版：监听 `tempArenaInfo.json` / `.wowsreplay`，取回公开战绩，渲染双方战力，并生成可粘贴到游戏聊天的输出文本。

- 技术栈：Tauri 2（core 2.11.6 / CLI 2.11.5）+ Svelte 5 + TypeScript + Rust
- 平台：Windows 11（x64），MSIX 侧载 + App Installer
- 使用场景：个人自用；不迁移旧版 ApeRadar 数据
- 状态：**walking skeleton 已跑通**（领域模型 / replay 解析 / 内置样例 / Quiet Bridge UI / MSIX 打包脚本）；真实 WG Public 数据源、文件监听与设置页是下一阶段

## 快速开始

```powershell
# 1. 前端依赖
pnpm --dir apps/desktop install

# 2. 开发模式（Vite + Tauri；需要 MSVC 工具链）
& 'C:\Program Files\Microsoft Visual Studio\18\Community\Common7\Tools\Launch-VsDevShell.ps1' -Arch amd64 -HostArch amd64
pnpm --dir apps/desktop tauri dev

# 3. 核心测试
cargo test -p neoradar-domain -p neoradar-application -p neoradar-infrastructure

# 4. 前端类型检查与构建
pnpm --dir apps/desktop check
pnpm --dir apps/desktop build
```

启动后右上角显示 `ASIA` 与 `战斗中`，中间是双方队伍、加权胜率分布和关注命中，底部是可复制的输出文本。

## 文档

- [ADR-0001：技术栈、架构与 MSIX 交付](docs/ADR-0001-stack-and-packaging.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [设计稿](design/mock.html) ｜ 截图：[深色](design/shots/quiet-bridge-dark.png) · [浅色](design/shots/quiet-bridge-light.png) · [详情卡](design/shots/quiet-bridge-detail.png)
- [运行截图（Svelte 真实渲染）](design/shots/app-svelte-dark.png)
- [MSIX 打包与侧载](packaging/README.md)

## 当前结构

```text
crates/
  domain/            Battle / Participant / PlayerStats / 加权胜率 / 排序 / 输出模板
  application/       BattleIntake 用例、BattleSource / StatsProvider 端口
  infrastructure/    arena/replay 读取、样例数据、fixture provider
apps/desktop/
  src/               Svelte 5 + TS（Quiet Bridge UI、设计令牌、SVG 图表）
  src-tauri/         Tauri shell、commands、DTO 映射、窗口能力
packaging/           AppxManifest、MSIX 打包脚本、App Installer 模板
design/              可交互设计稿与走查截图
```

## 已实现

- `tempArenaInfo.json` 与 `.wowsreplay`（`0x12321134` + u32 长度 + JSON）解析；文件共享打开；非法头 / 截断 / 超限保护。
- 领域模型：`StatValue`（Known / Hidden / Unavailable）、加权胜率（5/2/1、20%@60 场）、队伍聚合、BB→CA→DD→CV→SS 排序、输出模板渲染与阈值列表。
- 内置 24 人样例走完 `BattleSource → StatsProvider → Battlefield → OutputText → DTO → UI` 全链路。
- Quiet Bridge 深/浅色 UI：镜像队伍、KDE 对比、关注命中、悬停详情卡、复制输出、无边框标题栏。
- MSIX manifest、`makeappx` + `signtool` 脚本、App Installer 模板；release exe 已打包出未签名 MSIX（约 2.7MB，尚未签名/安装验收）。

## 下一步

1. WG Public / Vortex Provider（限流、重试、隐藏战绩、CN/RU 回退）。
2. `FileSystemWatcher` + 防抖 + 服务器判定；打开/拖放 replay。
3. 设置、关注名单持久化、托盘/热键、截图。
4. MSIX 安装/升级验收；真实 replay 与真实网络 fixture。

## License

MIT。领域行为与图标参考自 [ApeRadar](https://github.com/iwvw-per/ApeRadar)（MIT）；NeoApeRadar 的重写代码与设计归本项目贡献者。

