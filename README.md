# NeoApeRadar

World of Warships 对局伴侣的 Windows 重写版：自动发现对局、取回公开战绩、计算双方战力，并生成可粘贴到游戏聊天的输出文本。

- 技术栈：Tauri 2（core 2.11.6 / CLI 2.11.5）+ Svelte 5 + TypeScript + Rust
- 平台：Windows 11 22H2+（x64），MSIX 侧载
- 状态：**可日常使用的版本**（真实数据源、自动监听、设置、关注名单、托盘、MSIX）
- 数据：不迁移旧版 ApeRadar；不读写游戏进程

## 快速开始

### 从源码运行

```powershell
pnpm --dir apps/desktop install

& 'C:\Program Files\Microsoft Visual Studio\18\Community\Common7\Tools\Launch-VsDevShell.ps1' -Arch amd64 -HostArch amd64
pnpm --dir apps/desktop tauri dev
```

### 首次使用

1. 点右上角齿轮，选择 **游戏根目录**（包含 `replays` 与 `profile/clientrunner.log` 的 World of Warships 目录）。
2. 服务器保持 `自动识别`；如果自动识别失败，手动选择 ASIA / EU / NA / RU / CN。
3. 数据源保持 `自动`：普通服务器走 WG Public，失败回退 Vortex；RU/CN 直接走 Vortex。需要代理时填写 HTTP 代理。
4. 保存后，程序每 1.5 秒检查 `replays` 下的 `tempArenaInfo.json`；开战自动加载。也可以点刷新或“打开回放”。
5. 右键任意玩家行可标记 **正向 / 负向 / 作弊嫌疑 / 清除关注**；关注会持久化并按服务器区分。
6. 底部输出文本可手动复制；右键任意玩家可复制其战绩。自动复制已移除。

### 构建 MSIX

见 [packaging/README.md](packaging/README.md)。本机已生成并签名：

```text
packaging/msix-output/NeoApeRadar_0.1.0.0_x64.msix
```

使用自签证书 `CN=NeoApeRadar Dev`；首次安装前需要把该证书放入本机受信任根（详见打包文档）。

## 功能

- **真实战绩**：WG Public（批量 account list/info/clans + 每名玩家的 ship stats），Vortex（search/account/ship）；限流（默认 100ms 间隔）、重试、超时、HTTP 代理、隐藏战绩、军团标签。
- **账号与单船数据**：像海猴雷达一样把账号（场次、胜率）和单船（场次、胜率、场均伤害）做纵列紧凑堆叠，而不是横向铺开；胜率数字沿用旧版 `ColorStyle=2` 的 47/49/52/54/56/60/65% 分段颜色，不再给数字套色块。
- **成分标签**：还原海猴雷达的方形色块 + 图标（🐵 下等马 / 🏅 上等马 / 🚫 隐藏战绩），色块填满整行高度、直角无圆角；色块颜色与数字同一套胜率分段；只保留视觉标签，不显示文字名单。
- **船只目录与图标**：内置 1026 艘船的 2026 版百科数据（中/英名称、舰种、等级、国家）；舰种图标使用游戏内 minimap 的切角图标（战列两杠、巡洋一杠、驱逐三角，另有航母/潜艇），内联 SVG 按主题自适应（深色浅色下轮廓/舰种色自动反转），等级数字跟在图标右侧而不是右下角。
- **自己标记**：`tempArenaInfo` 的 relation=0 玩家会显示“你”标记和高亮行。
- **游戏内顺序**：保留 `tempArenaInfo` 的原始队伍顺序（含分队），不再按舰种/战力二次排序。
- **自动加载**：轮询 `replays` 目录、300ms 防抖、启动时只自动加载 10 分钟内写过的对局；支持手动刷新、打开 `.wowsreplay` / `tempArenaInfo.json`。
- **服务器**：读取 `profile/clientrunner.log` 的 `Selected realm:`；支持手动指定、副服务器（跨服对局）。
- **战力对比**：账号胜率 KDE；双方账号/单船平均胜率、单船场均伤害。按要求不显示阵容构成。
- **输出**：模板化；每 140 字符分段；手动复制。右键“复制战绩”使用旧版海猴雷达的单玩家格式（去掉推广语）。
- **关注名单**：右键正向/负向/作弊切换；点击当前选中状态即取消；另有独立“取消关注”；不再有关注命中面板。
- **设置**：`%LOCALAPPDATA%\NeoApeRadar\settings.json`，原子写入；关注名单 `watchlist.json`。已移除自动复制、上等马/下等马/隐藏马阈值与名单。
- **战斗结束与结算**：检测到新的已完成 `.wowsreplay` 时标记“战斗结束”，解析 replay 内的 `playersPublicInfo`，自动打开全屏四页结算：**总览 / 团队 / 个人 / 经济**（胜负、时长、双方伤害/击杀/经验、个人详细数据、基础经济）；关闭后可从输出栏“查看结算”重新打开。字段索引按当前客户端 build 的常量集中维护，大版本更新需校准。
- **游戏数据（仅展示）**：设置里可扫描指定游戏目录，读取 `game_info.xml`、本地化 `global.mo` 和 `scripts.zip`；从本地化中列出 1,327 条船名，并展示内置结算字段索引。船名可自动读取；GameParams 的舰种/等级/ID 映射在 `res_packages` 里，字段索引来自 wows-constants（不是安装目录的散装数据），页内会明确标注。扫描不修改内置船只目录/字段。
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
design/              可交互设计稿与走查截图
docs/                ADR 与设计规范
```

## 已知限制

- **CN / RU 的 Vortex 真实链路**：CN 已用真实玩家验证；RU 仍未在本机验证（仅 fixture 覆盖）。本机验证的是 WG Public ASIA、CN Vortex 与 Vortex search/account/ship 结构。
- 结算字段索引集中在 `crates/infrastructure/src/replay_results.rs`，按当前 15.10 客户端常量维护；游戏大版本更新后可能需要校准。`wows_replays` 解析器也不保证支持未来 replay 容器格式。
- 游戏数据扫描只能直接读散装本地化/脚本包；GameParams、图标包在 `res_packages` 内，需要额外的包解包器；`scripts.zip` 是编译后的 pyc，结算字段索引仍来自内置 wows-constants，不能只靠安装目录自动推导。
- 结算的**经济页**只解析 replay 中的基础经济数组；服务费、信号旗、涂装、加成等明细未接入，个人页的勋带/命中分布也未接入，因此是“尽量复刻”而不是完整游戏结算。
- 截图按钮目前只提示“下一阶段接入”；截图尚未实现。
- App Installer 自动更新需要自己托管 `.msix` + `.appinstaller`；当前是手动安装/升级。
- 旧版 ApeRadar 的 user.config / WatchList 不迁移；不读取 `%LOCALAPPDATA%\ApeRadar`。
- 船只目录是内置版本，尚未做自动更新；新船会显示 `#id`。
- 没有结构化文件日志；错误显示在 UI 中。
- Store 分发暂不支持：侧载 manifest 用了 `unvirtualizedResources` 受限能力。

## 文档

- [ADR-0001：技术栈、架构与 MSIX 交付](docs/ADR-0001-stack-and-packaging.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [MSIX 打包与侧载](packaging/README.md)
- 设计稿：[交互原型](design/mock.html) ｜ 截图：[深色](design/shots/quiet-bridge-dark.png) · [浅色](design/shots/quiet-bridge-light.png) · [详情卡](design/shots/quiet-bridge-detail.png)
- 实现截图：[主界面（深色）](design/shots/app-svelte-dark.png) · [主界面（浅色）](design/shots/app-svelte-light.png) · [设置](design/shots/app-settings.png) · [首次运行](design/shots/app-onboarding.png) · [右键菜单](design/shots/app-menu.png) · [游戏数据](design/shots/app-game-data.png)
- 结算截图：[总览](design/shots/app-results-overview.png) · [团队](design/shots/app-results-team.png) · [个人](design/shots/app-results-personal.png) · [经济](design/shots/app-results-economy.png)

## License

MIT。领域行为与图标参考自 [ApeRadar](https://github.com/iwvw-per/ApeRadar)（MIT）；NeoApeRadar 的重写代码与设计归本项目贡献者。
