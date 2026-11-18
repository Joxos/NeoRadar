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

如果 `pnpm --dir apps/desktop tauri dev` 仍报 `'tauri' 不是内部或外部命令`，改用 `pnpm --dir apps/desktop exec tauri dev`：`exec` 会直接运行 `apps/desktop/node_modules/.bin/tauri`。项目已移除 package.json 里冗余的同名 `tauri` script；`pnpm tauri` 现在直接解析本地 bin，不再先执行 script。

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
- **船只目录与图标**：内置 1026 艘船的 2026 版百科数据（中/英名称、舰种、等级、国家）；舰种图标运行时从游戏客户端解包（`gui/fla/minimap/ship_icons/minimap_*.svg`，战列双斜杠、巡洋单斜杠、驱逐三角，另有航母/潜艇），源文件为竖向 9:16，左侧顺时针 90°、右侧逆时针 90°，盾牌尖端朝中栏，不做水平镜像；源文件是给亮色面的 `#333/白`，暗色主题整体反转。等级罗马数字移到船名行（与船名同级），不再挤在舰种图标旁边。
- **真实样例对局**：`apps/desktop/public/sample-battle.json` 和 `sample-results.json` 由真实 15.10 回放生成，玩家、舰船、地图、结算和军团标签都是实际取回的数据，没有手写行。浏览器预览读取同一份 JSON；Tauri 的 `load_sample_battle` 也直接反序列化这份文件。`sample-results.json` 目前由 46_Estuary（2026-11-16）回放生成，包含四页结算；`sample-battle.json` 仍是 50_Gold_harbor 的 12v12 数据。重新生成：`cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>`（对局），`cargo run -p neoradar --example dump_results_sample -- <path-to.wowsreplay>`（结算）。
- **首屏与加载**：应用启动即渲染完整三栏结构；没有 `tempArenaInfo` 时只显示骨架占位和“等待对局”，不伪造数据。加载时不再切换整页，只在中栏显示一条进度条和一行进度小字，玩家数据返回时用真实 `done/total` 更新。
- **日志**：战力对比图下方 RUN LOG 是当前会话的即时 UI 视图，只有级别和消息；Rust 与前端统一通过 `tauri-plugin-log` 输出到 stdout 和 `%LOCALAPPDATA%\com.joxos.neoradar\logs\NeoApeRadar.log`，默认 `Info` 级别、单文件 5MB 轮转保留一份。分类包括 `load` / `provider` / `results` / `watch` / `settings` / `preview` / `ui`。
- **自己标记**：`tempArenaInfo` 的 relation=0 玩家会显示“你”标记和高亮行。
- **游戏内顺序**：保留 `tempArenaInfo` 的原始队伍顺序（含分队），不再按舰种/战力二次排序。
- **自动加载**：轮询 `replays` 目录、300ms 防抖、启动时只自动加载 10 分钟内写过的对局；支持手动刷新、打开 `.wowsreplay` / `tempArenaInfo.json`。
- **服务器**：读取 `profile/clientrunner.log` 的 `Selected realm:`；支持手动指定、副服务器（跨服对局）。
- **战力对比**：账号胜率 KDE；双方账号/单船平均胜率、单船场均伤害。中栏加宽到 `clamp(360px, 27vw, 430px)`，充分利用玩家数据两侧的空白；不再显示双方有效数据个数。
- **输出**：模板化；每 140 字符分段；输出文本栏和复制按钮均已移除，输出模板也不再在设置中暴露；右键“复制战绩”仍使用旧版海猴雷达的单玩家格式（去掉推广语）。
- **关注名单**：右键正向/负向/作弊切换；点击当前选中状态即取消；不再有关注命中面板。
- **设置**：`%LOCALAPPDATA%\NeoApeRadar\settings.json`，原子写入；关注名单 `watchlist.json`。设置页只保留“游戏与服务器”和“数据源”两栏；输出文本、游戏数据扫描入口已移除。
- **战斗结束与结算**：检测到新的已完成 `.wowsreplay` 时标记“战斗结束”，解析 replay 的公共战绩、每敌人 `interactions` 与私有经济数组，自动打开全屏四页结算：**个人成绩 / 队伍成绩 / 详细报告 / 银币与经验**。个人页含战斗所得、战斗表现勋带（折行排布）、被击毁信息，以及全局经验右侧的**效率徽章（卓越印记/精通徽章）与本场成就展示**（hover 按解包出的 `AchievementTooltip`/`TooltipMarkOfExcellencePersonal`/`TooltipMastery` 模板显示名称、类型、获得、描述与限制）；队伍页按经验排序（表头击沉/击落/经验/成就四列可点击排序，表头与数据共用同一张表）、击沉舰船的名称/玩家名与船标按游戏内样式镂空（客户端 `ship_dead_icons` 素材 + 透明填充细描边）、右键打关注 tag；详细报告含受伤敌舰伤害轮播（支持滚轮横滚）；银币与经验按无高账/战舰高账两列还原获得、加成、支出与最终收益（逐行向上取整）。打开历史回放或载入样例会自动带出对应结算，“结算”按钮直接可用。基础银币/经验直接取 demo 的 `init_economics[0]/[3]`；字段索引按当前客户端 build 的常量集中维护，大版本更新需校准。
- **游戏内资产解包**：游戏内素材不入库，由 `crates/infrastructure/src/game_assets.rs` 一个模块统一负责：运行时从游戏安装目录（`bin/<build>/idx` + `res_packages`，ISFP 容器）解包所需资产，以统一的 `GameAssetsDto` 表示（base64 blob + 名称/颜色表）供 UI 使用。覆盖：每艘船剪影（`ship_icons`/`ship_dead_icons`）、舰种 SVG、勋带（`gui/ribbons`）、成就图标与名称（`gui/achievements` + `global.mo`）、队伍成绩表头图标（`gui/service_kit/battle_results/icon_stat_*`）。没有游戏安装时这些素材一律不显示，不使用合成替代。探测命令：`cargo run -p neoradar-infrastructure --example game_assets_probe -- <游戏根目录>`。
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
cargo run -p neoradar-infrastructure --example dump_economy -- "D:\Games\World_of_Warships_CN360\replays"
cargo run -p neoradar-infrastructure --example game_assets_probe -- "D:\Games\World_of_Warships_CN360"
```

## 工程结构

```text
crates/
  domain/            Battle / Participant / 账号与单船统计 / 聚合 / 输出模板
  application/       BattleIntake、BattleSource / StatsProvider / WatchList 端口、分段
  infrastructure/    replay 读取、游戏资产解包（game_assets）、船只目录、服务器判定、设置、关注名单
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
- 结算四页按 replay 数据还原，但不是客户端 UI 的像素级复刻：游戏内素材（船剪影、勋带、成就图标、表头图标）由 `game_assets` 模块运行时解包，成就 hover 显示名称/图标列表；详细报告 hover 明细文本由混淆的 `BattleResultsStructuredSystem` 生成，无法从解包文件得到，故 hover 暂保持现状；详细报告只对录制者（自己）存在完整的 per-enemy `interactions`，其他玩家的详细报告不在 replay 里。
- **解包不到、报告“未知”的项目（未臆测）**：① 战斗中队伍列表的排序规则在数据层 `team.ally.sortedAlive`（混淆脚本），UI 只按给定顺序渲染，本应用的主界面排序采用原版 ApeRadar 的“舰种→等级→胜率”规则（`D:\source\forks\ApeRadar`）；② “战斗表现”勋带的完整排列规则由混淆脚本生成的 `personal.ribbons` 决定，仅实测样例中出现的 6 条保持实测相对顺序，其余按数据顺序追加（游戏内位置未知）；③ 军团标签颜色取自服务器字段 `clanExtended.color`（Vortex `/api/accounts/{id}/clans/` 的 `color`，与游戏同源，已接入），“军团等级→颜色”映射不存在于客户端文件、WG Public API 也没有 level/color 字段（实测），故仍无法按等级推算；④ 队伍成绩行末的排位军衔章（`gui/ranks/numbers_small/league_<league>_<rank>.png`）素材可解包，但 replay/接口里没有玩家军衔数据，无法显示；⑤ 成就 hover 模板中的“总分/最近获得/所使用的战舰”三行是账号数据（replay 不含），未显示；⑥ 效率徽章数据仅 Vortex 提供（WG 系服务器无），且实测抽样的 24 名玩家港口内均无已获得的卓越印记（字段结构按解包模板容错解析，`percent/battlesLeft/receivedDate` 键名未经非空样本验证）。
- 四页不重新推算战斗内基础收益：`init_economics[0]/[3]` 直接采用 demo 结果，因此目标类型/等级、击杀奖励、伤害占比、占领/点亮等规则都已包含在内；[公式文档](docs/settlement-economy-formulas.md) 的公式只覆盖基础值之后的显示层。[基础收益拟合研究](docs/base-earnings-fit.md) 给出了 30 局的统计近似（PvP XP R² 0.892/MAE 78，银币 R² 0.703/MAE 21k），但它是研究用，不替换页面精确值。
- 经济页的公式在 30 场本机回放上与逐项数字对齐（750/750）；`premium_type` 0/1、惩罚/补偿/deficit、涂装/信号旗/收益加成非零、SSE、负净收益等分支没有截图真值，按同一公式处理；`FIRST_WIN` 显示为“每日获胜奖励 +N%”。WG 高级账号（type=1）的列标题/系数未在本批出现。
- 战斗开始时间按本机时区显示，格式与游戏内一致（日期在前：`16.11.2026  23:56`）；地图中文名是内置的 30 场样本映射，未覆盖的新地图回退到内部名。
- 截图功能与展示已整体移除（标题栏不再有截图按钮）。
- App Installer 自动更新需要自己托管 `.msix` + `.appinstaller`；当前是手动安装/升级。
- 旧版 ApeRadar 的 user.config / WatchList 不迁移；不读取 `%LOCALAPPDATA%\ApeRadar`。
- 船只目录是内置版本，尚未做自动更新；新船会显示 `#id`。
- 日志文件是单文件轮转（KeepOne），没有长期归档/UI 导出；RUN LOG 只在当前会话内存中，重启清空。
- 舰种图标、船剪影等游戏素材为 Wargaming 游戏资源，运行时从本地客户端解包、仅作界面兼容使用，仓库不保存游戏内素材；升级大版本后若解包路径变化，`game_assets` 模块需要同步调整。
- Store 分发暂不支持：侧载 manifest 用了 `unvirtualizedResources` 受限能力。

## 文档

- [ADR-0001：技术栈、架构与 MSIX 交付](docs/ADR-0001-stack-and-packaging.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [回放（demo）结构全解](docs/replay-demo-structure.md)
- [结算四页与“银币与经验”公式](docs/settlement-economy-formulas.md)
- [基础银币/经验的可拟合模型（30 局研究）](docs/base-earnings-fit.md)
- [MSIX 打包与侧载](packaging/README.md)

## License

MIT。领域行为与图标参考自 [ApeRadar](https://github.com/iwvw-per/ApeRadar)（MIT）；NeoApeRadar 的重写代码与设计归本项目贡献者。
