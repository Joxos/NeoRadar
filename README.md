# NeoApeRadar

World of Warships 对局伴侣的 Windows 重写版：自动发现对局、取回公开战绩、计算双方战力，并支持按玩家复制战绩。

- 技术栈：Tauri 2（core 2.11.6 / CLI 2.11.5）+ Svelte 5 + TypeScript + Rust
- 平台：Windows 11 22H2+（x64），MSIX 侧载
- 状态：**可日常使用的版本**（真实数据源、自动监听、设置、关注名单、托盘、MSIX）
- 数据：不迁移旧版 ApeRadar；不读写游戏进程

## 快速开始

构建/运行需要 Windows 11 x64、Visual Studio 的 C++ 生成工具 + Windows SDK、Rust（MSVC 工具链），以及 Vite+ 提供的 Node/pnpm。第一次运行先安装前端依赖。

### 从源码运行

```powershell
pnpm --dir apps/desktop install

& 'C:\Program Files\Microsoft Visual Studio\18\Community\Common7\Tools\Launch-VsDevShell.ps1' -Arch amd64 -HostArch amd64
pnpm --dir apps/desktop tauri dev
```

`tauri dev` 会自动启动 Vite（`http://127.0.0.1:1420`），不需要另开 `pnpm dev`。

### 编译桌面程序（release）

在仓库根目录 `D:\source\dsh\NeoApeRadar` 执行：

```powershell
pnpm --dir apps/desktop install

& 'C:\Program Files\Microsoft Visual Studio\18\Community\Common7\Tools\Launch-VsDevShell.ps1' -Arch amd64 -HostArch amd64

pnpm --dir apps/desktop tauri build --no-bundle
```

产物：

```text
target\release\neoradar.exe
```

说明：

- 这条命令会先执行 `pnpm build`，把 `apps/desktop/dist` 嵌入 exe，再编译 Rust；不要用单独的 `cargo build` 代替，除非前端 dist 已经是最新。
- 如果报 `link.exe not found`，说明当前 PowerShell 不在 MSVC 环境，先执行上面的 `Launch-VsDevShell.ps1`（VS 路径按本机安装调整）。
- `apps/desktop/src-tauri/tauri.conf.json` 里 `bundle.active` 是 `false`，所以这里用 `--no-bundle`，不生成 MSI/NSIS；安装包见下面的 MSIX。
- `apps/desktop/public/sample-battle.json` 通过 `include_str!` 编进 exe，修改它后需要重新执行 `tauri build`。

### 只编译前端

```powershell
pnpm --dir apps/desktop build
```

产物在 `apps/desktop/dist`，适用于只检查 Svelte/CSS 改动，不生成 exe。

### 首次使用

1. 点右上角齿轮，选择 **游戏根目录**（包含 `replays` 与 `profile/clientrunner.log` 的 World of Warships 目录）。
2. 服务器保持 `自动识别`；如果自动识别失败，手动选择 ASIA / EU / NA / RU / CN。
3. 数据源保持 `自动`：普通服务器走 WG Public，失败回退 Vortex；RU/CN 直接走 Vortex。需要代理时填写 HTTP 代理。
4. 保存后，程序每 1.5 秒检查 `replays` 下的 `tempArenaInfo.json`；开战自动加载。也可以点刷新或“打开回放”。
5. 右键任意玩家行可标记 **正向 / 负向 / 作弊嫌疑 / 清除关注**；关注会持久化并按服务器区分。
6. 战斗结束后中栏头部会出现“结算”按钮；右键任意玩家可复制其战绩。自动复制已移除。
7. 没有安装游戏也可以点中栏“载入样例”查看一份真实的 15.10 回放样例（玩家、战绩、军团标签和结算都取自真实对局）。

### 构建 MSIX

见 [packaging/README.md](packaging/README.md)。本机已生成并签名：

```text
packaging/msix-output/NeoApeRadar_0.1.0.0_x64.msix
```

使用自签证书 `CN=NeoApeRadar Dev`；首次安装前需要把该证书放入本机受信任根（详见打包文档）。

```powershell
# 自动进入 VS Dev Shell、构建 exe、打包并签名
.\packaging\pack-msix.ps1 -Version 0.1.0 -CertThumbprint "<证书指纹>"

# 或者使用 PFX
.\packaging\pack-msix.ps1 -Version 0.1.0 `
  -PfxPath .\packaging\certs\devcert.pfx -PfxPassword "<password>"

# exe 已经构建好时，只重新打包
.\packaging\pack-msix.ps1 -Version 0.1.0 -CertThumbprint "<证书指纹>" -SkipBuild
```

## 功能

- **真实战绩**：WG Public（批量 account list/info/clans + 每名玩家的 ship stats），Vortex（search/account/clans/ship）；限流（默认 100ms 间隔）、重试、超时、HTTP 代理、隐藏战绩、军团标签。CN/RU 的 Vortex 军团标签通过 `/api/accounts/{id}/clans/` 单独取回。
- **账号与单船数据**：像海猴雷达一样把账号（场次、胜率）和单船（场次、胜率、场均伤害）做纵列紧凑堆叠，而不是横向铺开；胜率数字沿用旧版 `ColorStyle=2` 的 47/49/52/54/56/60/65% 分段颜色，不再给数字套色块。
- **成分标签**：还原海猴雷达的方形色块 + 图标（🐵 下等马 / 🏅 上等马 / 🚫 隐藏战绩）；色块是随行高放大的正方形（约 60–78px），相邻行之间只留 2px 左右的分隔缝，色块颜色与数字同一套胜率分段；只保留视觉标签，不显示文字名单，也不再显示“有效人数”。
- **船只目录与图标**：内置 1026 艘船的 2026 版百科数据（中/英名称、舰种、等级、国家）；舰种图标直接采用游戏内 minimap 源 SVG（`gui/fla/minimap/ship_icons/*.svg`，战列双斜杠、巡洋单斜杠、驱逐三角，另有航母/潜艇）。亮色主题使用源文件的 `#333/白`，暗色主题反转为浅色轮廓/深色内形；源文件为竖向 9:16，左侧顺时针 90°、右侧逆时针 90°，盾牌尖端朝中栏，不做水平镜像。等级罗马数字移到船名行（与船名同级），不再挤在舰种图标旁边。
- **真实样例对局**：`apps/desktop/public/sample-battle.json` 和 `sample-results.json` 由真实 15.10 回放生成，玩家、舰船、地图、结算和军团标签都是实际取回的数据，没有手写行。浏览器预览读取同一份 JSON；Tauri 的 `load_sample_battle` 也直接反序列化这份文件。重新生成：`cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>`。
- **首屏与加载**：应用启动即渲染完整三栏结构；没有 `tempArenaInfo` 时只显示骨架占位和“等待对局”，不伪造数据。加载时不再切换整页，只在中栏显示一条进度条和一行进度小字，玩家数据返回时用真实 `done/total` 更新。
- **日志**：战力对比图下方是本次运行的日志区，记录设置载入、对局加载、进度里程碑、关注操作、结算、错误等事件；日志只保留在界面内，不写文件。
- **自己标记**：`tempArenaInfo` 的 relation=0 玩家会显示“你”标记和高亮行。
- **游戏内顺序**：保留 `tempArenaInfo` 的原始队伍顺序（含分队），不再按舰种/战力二次排序。
- **自动加载**：轮询 `replays` 目录、300ms 防抖、启动时只自动加载 10 分钟内写过的对局；支持手动刷新、打开 `.wowsreplay` / `tempArenaInfo.json`。
- **服务器**：读取 `profile/clientrunner.log` 的 `Selected realm:`；支持手动指定、副服务器（跨服对局）。
- **战力对比**：账号胜率 KDE；双方账号/单船平均胜率、单船场均伤害。中栏加宽到 `clamp(360px, 27vw, 430px)`，充分利用玩家数据两侧的空白；不再显示双方有效数据个数。
- **输出**：模板化；每 140 字符分段；输出文本栏和复制按钮均已移除，输出模板也不再在设置中暴露；右键“复制战绩”仍使用旧版海猴雷达的单玩家格式（去掉推广语）。
- **关注名单**：右键正向/负向/作弊切换；点击当前选中状态即取消；不再有关注命中面板。
- **设置**：`%LOCALAPPDATA%\NeoApeRadar\settings.json`，原子写入；关注名单 `watchlist.json`。设置页只保留“游戏与服务器”和“数据源”两栏；输出文本、游戏数据扫描入口已移除。
- **战斗结束与结算**：检测到新的已完成 `.wowsreplay` 时标记“战斗结束”，解析 replay 内的 `playersPublicInfo`，自动打开全屏四页结算：**总览 / 团队 / 个人 / 经济**（胜负、时长、双方伤害/击杀/经验、个人详细数据、基础经济）；关闭后可从战力对比头部的“结算”按钮重新打开。字段索引按当前客户端 build 的常量集中维护，大版本更新需校准。
- **桌面集成**：托盘（显示/隐藏/退出）、窗口位置/大小恢复、无边框标题栏、深/浅色主题。
- **MSIX**：`runFullTrust` + 关闭 AppData/注册表写入虚拟化，侧载后仍使用真实的 `%LOCALAPPDATA%\NeoApeRadar`。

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
```

## 工程结构

```text
crates/
  domain/            Battle / Participant / 账号与单船统计 / 聚合 / 输出模板
  application/       BattleIntake、BattleSource / StatsProvider / WatchList 端口、分段
  infrastructure/    replay 读取、船只目录、服务器判定、设置、关注名单
  providers/         WG Public、Vortex、HTTP 限流/重试、fallback
apps/desktop/
  src/               Svelte 5 Quiet Bridge UI
  src-tauri/         Tauri shell、命令/事件、watcher、托盘、MSIX 资源
packaging/           AppxManifest、MSIX 打包脚本、App Installer 模板
docs/                ADR、设计规范与回放结构文档
```

## 已知限制

- **CN / RU 的 Vortex 真实链路**：CN 已用真实玩家验证；RU 仍未在本机验证（仅 fixture 覆盖）。本机验证的是 WG Public ASIA、CN Vortex 与 Vortex search/account/ship 结构。
- 结算字段索引集中在 `crates/infrastructure/src/replay_results.rs`，按当前 15.10 客户端常量维护；游戏大版本更新后可能需要校准。`wows_replays` 解析器也不保证支持未来 replay 容器格式。
- 结算的**经济页**只解析 replay 中的基础经济数组；服务费、信号旗、涂装、加成等明细未接入，个人页的勋带/命中分布也未接入，因此是“尽量复刻”而不是完整游戏结算。
- 截图按钮目前只提示“下一阶段接入”；截图尚未实现。
- App Installer 自动更新需要自己托管 `.msix` + `.appinstaller`；当前是手动安装/升级。
- 旧版 ApeRadar 的 user.config / WatchList 不迁移；不读取 `%LOCALAPPDATA%\ApeRadar`。
- 船只目录是内置版本，尚未做自动更新；新船会显示 `#id`。
- 没有结构化文件日志；运行日志只保留在界面中。
- 舰种图标直接来自本地 15.10 客户端，升级大版本后若路径或图形变化需要重新提取；图标为 Wargaming 游戏资源，仅作界面兼容使用。
- Store 分发暂不支持：侧载 manifest 用了 `unvirtualizedResources` 受限能力。

## 文档

- [ADR-0001：技术栈、架构与 MSIX 交付](docs/ADR-0001-stack-and-packaging.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [回放（demo）结构全解](docs/replay-demo-structure.md)
- [MSIX 打包与侧载](packaging/README.md)

## License

MIT。领域行为与图标参考自 [ApeRadar](https://github.com/iwvw-per/ApeRadar)（MIT）；NeoApeRadar 的重写代码与设计归本项目贡献者。
