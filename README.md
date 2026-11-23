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

### 构建 NSIS 安装包

安装包由 Tauri 原生 NSIS 生成，更新源是 GitHub Releases：

```powershell
# 先生成一次 updater 密钥（只需一次；详见 docs/releasing.md）
pnpm --dir apps/desktop tauri signer generate `
  -w "$env:USERPROFILE\.tauri\neoradar-updater.key"

# 构建 NSIS + .sig + latest.json
pwsh -NoProfile -File .\scripts\release\build-release.ps1 -Repo <owner>/<repo>
```

产物：

```text
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe
target/release/bundle/nsis/NeoRadar_0.1.0_x64-setup.exe.sig
target/release/bundle/nsis/latest.json
```

将这三个文件上传到 GitHub Release（tag `v0.1.0`）。`.github/workflows/release.yml` 会在推送 `v*` tag 时自动完成构建和发布；完整步骤见 [docs/releasing.md](docs/releasing.md)。

`<owner>/<repo>` 要换成实际 GitHub 仓库；GitHub Actions 使用 `github.repository` 自动注入。普通 `pnpm tauri build` 只生成 NSIS 安装器，不生成 updater 签名/`latest.json`；发布必须用 `build-release.ps1` 或 release workflow。

应用版本只在根目录 `Cargo.toml` 的 `[workspace.package] version` 维护；`tauri.conf.json` 和 `package.json` 不再重复写版本。

### 首次使用

1. 点右上角齿轮，选择 **游戏根目录**（包含 `replays` 与 `profile/clientrunner.log` 的 World of Warships 目录）。
2. 服务器会在加载对局时自动读取 `profile/clientrunner.log`；如果识别失败，先启动一次游戏再重试。
3. 数据源保持 `自动`：普通服务器走 WG Public，失败回退 Vortex；RU/CN 直接走 Vortex。需要代理时填写 HTTP 代理。
4. 保存后，程序每 1.5 秒检查 `replays` 下的 `tempArenaInfo.json`；开战自动加载。也可以点刷新或“打开回放”。
5. 右键任意玩家行可标记 **正向 / 负向 / 作弊嫌疑 / 清除关注**；关注会持久化并按服务器区分。
6. 战斗结束后中栏头部会出现“结算”按钮；右键任意玩家可复制其战绩。自动复制已移除。

## 功能

- **真实战绩**：WG Public（批量 account list/info/clans + 每名玩家的 ship stats），Vortex（search/account/clans/ship）；每名玩家的取数四条并发，限流器仍按默认 100ms 间隔排队；支持重试、超时、HTTP 代理、隐藏战绩、军团标签。CN/RU 的 Vortex 军团标签通过 `/api/accounts/{id}/clans/` 单独取回。
- **账号与单船数据**：像海猴雷达一样把账号（场次、胜率）和单船（场次、胜率、场均伤害）做纵列紧凑堆叠，而不是横向铺开；胜率数字沿用旧版 `ColorStyle=2` 的 47/49/52/54/56/60/65% 分段颜色，不再给数字套色块。
- **成分标签**：方形色块 + 单色符号（▼ 偏低 / ▲ 优秀 / ⊘ 隐藏战绩）；色块是随行高放大的正方形（约 60–78px），相邻行之间只留 2px 左右的分隔缝，色块颜色与数字同一套胜率分段；只保留视觉标签，不显示文字名单，也不再显示“有效人数”。
- **船只目录与图标**：船只名称/舰种/等级/国家在运行时从游戏客户端 `GameParams.data` + `global.mo` 解析，仓库不保存船只目录；解析失败时回退 `#id`。舰种图标运行时从游戏客户端解包（`gui/fla/minimap/ship_icons/minimap_*.svg`，战列双斜杠、巡洋单斜杠、驱逐三角，另有航母/潜艇），源文件为竖向 9:16，左侧顺时针 90°、右侧逆时针 90°，盾牌尖端朝中栏，不做水平镜像；源文件是给亮色面的 `#333/白`，暗色主题整体反转。主界面每条玩家/舰船信息单行显示：**军团标签、玩家名、舰种图标、等级、船名**；等级罗马数字紧跟在舰种图标后。
- **测试 fixture**：`apps/desktop/public/sample-battle.json` 和 `sample-results.json` 由真实 15.10 回放生成，只用于浏览器预览和契约测试，不再作为应用内“载入样例”功能；Tauri 命令与中栏入口已移除。`sample-results.json` 目前由 46_Estuary（2026-11-16）回放生成，`sample-battle.json` 仍是 50_Gold_harbor 的 12v12 数据。重新生成（`WOWS_GAME_PATH` 指向游戏根目录）：`$env:WOWS_GAME_PATH='C:\Games\World_of_Warships'; cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>`（对局），`cargo run -p neoradar --example dump_results_sample -- <path-to.wowsreplay>`（结算），资产包 `apps/desktop/game-assets`（先 `cargo run -p neoradar-asset-extractor`，`generate_sample`/`dump_results_sample` 通过 `NEORADAR_GAME_ASSETS` 指向它）。
- **首屏与加载**：应用启动即渲染完整三栏结构；没有 `tempArenaInfo` 时只显示骨架占位和“等待对局”，不伪造数据。加载时不再切换整页，只在中栏显示一条进度条和一行进度小字，玩家数据返回时用真实 `done/total` 更新。
- **日志**：战力对比图下方 RUN LOG 是当前会话的即时 UI 视图，只有级别和消息；Rust 与前端统一通过 `tauri-plugin-log` 输出到 stdout 和 `%LOCALAPPDATA%\com.joxos.neoradar\logs\NeoRadar.log`，默认 `Info` 级别、单文件 5MB 轮转保留一份。分类包括 `load` / `provider` / `results` / `watch` / `settings` / `update` / `preview` / `ui`。
- **自己标记**：`tempArenaInfo` 的 relation=0 玩家会显示“你”标记和高亮行。
- **排序**：主界面按原版 ApeRadar 默认 `PlayerListSortBy=0` 排列：舰种（AirCarrier → Battleship → Cruiser → Destroyer → Submarine）→ 等级降序 → 账号胜率降序。**没有国家排序**；完全相同键的玩家保持 `tempArenaInfo` 原始顺序（稳定排序），分队不会额外分组。
- **自动加载**：轮询 `replays` 目录、300ms 防抖、启动时只自动加载 10 分钟内写过的对局；顶部“自动刷新”开关可暂停自动加载，打开历史 `.wowsreplay` 会自动暂停，避免几秒后被当前对局替换；支持手动刷新、打开 `.wowsreplay` / `tempArenaInfo.json`。
- **服务器**：读取 `profile/clientrunner.log` 的 `Selected realm:`；单服务器自动识别，不支持手动指定或副服务器。
- **战力对比**：账号胜率 KDE（横轴按本场双方数据自适应，限制在 0–100%，不再固定满轴）；双方账号/单船平均胜率、单船场均伤害。中栏使用自适应上下限（`--analysis-min` / `--analysis-max`，首选取 `27vw`），在窄窗口收缩、宽窗口放宽；图表用 `ResizeObserver` 按实际宽高重算坐标（点、均线、刻度、标签都随容器缩放），不再绑定 400×320 画布；不再显示双方有效数据个数。
- **输出**：输出文本链路已整体移除；右键“复制战绩”仍使用旧版海猴雷达的单玩家格式（去掉推广语）。
- **关注名单**：右键正向/负向/作弊切换；点击当前选中状态即取消；不再有关注命中面板。
- **设置**：`%LOCALAPPDATA%\com.joxos.neoradar\settings.json`，原子写入；关注名单 `watchlist.json`。设置页只保留“游戏”和“数据源”两栏；游戏数据扫描入口已移除。
- **战斗结束与结算**：检测到新的已完成 `.wowsreplay` 时标记“战斗结束”，解析 replay 的公共战绩、每敌人 `interactions` 与私有经济数组，自动打开全屏四页结算：**个人成绩 / 队伍成绩 / 详细报告 / 银币与经验**。个人页含战斗所得、战斗表现勋带（折行排布）、被击毁信息（按客户端 `IDS_BATTLE_STATS_DAMAGED_BY_<weapon>` 整句显示，客户端没有该 id 的文案时回退同族 `_0`；文案来自运行时解包或随发布的数据快照，代码里不写游戏文案），以及全局经验右侧的**效率徽章（卓越印记/精通徽章）与本场成就图标/名称**（不做成就描述 hover）；队伍页按经验排序（表头击沉/击落/经验/成就四列可点击排序，表头与数据共用同一张表），最前单独一列用 `A/B/C` 标出同一预编队（replay `playersPublicInfo[8] prebattle_id`，同队同组同字母），击沉舰船的名称/玩家名与船标按游戏内样式显示深钢蓝色字样（客户端 `ship_dead_icons` 素材 + 深色文字）、右键打关注 tag；详细报告含受伤敌舰伤害轮播（支持滚轮横滚）；银币与经验按无高账/战舰高账两列还原获得、加成、支出与最终收益（逐行向上取整）。打开历史回放会自动带出对应结算，“结算”按钮直接可用。基础银币/经验直接取 demo 的 `init_economics[0]/[3]`；字段索引按当前客户端 build 的常量集中维护，大版本更新需校准。
- **游戏内资产**：一个抽取应用、一个目录、一个接口（详见[游戏资产文档](docs/game-assets.md)）。`apps/asset-extractor` 是唯一读取客户端 `bin/<build>/idx` + `res_packages` 的程序，把全量资产（每艘船剪影与沉船剪影、舰种 SVG、勋带、成就图标与名称、精通/卓越印记、客户端文案、船只目录）抽取到 `apps/desktop/game-assets/`（生成物，不入 git，只提交 `.gitkeep`；`tauri.conf.json` 以 resource `game-assets/` 打进安装包，`build-release.ps1` 在 `WOWS_GAME_PATH` 存在时自动重抽）。程序运行时只通过 `neoradar_infrastructure::GameAssetStore` 使用资产：`ship_catalog()` 提供船名/舰种/等级/国家，`snapshot()` 提供一局的图标、成就名与结算文案（`GameAssetsDto`；结算页的勋带名、地图名、战报/economy 行名、被击毁句等全部按客户端 key 从 `texts` 取），不再在运行时解包，也不在代码里写游戏文案或船名（个别客户端没有独立 key 的文案除外，见[游戏资产文档](docs/game-assets.md)）。没有资产包时界面降级：无图标/文案、船名回退 `#id`，不使用合成替代。命令：抽取 `cargo run -p neoradar-asset-extractor`；探测 `cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets`。
- **桌面集成**：托盘（显示/隐藏/退出）、窗口位置/大小恢复、无边框标题栏、深/浅色主题。
- **NSIS 安装与更新**：Tauri NSIS `currentUser` 安装到 `%LOCALAPPDATA%\NeoRadar`，通常不需要管理员；用户数据在 `%LOCALAPPDATA%\com.joxos.neoradar`。启动时通过 Tauri updater 检查 GitHub Releases 的 `latest.json`，确认后下载并安装，Windows 更新器会重启应用。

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
- 结算字段索引集中在 `crates/infrastructure/src/replay_results.rs`，按当前 15.10 客户端常量维护；游戏大版本更新后可能需要校准。`wows_replays` 解析器也不保证支持未来 replay 容器格式。若 `.wowsreplay` 旁仍有 `.wowsreplay.temp`，说明客户端尚未完成 finalize，应用会跳过自动结算，手动打开会明确提示。
- **游戏资产包不进版本库**：`apps/desktop/game-assets/` 由 `neoradar-asset-extractor` 生成（本机 15.10 约 11.5 MB），`.gitignore` 只保留 `.gitkeep`。带资产的安装包需要在有游戏安装的机器上抽取后打包（`build-release.ps1` 在 `WOWS_GAME_PATH` 存在时自动重抽）；GitHub Actions 的 CI 产物不含资产——启动、对战、结算仍可用，但结算页的文案标签为空（不合成）、没有图标，船名回退 `#id`。
- 组队/预编队信息只在结算队伍页显示：`tempArenaInfo.json` 不提供 `prebattle_id`，所以主界面无法可靠推断组队关系；结算页从 replay 的 `playersPublicInfo[8]` 读取，只在同组人数大于 1 时在最前列标 `A/B/C`。
- 结算四页按 replay 数据还原，但不是客户端 UI 的像素级复刻：游戏内素材（船剪影、勋带、成就图标、表头图标）由 `GameAssetStore` 从抽取出的资产包读取，成就只显示图标与名称；详细报告 hover 明细文本由混淆的 `BattleResultsStructuredSystem` 生成，无法从解包文件得到，故 hover 暂保持现状；详细报告只对录制者（自己）存在完整的 per-enemy `interactions`，其他玩家的详细报告不在 replay 里。
- **解包不到、报告“未知”的项目（未臆测）**：① 战斗中队伍列表的排序规则在数据层 `team.ally.sortedAlive`（混淆脚本），本应用主界面排序采用原版 ApeRadar 的“舰种→等级→账号胜率”规则（`D:\source\forks\ApeRadar` 的 `CustomSorterByShipTypeAndShipTierAndWinrateDescending`），没有国家排序；② “战斗表现”勋带的完整排列规则由混淆脚本生成的 `personal.ribbons` 决定，仅实测样例中出现的 6 条保持实测相对顺序，其余按数据顺序追加（游戏内位置未知）；③ 军团标签颜色取自服务器字段 `clanExtended.color`（Vortex `/api/accounts/{id}/clans/` 的 `color`，与游戏同源，已接入），“军团等级→颜色”映射不存在于客户端文件、WG Public API 也没有 level/color 字段（实测），故仍无法按等级推算；④ 队伍成绩行末的排位军衔章（`gui/ranks/numbers_small/league_<league>_<rank>.png`）素材可解包，但 replay/接口里没有玩家军衔数据，无法显示；⑤ 成就描述/限制已从 UI 移除，不再请求或渲染这些字段；⑥ 效率徽章数据仅 Vortex 提供（WG 系服务器无），且实测抽样的 24 名玩家港口内均无已获得的卓越印记（字段结构按解包模板容错解析，`percent/battlesLeft/receivedDate` 键名未经非空样本验证）。
- 四页不重新推算战斗内基础收益：`init_economics[0]/[3]` 直接采用 demo 结果，因此目标类型/等级、击杀奖励、伤害占比、占领/点亮等规则都已包含在内；[公式文档](docs/settlement-economy-formulas.md) 的公式只覆盖基础值之后的显示层。[基础收益拟合研究](docs/base-earnings-fit.md) 给出了 30 局的统计近似（PvP XP R² 0.892/MAE 78，银币 R² 0.703/MAE 21k），但它是研究用，不替换页面精确值。
- 经济页的公式在 30 场本机回放上与逐项数字对齐（750/750）；`premium_type` 0/1、惩罚/补偿/deficit、涂装/信号旗/收益加成非零、SSE、负净收益等分支没有截图真值，按同一公式处理；`FIRST_WIN` 显示为“每日获胜奖励 +N%”。WG 高级账号（type=1）的列标题/系数未在本批出现。
- 战斗开始时间按本机时区显示，格式与游戏内一致（日期在前：`16.11.2026  23:56`）；地图中文名是内置的 30 场样本映射，未覆盖的新地图回退到内部名。
- 浏览器预览（`pnpm --dir apps/desktop dev`）没有 Tauri 后端，不加载资产包，因此结算页的客户端文案与图标为空；完整体验请用 `pnpm --dir apps/desktop tauri dev` 或安装包。
- 截图功能与展示已整体移除（标题栏不再有截图按钮）。
- NSIS 安装包已支持应用内更新检查，更新源为 GitHub Releases 的 `latest.json`；需要仓库 Secrets 配置 updater 私钥。未做 Authenticode 签名时，首次运行 setup 可能有 SmartScreen 提示。
- 旧版 ApeRadar 的 user.config / WatchList 不迁移；不读取 `%LOCALAPPDATA%\ApeRadar`。
- 船只目录在运行时从游戏客户端解析；游戏目录不可用或解析失败时，船只名称回退 `#id`、舰种/等级为未知。
- 日志文件是单文件轮转（KeepOne），没有长期归档/UI 导出；RUN LOG 只在当前会话内存中，重启清空。
- 舰种图标、船剪影等游戏素材为 Wargaming 游戏资源，运行时从本地客户端解包、仅作界面兼容使用，仓库不保存游戏内素材；升级大版本后若解包路径变化，`game_assets` 模块需要同步调整。
- Store 分发暂不支持：当前是 NSIS 侧载发布；如果以后上架 Store，需要单独的 MSIX/Store 打包和数据路径方案。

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
