# ADR-0001：技术栈与架构

- 状态：已接受（2026-11-15）；**打包与更新部分已被 [ADR-0002](ADR-0002-nsis-github-releases.md) 取代**（2026-11-19 改为 NSIS + GitHub Releases）
- 决策者：用户（技术栈 / 视觉方向 / 交付）、lead（架构 / 打包）
- 旧系统：`D:\source\forks\ApeRadar`（.NET 10 WPF，仅作只读参考与 fixture 来源）
- 新系统：`NeoRadar`（本仓库）

## 背景

ApeRadar 是一个 World of Warships 的 Windows 桌面伴侣：监听游戏写入的 `tempArenaInfo.json`（或 `.wowsreplay`），解析对局元数据，从 WG Public / Vortex / Yuyuko 三路公开数据源取玩家战绩，计算队伍战力并生成可粘贴到游戏聊天的输出文本。旧实现约 9.3k 行 C#/XAML，已验证的行为包括隐藏战绩哨兵、加权胜率公式、8 种排序、模板标签、关注名单与自更新。

本次重写的目标不是保持源码级兼容，而是：

1. **现代化、优雅**：自有视觉语言与清晰的模块边界，而不是继续修补 WPF 代码后置。
2. **仅 Windows**：可以使用 Win32、托盘、全局热键、Mica 等平台能力。
3. **个人自用**：不做旧版设置 / WatchList 迁移，不背负历史数据格式。
4. **交付**：干净的安装、卸载与开始菜单入口；2026-11-19 改为 NSIS + GitHub Releases（见 [ADR-0002](ADR-0002-nsis-github-releases.md)）。

非目标：跨平台、旧版 `user.config` 兼容、首版上架 Store、游戏进程交互。

## 决策

### 1. 技术栈

- **UI**：Tauri 2.12 + Svelte 5（runes）+ TypeScript + Vite。（实际解析到 Tauri core 2.11.6、CLI 2.11.5、`@tauri-apps/api` 2.11.1；CLI 与 core 已对齐，避免 2.12 API / 2.11 core 的混用。）
- **核心**：Rust（edition 2024，MSRV 跟随当前 stable），Cargo workspace。
- **图表**：自绘 SVG/Canvas（KDE 曲线、点分布、构成条），不引入 ECharts 等重型图表库。
- **样式**：CSS 自定义属性（design tokens）+ Svelte scoped CSS；不引入 Tailwind / UI kit。
- **IPC 类型**：`ts-rs` 从 Rust DTO 生成 TS 类型；前端只通过 `src/lib/ipc.ts` 访问 Tauri。
- **打包**：Tauri 原生 NSIS，GitHub Releases 作为更新源（见 ADR-0002）。

选择理由：视觉上限与迭代速度高于纯原生方案；安装包小；托盘 / 自启 / 全局热键 / 更新 / 单实例都有成熟插件；Rust 后端适合文件监听、限流与强类型领域逻辑。

### 2. 仓库结构

```text
NeoRadar/
  Cargo.toml                 # workspace
  crates/
    domain/                  # 纯领域：Battle、Participant、PlayerStats、排序
    application/             # BattleIntake 用例、端口（trait）、状态机、重试/取消
    providers/               # WG Public / Vortex / Yuyuko：DTO、映射、限流、重试
    infrastructure/          # replay 读取、文件监听、Settings、ShipCatalog、WatchList、日志
  apps/desktop/
    src/                     # Svelte 5 + TS
    src-tauri/               # Tauri shell：命令、事件、托盘、窗口、NSIS/updater 资源
    package.json
  docs/                      # ADR、设计方向
  design/                    # 设计稿与走查截图
  scripts/release/            # NSIS 发布脚本、更新清单、版本读取
  assets/brand/               # 品牌图标源与 ICO 生成脚本
```

依赖方向固定为：

```text
desktop ──> application ──> domain
                ^
                └── infrastructure / providers（实现 application/domain 定义的端口）
```

- `domain` 不依赖 Tauri、tokio、serde（DTO 除外）、任何 I/O。
- `application` 只依赖 `domain` 和抽象端口；不读文件、不发请求。
- `providers` / `infrastructure` 实现端口；可以被 fixture 与假实现替换。
- `desktop` 只做适配：命令、事件、窗口、托盘、剪贴板；不写业务规则。

### 3. 领域模型（与旧版的关键差异）

- 用 `Participant`（对局中的玩家）与 `PlayerStats`（取回的战绩）分离旧版 `Player` 上帝类。
- 战绩值不再使用 `-1` 哨兵：使用 `StatValue<T>`（`Known(T)` / `Hidden` / `Unavailable`），UI 统一渲染 `—`。
- 加权胜率已在实现中移除；详情卡只展示账号/单船原始数据与单人/双排/三排拆分。
- 排序是显式枚举 `SortOrder`（8 种），比较器集中在 `domain::ordering`，UI 与服务端共用同一顺序。
- 输出文本已在重写中整体移除；保留右键单玩家战绩复制，不再维护战斗级模板/分段渲染。
- 关注名单枚举为 `Positive` / `Negative` / `Cheater` / `None`；不做 `Negtive` 拼写兼容（无迁移）。

### 4. 数据流

```text
notify(FileSystemWatcher)
  → debounce 250ms + fallback poll 5s
  → BattleSource::latest()
  → parse tempArenaInfo.json / .wowsreplay
  → resolve Server（ClientRunner.log "Selected realm: "；单服务器自动识别）
  → StatsProvider 选择（CN/RU → Vortex；其余 WG Public；可选 Yuyuko 代理）
  → 限流 + 重试 + 取消
  → normalize → PlayerStats
  → WatchList + ShipCatalog enrich
  → Battlefield aggregate
  → event battle:ready → Svelte store → render
```

状态机：`Idle → Loading → Ready | Historical | Error`；live `Ready` 在战斗结束后进入 `Ended`，历史回放停在 `Historical`。所有状态变化通过事件推送；前端不轮询命令。

### 5. IPC 契约

命令（窄、幂等、无业务规则）：

- `get_app_state()`、`load_battle(path)`、`refresh_latest()`、`pick_replay()`
- `get_settings()`、`update_settings(patch)`、`set_game_path(path)`
- `set_watch_status(player_id, status)`、`list_watchlist()`
- `copy_text(text)`

事件：

- `battle:state`（`idle | loading | ready | historical | ended | error`）
- `battle:progress`（attempt、阶段、已用时）
- `battle:ready`（`BattlefieldDto`）
- `toast`（level、消息键、可选参数）

DTO 全部显式定义在 `src-tauri/src/contracts`，用 `ts-rs` 导出到 `apps/desktop/src/lib/contracts.ts`；禁止直接把领域类型序列化给 UI。

### 6. 错误模型

`AppError`（`thiserror`）至少覆盖：`FileFormat`、`ServerDetection`、`Network`、`Api`、`Json`、`RateLimited`、`Update`、`Platform`。每个错误有稳定的 `code` 与 i18n 键；日志记录结构化字段，不把内部错误字符串直接展示给用户。

### 7. 打包与更新（已被 ADR-0002 取代）

原方案是 MSIX 侧载 + App Installer。2026-11-19 决定改为 **Tauri 原生 NSIS（currentUser）+ GitHub Releases 更新**，原因是自签 MSIX 首次安装需要管理员信任证书、当前没有托管 `.appinstaller`、且包身份/Publisher 发布后不能改。

当前实现、密钥和发布步骤见 [ADR-0002](ADR-0002-nsis-github-releases.md) 和 [docs/releasing.md](releasing.md)。本 ADR 不再维护 MSIX 的 makeappx/signtool/appinstaller 细节。

### 8. 用户数据

```text
%LOCALAPPDATA%\com.joxos.neoradar\
  settings.json        # 版本化 schema + 原子写
  watchlist.json       # 按服务器 / account_id 分组
  logs\                # tauri-plugin-log 滚动日志
  EBWebView\           # WebView2 运行时数据
```

用户数据与 NSIS 安装目录 `%LOCALAPPDATA%\NeoRadar` 分离，避免卸载器删除设置。不读取旧版 `ApeRadar` 目录；不写安装目录；不覆盖用户数据。

### 9. 质量门禁

- Rust：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`。
- 前端：`svelte-check`、`vite build`；`vitest` 组件测试待接入。
- 契约：真实 `tempArenaInfo.json` / `.wowsreplay` fixture；WG Public 的固定响应 fixture；Vortex 的固定响应 fixture；sample JSON 的 DTO 反序列化测试。
- 性能预算（待测量）：冷启动到可交互 < 800ms；空闲内存 < 180MB；空闲 CPU < 0.5%；开战加载在 2.5s 内进入 `Ready`（网络正常时）。
- 手工验收：Windows 11 25H2、NSIS 安装/升级/卸载、无网络、损坏 replay、隐藏战绩、深/浅色、125%/150% DPI。

## 后果

- 正面：视觉自由度高；Rust 领域层可测试、可替换数据源；Tauri NSIS 安装包小，按用户安装不需要管理员。
- 负面：Rust + TS 双栈；WebView2 依赖；updater 私钥和 GitHub Release 需要额外运维。
- 风险缓解：开发期以 `tauri dev` 为主；NSIS 只在发布前验证；先把 domain / application 做成可独立测试的 crate，UI 可替换。

## 已确认（2026-11-15）

- **交付通道**：Tauri NSIS（currentUser）+ GitHub Releases 更新；Store 作为未来可选，不作为首版目标。
- **视觉方向**：Quiet Bridge（深/浅色、镜像队伍、KDE 对比、底部输出）。
- **v1 范围**：核心闭环优先（检测 → 取数 → 面板/图表 → 输出/复制 + 托盘 + NSIS）。

## 当前落地状态（2026-11-15）

已实现：

- Cargo workspace：`domain` / `application` / `infrastructure` / `providers` / `desktop`，依赖方向符合上面的约束。
- `tempArenaInfo.json` 与 `.wowsreplay` 读取；Windows 文件共享；二进制头 / 长度上限 / 截断保护；fixture 测试。
- `StatValue`、账号/单船统计、球队聚合；24 人样例走通 `BattleSource → StatsProvider → Battlefield → DTO`；输出文本链路已移除。
- 船只名称/舰种/等级/国家在运行时从游戏 `GameParams.data` + `global.mo` 解析，仓库不保存船只目录；解析失败回退 `#id`/未知；舰种图标改用游戏 `gui/fla/minimap/ship_icons_self` 的切角图标（BB/CA/DD/CV/SS 五张 SVG，内联 SVG 深/浅色自适应），等级数字跟在图标右侧；文件来源的 `shipId` 会解析成真实舰船。
- WG Public / Vortex Provider：批量 account list/info/clans、每名玩家 ship stats；Vortex search/account/ship；transport 限流（100ms）、重试、超时、HTTP 代理；隐藏战绩、军团标签、fallback。
- 真实 WG Public ASIA 链路已用 `live_probe` / `live_file_probe` 验证；Vortex 以 fixture 验证（search/account/ship 结构来自真实响应）。CN Vortex 已用真实玩家 `用户_43255140057` 验证：1217 场、53.7% 账号胜率、单船 58 场、51.7%、场均 114,742。
- **CN 结算验证**：用真实 CN replay 解析出 24 人、胜负、时长、伤害/击杀/经验；结算面板与结束检测已接入。
- 服务器自动判定（`profile/clientrunner.log` 的 `Selected realm:`）；单服务器自动识别，不支持手动指定或副服务器。
- replay 目录 1.5s 轮询 + 300ms 防抖；启动时只自动加载 10 分钟内写过的对局；顶部“自动刷新”开关可暂停，打开历史回放会自动暂停；支持手动刷新/打开回放。
- 设置 JSON（原子写）+ 设置界面；关注名单 JSON + 右键玩家菜单（三种状态切换、点当前状态取消、独立取消关注、复制玩家战绩）。自动复制、输出文本、上等马/下等马/隐藏马阈值与名单已按反馈移除。
- Tauri 命令/事件、托盘（显示/隐藏/退出）、窗口状态恢复、原生文件对话框。
- Quiet Bridge UI：镜像队伍、账号/单船纵列紧凑堆叠、`ColorStyle=2` 胜率数字、填满整行高度且直角的方形成分色块 + ▼/▲/⊘ 标签、自己“你”标记、游戏内顺序、SVG KDE 图、悬停详情卡、深浅色、无边框标题栏；不显示阵容构成；带 onboarding/settings/menu 截图。
- 战斗结束检测与结算：新的已完成 `.wowsreplay` 出现时发 `battle:ended`；用 `wows_replays` 解密 replay，提取 `commonList` / `playersPublicInfo` / `privateDataList`，映射成胜负、时长、伤害、击杀、经验、个人详细数据和基础经济，并打开全屏四页结算（个人/团队/详细/经济）；关闭后可从“结算”按钮重新打开。字段索引集中在 `replay_results.rs`，大版本更新需校准。
- 游戏内资产：`game_assets` 在运行时从游戏安装目录的 idx/pkg 解包船剪影、舰种 SVG、勋带、成就与表头图标；游戏数据扫描页/命令已移除，不写入仓库。
- Tauri NSIS 构建已接入；release exe 已构建。

尚未实现 / 可选：

- 结算字段常量随客户端版本变化；`wows_replays` 也不保证支持未来 replay 容器格式。经济页只解析基础经济数组，服务费/加成和勋带/命中分布未接入。
- 游戏内资产依赖客户端 idx/pkg；GameParams 解析失败时素材不可用，不合成替代；结算字段索引来自内置 wows-constants，不能仅靠安装目录自动推导。
- CN Vortex 已用真实玩家验证（1217 场、53.7% 账号胜率、单船 58 场、51.7%、场均 114,742）；RU 真机链路未验证，仅 fixture。Yuyuko Provider 未接入（当前是通用 HTTP 代理设置）。
- GitHub Releases 更新链路已接入（需要仓库 Secrets）；Store 分发未做。
- 船只目录运行时自动解析；旧版 ApeRadar 数据迁移（按决策不做）。
- `ts-rs` 类型生成、`vitest` 组件测试、`insta` 快照、结构化文件日志：当前用显式 DTO + 手写 TS 类型 + 断言测试。
- NSIS 在干净机器上的安装/升级/卸载验收。

