# NeoRadar 发布前代码审查阅读指南

目标：在发布前做一次**全量、可复现**的代码质量审查，而不是按目录字母序“翻一遍”。

建议不要从 `replay_results.rs` 的几百个常量或样式文件开始；先建立运行时地图，再沿两条真实路径读进去。

---

## 0. 阅读原则

1. **沿运行路径读，不按文件树读**：一条实时对局链，一条结算链。
2. **先读入口和测试，再读实现**：入口告诉你谁调用；测试告诉你预期行为。
3. **每读一层只回答三个问题**：输入是什么？输出/不变量是什么？失败时会发生什么？
4. **记录 findings，不边读边改**：先定位，再决定是否修。
5. **文档与代码冲突时以代码为准，但把冲突记下来**：这本身就是发布质量问题。

建议 findings 格式：

```text
[P0/P1/P2] path/to/file.rs:123 — 一句话缺陷
影响：
复现：
修复建议：
验证方式：
```

- P0：崩溃、数据错误、安装/升级失败、隐私泄露。
- P1：竞态、错误路径、明显 UX/性能问题。
- P2：可维护性、文档漂移、测试缺口。

### 最短入口（先打开这 5 个）

1. `docs/releasing.md` — 发布约束和升级边界。
2. `apps/desktop/src-tauri/src/lib.rs` — 应用启动、命令注册、watcher 启动。
3. `apps/desktop/src-tauri/src/watcher.rs` — 对局发现、结束检测。
4. `apps/desktop/src-tauri/src/orchestrator.rs` — 从文件到 DTO 的主加载流程。
5. `apps/desktop/src/lib/state/battleSession.svelte.ts` — 后端事件到 UI 状态的主状态机。

---

## 1. 全量顺序总览

| 阶段 | 内容 | 预计 | 主要入口 |
| --- | --- | --- | --- |
| 0 | 发布面 | 0.5h | `README`、ADR、`scripts/release/`、`assets/brand/` |
| 1 | 实时对局主链 | 1.5h | `watcher` → `orchestrator` → `BattleIntake` |
| 2 | domain | 1.5h | `crates/domain/src/` |
| 3 | application + 输入适配 | 2h | `arena`、`file_source`、`settings` |
| 4 | providers | 2h | `http`、`wg`、`vortex`、`fallback` |
| 5 | 结算链（最高风险） | 3h | `replay_results`、`economy` |
| 6 | 游戏资产（抽取应用 + 资产包接口） | 1.5h | `apps/asset-extractor`、`crates/game-assets`、`game_assets` |
| 7 | Tauri shell | 1.5h | `commands`、`state`、`contracts` |
| 8 | 前端 | 3h | `App`、`battleSession`、`components` |
| 9 | 打包/图标/更新 | 1h | `tauri.conf`、`build-release.ps1`、release workflow |
| 10 | 横切质量门禁 | 1.5h | grep、测试、手工验收 |

全量约 17–20 小时；快速 blocker pass 约 4–6 小时，见第 14 节。

---

## 2. 阶段 0：发布面（0.5h）

先确认“到底要发布什么”。这一层的问题都是发布阻断项。

按顺序读：

1. `README.md`：产品范围、构建、NSIS/更新章节、已知限制。
2. `docs/ADR-0001-stack-and-packaging.md`：架构、数据流、错误模型，以及被 ADR-0002 取代的早期打包决策。
   - 当前打包决策见 `docs/ADR-0002-nsis-github-releases.md`。
3. `docs/releasing.md`：NSIS、updater 密钥、GitHub Release、安装/升级。
4. `apps/desktop/src-tauri/tauri.conf.json`。
5. `scripts/release/build-release.ps1`、`scripts/release/make-latest-json.ps1`。
6. `.github/workflows/release.yml`。
7. `apps/desktop/src/lib/updater.ts`、`apps/desktop/src/App.svelte`。
8. `apps/desktop/src-tauri/src/main.rs`（5 行）和 `lib.rs`（启动/插件/命令注册）。

要回答：

- 安装器是 currentUser 还是 perMachine？安装目录和数据目录是否分离？
- 版本号只有 `Cargo.toml` 的 `[workspace.package] version` 一处；tag 与它是否一致？
- updater 公钥/私钥、GitHub latest.json、`.sig` 分别是什么状态？
- 更新检查在什么时候触发？用户拒绝/离线/签名错误会怎样？
- 用户数据、日志、卸载行为是否和文档一致？
- 当前产物是否真的可安装？`build-release.ps1` 能否复现？

> 这一层不通过，后面的代码质量意义不大。

### 手工入口

```powershell
# 真实 Tauri 窗口
pnpm --dir apps/desktop tauri dev

# 浏览器预览（只用于看 UI 状态，不经过 Rust）
pnpm --dir apps/desktop dev
# http://127.0.0.1:1420/?empty=1
# http://127.0.0.1:1420/?theme=light
# http://127.0.0.1:1420/?results=1&restab=economy
# http://127.0.0.1:1420/?settings=1&menu=1

# 真实链路 / fixture 探测
cargo run -p neoradar --example live_file_probe
cargo run -p neoradar-providers --example live_probe
cargo run -p neoradar-providers --example live_vortex_probe
cargo run -p neoradar-infrastructure --example replay_results -- <path-to.wowsreplay>
cargo run -p neoradar-infrastructure --example dump_results_json -- <path-to.wowsreplay>
cargo run -p neoradar-infrastructure --example dump_economy -- <path-to.wowsreplay>
cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets
cargo run -p neoradar-asset-extractor   # 需要 WOWS_GAME_PATH
```

预览参数定义在 `apps/desktop/src/lib/preview.ts:17`；真实包不会带这些参数。

---

## 3. 阶段 1：实时对局主链（1.5h）

这是应用的主脊柱。先完整走一遍“一场战斗从文件到 UI”的路径；各包的职责边界先看 `crates/*/README.md`：

```text
main.rs
  → lib.rs: Tauri Builder / 命令注册 / setup
  → watcher.rs: 轮询 replays
  → orchestrator.rs: 选择 source/provider，load
  → application::BattleIntake
  → infrastructure::FileBattleSource
  → arena::read_arena_info / battle_from_arena
  → providers::WgPublic/Vortex
  → domain::Battlefield
  → contracts::BattlefieldDto
  → Tauri event battle:ready
  → ipc.ts
  → App.svelte / battleSession.svelte.ts
  → TeamTable / BalancePanel
```

阅读入口：

- `apps/desktop/src-tauri/src/main.rs:3`
- `apps/desktop/src-tauri/src/lib.rs:15`（Builder）、`:41`（setup）
- `apps/desktop/src-tauri/src/watcher.rs:36`（`run`）、`:15`（`wait_until_stable`）
- `apps/desktop/src-tauri/src/orchestrator.rs:32`（`load_latest`）、`:51`（`load_path`）、`:94`（`load_once`）
- `crates/application/src/lib.rs:47`（`BattleIntake`）、`:67`（`load`）
- `crates/infrastructure/src/file_source.rs:28`（`read`）
- `crates/infrastructure/src/arena.rs:79`（`read_arena_info`）、`:132`/`:141`（latest）、`:209`（`battle_from_arena`）
- `apps/desktop/src-tauri/src/contracts.rs:36`（`BattlefieldDto`）
- `apps/desktop/src/lib/ipc.ts:30`
- `apps/desktop/src/App.svelte:25`
- `apps/desktop/src/lib/state/battleSession.svelte.ts:51`

要回答：

- 谁拥有加载状态？`state.loading` 的置位/复位是否覆盖所有 early return / panic 路径？
- 自动加载、手动刷新、打开回放、结算加载会不会并发重叠？
- 事件顺序是否稳定：`battle:state`、`battle:progress`、`battle:ready`、`battle:ended`？
- 半写入的 `tempArenaInfo.json` / replay 如何被过滤？
- 前端启动时“恢复当前对局”和 watcher 首次扫描会不会重复加载？
- 失败时用户看到的是哪条错误？内部错误字符串是否泄露到 UI？
- `data_source` 标签是否真实反映实际 provider（尤其 fallback）？

---

## 4. 阶段 2：domain（1.5h）

先读纯逻辑，成本低、收益高。domain 不应有 I/O。

顺序：

1. `crates/domain/src/lib.rs`（导出面）。
2. `crates/domain/src/stats.rs`：`StatValue`、`AccountStats`、`PlayerStats`。
3. `crates/domain/src/battle.rs`：`Battle`、`Participant`、`Relation`、`Server`、`ShipInfo`、`ShipClass`、`MarkOfExcellence`。
4. `crates/domain/src/battlefield.rs`：分队、排序、聚合。
5. `crates/domain/src/watch.rs`。
6. 逐段读文件内 `#[cfg(test)]`，特别关注 `hidden_players_do_not_move_the_average`、`teams_follow_the_original_aperadar_order`。

要回答：

- `Known` / `Hidden` / `Unavailable` 三种状态在所有分支是否保持区分？有没有用 `0`/`-1` 代替？
- 聚合平均值是否排除 hidden/unavailable？分母是多少？
- 排序的稳定性和 tie-breaker 是否符合文档？`SelfPlayer`/`Ally`/`Enemy` 关系是否一致？
- `Server`/`ShipClass` 的字符串解析是否容错？未知值如何降级？
- 有没有除零、`NaN`、负数、精度问题？
- domain 是否真的没有 Tauri/tokio/文件/网络依赖？

---

## 5. 阶段 3：application 与输入适配（2h）

顺序：

1. `crates/application/src/lib.rs`：端口、`BattleIntake`、错误枚举、测试。
2. `crates/infrastructure/src/arena.rs`：文件头、JSON 长度、16MB 上限、mtime、嵌套目录、`temp` 过滤。
3. `crates/infrastructure/src/file_source.rs`：arena → Battle、船目录补全。
4. `crates/infrastructure/src/paths.rs`：`%LOCALAPPDATA%\com.joxos.neoradar`（与 NSIS 安装目录分离）。
5. `crates/infrastructure/src/settings.rs`：默认值、校验、原子写、坏 JSON 备份。
6. `crates/infrastructure/src/watchlist.rs`：按服务器/账号持久化、锁。
7. `crates/infrastructure/src/server_resolver.rs`：`Selected realm:`、单服务器自动识别、失败。
8. `crates/infrastructure/src/ship_catalog.rs`：运行时 GameParams/global.mo、语言回退、未知船。
9. `crates/infrastructure/tests/arena_files.rs`：共享读、截断、错误头。

要回答：

- `.wowsreplay` 的 magic/长度字段是否越界？截断文件是否只报错不 panic？
- `read_arena_info` 的 16MB 上限是否对 JSON 和 replay 都成立？为什么？
- 文件被游戏占用时 Windows 共享读是否覆盖所有路径？
- `latest_*` 如何处理同 mtime、未来时间、目录不存在、嵌套目录？
- 设置/关注名单的原子写是否跨盘/断电安全？写入失败是否保留旧文件？
- 游戏路径校验是否只检查 `replays`？是否可能指向用户任意目录？
- 路径是否存在拼接/大小写/UNC/长路径问题？
- 未知船、无账号 ID、bot 的降级是否符合 UI 预期？

---

## 6. 阶段 4：providers（2h）

顺序：

1. `crates/providers/src/lib.rs`：导出面、`WG_PUBLIC_APP_ID`。
2. `crates/providers/src/http.rs`（141 行）：`RateLimiter`、重试、退避、超时、状态码、代理、User-Agent。
3. `crates/providers/src/common.rs`：URL 构造、`winrate`/`average`。
4. `crates/providers/src/wg.rs`：envelope、account/ship/clan 映射、hidden。
5. `crates/providers/src/vortex.rs`（453 行）：search/account/clan/ship、MoE、`JoinSet` 并发、错误路径。
6. `crates/providers/src/fallback.rs`：WG → Vortex 的回退条件与错误合并。
7. `crates/providers/tests/providers.rs`：fixture 映射、hidden、fallback。

要回答：

- 限流是否真的全局串行？`Mutex` 持有期间 `sleep` 会不会导致不必要的阻塞？
- 429、5xx、网络错误、JSON 错误分别重试几次？`max_attempts` 的边界？
- 204/空 body/非 JSON 成功响应会怎样？
- 4 并发 `JoinSet` 中某一个失败时，其他请求是否被取消？会不会留下半写 participant？
- 隐藏战绩、缺失字段、null、字符串数字、额外字段是否都容错？
- 自动识别失败时，UI 是否提示先启动游戏并重试？
- fallback 成功后 UI 的 `data_source` 是否仍显示 “WG Public”？
- API ID、代理、账号 ID 是否进入日志？是否有隐私风险？
- 真实网络链路（CN/RU）与 fixture 的差距在哪里？

---

## 7. 阶段 5：结算链（3h，最高风险）

这是行数最多、最依赖游戏客户端常量的部分。建议**先读测试和期望值，再读常量，最后读映射**。

顺序：

1. `docs/replay-demo-structure.md` 中与 `playersPublicInfo`、`interactions`、结算相关的章节。
2. `docs/settlement-economy-formulas.md` 与经济页公式。
3. `crates/infrastructure/src/replay_results.rs:441`（`read_battle_results`）。
4. `replay_results.rs:470`（JSON 提取）、`:534`（`map_results`）、`:599`（`map_player`）、`:642`（`map_self_report`）。
5. 具体报告：`battery`、`received_report`、`extra_damage_lines`、`ribbons`、`achievements`、`interactions`、`killer`。
6. `replay_results/economy.rs:127`（`BattleEconomy::parse`）、`:228`（`build_column`）、`:297`（bonus parts）、`:358`（expense lines）、`:410`（`ceil`）。
7. 测试：`economy.rs:484`（Estuary 截图）、`:573`/`:591`/`:620`/`:634`/`:642`；`replay_results.rs:1147`（common/player 映射）、`:1170`（temp 文件）、`:1183`（packet 提取）。
8. `apps/desktop/src-tauri/src/contracts.rs:185`（`BattleResultsDto::from_results`）与 `:268`（`map_player`）。
9. 前端 `ResultsPanel.svelte` → `PersonalReport` / `TeamReport` / `DetailedReport` / `EconomyReport`。

要回答：

- 所有 `PUBLIC_*` 下标是否有界？数组短于预期时 `number()` 返回 0 是否会伪造数据？
- `playersPublicInfo` 是对象/数组两种形态都能处理吗？key 与 account id 不一致怎么办？
- `commonList`、`privateDataList`、`playersPublicInfo` 缺失时是报错、空还是部分数据？
- `winner_team_id`/`accountDBID`/`self` 的判定是否依赖数组顺序？
- `interactions` 的 key、伤害、击杀、命中范围是否存在 off-by-one？
- 经济页的 `ceil`、百分比、负收益、惩罚/补偿、deficit、SSE 是否有测试真值？
- `premium_type`、`FIRST_WIN`、高账列等分支是否只是“按公式处理”而未验证？
- 解析失败时 UI 是隐藏、空态还是显示半截？错误是否可复现？
- 结算是否错误地使用“当前对局”的 metadata 而不是 replay 自身？
- 大 replay 的 JSON 提取上限、brace matching 性能、恶意输入是否安全？

> 推荐先跑：`cargo test -p neoradar-infrastructure replay_results`，再跑 examples：

```powershell
cargo run -p neoradar-infrastructure --example replay_results -- <path-to.wowsreplay>
cargo run -p neoradar-infrastructure --example dump_results_json -- <path-to.wowsreplay>
cargo run -p neoradar-infrastructure --example dump_economy -- <path-to.wowsreplay>
```

---

## 8. 阶段 6：游戏资产（1.5h）

架构：**一个抽取应用 → 一个目录 → 一个接口**，见 [game-assets.md](game-assets.md)。运行时不再读 `res_packages`。

顺序：

1. `apps/asset-extractor/src/unpack.rs`（`extract`、目录镜像、GameParams 解析）、`src/game_data.rs`（build 定位、`.mo` 解析）。
2. `apps/asset-extractor/src/main.rs`（参数、默认输出目录）。
3. `crates/game-assets/src/{lib,manifest}.rs`（清单格式、路径校验、schema）。
4. `crates/infrastructure/src/game_assets.rs`（`GameAssetStore::open` / `unavailable` / `ship_catalog` / `snapshot`）。
5. `apps/desktop/src-tauri/src/assets.rs`（目录解析顺序）、`state.rs`（启动时打开一次）、`commands.rs`（`load_game_assets`）。
6. `apps/desktop/src/lib/state/gameAssets.svelte.ts`。
7. 使用方：`ShipTypeIcon`、`ShipSilhouette`、`RibbonTile`、`AchievementBadge`、`TeamReport`。

要回答：

- 抽取器是否仍然是唯一读取 `res_packages`/idx 的程序？运行时有没有偷偷回到解包？
- `GameParams.data` / `global.mo` 的二进制解析是否有长度/越界/非法 UTF-8 保护？
- 清单 `schema` 不匹配、目录缺失、单个文件缺失时是否优雅降级（空 DTO、`#id`），而不是合成素材？
- 资产路径是否只允许 `gui/…` 相对路径？replay 里的 ribbon key 能否逃逸目录？
- `manifest.json` 体积与图片总量是否合理（本机 15.10：约 11.5 MB）？base64 是否逐场清理？
- 抽取失败/未抽取时，安装包是否仍能启动并降级（CI 产物默认不含资产）？
- 资产目录是否仍是生成物、没有进 git？发布脚本是否正确重抽并打进 resource？

---

## 9. 阶段 7：Tauri shell（1.5h）

顺序：

1. `apps/desktop/src-tauri/src/state.rs`（116 行）。
2. `apps/desktop/src-tauri/src/commands.rs`（173 行，逐命令）。
3. `apps/desktop/src-tauri/src/contracts.rs`（610 行）：DTO、`from_battlefield`、`from_results`、`map_player`、`StatDto`。
4. `apps/desktop/src-tauri/src/tray.rs`。
5. `apps/desktop/src-tauri/src/lib.rs`：插件、命令注册、setup。
6. `capabilities/default.json`、`tauri.conf.json`。

要回答：

- 每个 command 的输入是否验证？错误是否安全地转成用户可读字符串？
- `State<'_, Arc<AppState>>` 的锁是否可能跨 `.await` 持有？
- `state.loading` 失败/panic 后是否会永久卡住？
- `current` 与 `phase` 是否总是同步更新？`set_watch_status` 直接改 DTO 是否绕过状态机？
- `load_battle_results` 为什么用 `state.current()` 而不是传入的 replay metadata？历史回放/当前对局错配会怎样？
- `load_game_assets` / `copy_text` / `app_info` 的阻塞行为？
- 窗口状态恢复、托盘、单实例、自启是否符合预期？（当前单实例/自启是否实现？）
- 是否有命令级权限/能力配置缺口？

---

## 10. 阶段 8：前端（3h）

先读状态控制，再读组件。不要从样式文件开始。

0. `docs/design-direction.md`：视觉/状态/主题的预期，和实际 UI 对照。
1. `apps/desktop/src/main.ts`（9 行）。
2. `apps/desktop/src/App.svelte`（158 行，组合根）。
3. `apps/desktop/src/lib/ipc.ts`（188 行）。
4. `apps/desktop/src/lib/types.ts`（406 行）。
5. `apps/desktop/src/lib/state/battleSession.svelte.ts`（451 行，逐段）。
6. `settings.svelte.ts`、`theme.svelte.ts`、`toast.svelte.ts`、`runLog.svelte.ts`、`rosterInteractions.svelte.ts`、`gameAssets.svelte.ts`。
7. `format.ts`、`chart.ts`、`preview.ts`、`errors.ts`。
8. 组件按数据流：`TitleBar` → `BattleWorkspace` → `TeamTable` → `BalancePanel` → `DetailCard`/`PlayerMenu`。
9. 结算：`ResultsPanel` → `PersonalReport` / `TeamReport` / `DetailedReport` / `EconomyReport`；再读 `RibbonTile`、`ShipBadge`、`AchievementBadge`、`ShipSilhouette`、`CurrencyIcon`、`EconomyRow`、`DetailRow`。
10. `SettingsPanel`、`Toast`。
11. 最后 `styles/tokens.css`、`base.css`、`primitives.css` 和 `app.css` 外壳；组件样式已经在各自 `.svelte` 的 `<style>` 里。

要回答：

- `BattleSession.start/stop` 的 listener、timer、预览分支是否成对清理？
- 事件回调、`#bootstrap`、`refresh`、`openReplay` 有没有竞态/重复请求/旧响应覆盖新状态？
- `#loadedKey` 只用于日志还是也影响状态？历史回放/结束态的时间冻结是否正确？
- `isTauri` 的浏览器预览分支是否会掩盖真实错误？
- `settings` 保存失败、路径无效、首次启动无设置时 UI 状态是否明确？
- 表格 hover/menu/右键/键盘焦点/ARIA 是否可用？结算 modal 是否有焦点陷阱？
- 浅色主题、125%/150% DPI、窄窗口是否仍可用？
- 有没有 `innerHTML`/未转义文本/XSS？复制文本是否经过用户可控内容？
- 图表在空数据、全 hidden、极端胜率下是否稳定？
- 前端没有 vitest；哪些交互只能靠手工矩阵覆盖？

---

## 11. 阶段 9：打包、图标、更新（1h）

顺序：

1. `apps/desktop/src-tauri/tauri.conf.json`：NSIS、`installMode`、WebView2、updater 端点/公钥。
2. `scripts/release/build-release.ps1`：版本、私钥、构建、产物定位。
3. `scripts/release/make-latest-json.ps1`：GitHub Release 更新清单。
4. `.github/workflows/release.yml`：tag 校验、构建、上传。
5. `docs/releasing.md`：密钥、安装、升级、已知限制。

要回答：

- `installMode` 与安装目录/数据目录是否避免冲突？
- updater 公钥与私钥是否配对？私钥是否只存在本机/GitHub Secrets？
- GitHub Release 是否上传了 `setup.exe`、`.sig`、`latest.json`？
- 版本/tag 是否一致？更新端点和 release tag 是否匹配？
- 首次安装/更新是否需要管理员？SmartScreen 行为如何？
- 安装/卸载/升级/数据保留是否经过实机验证？

---

## 12. 阶段 10：横切质量门禁（1.5h）

### 12.1 自动门禁

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm --dir apps/desktop check
pnpm --dir apps/desktop build
pnpm --dir apps/desktop tauri build --no-bundle
```

发布前再跑一次：

```powershell
pwsh -NoProfile -File .\scripts\release\build-release.ps1 -Repo <owner>/<repo>
```

### 12.2 静态扫描

```powershell
git grep -n -E '\.unwrap\(|\.expect\(|panic!|unreachable!|todo!|unimplemented!' -- '*.rs'
git grep -n -E 'unsafe|TODO|FIXME|HACK|XXX' -- '*.rs' '*.ts' '*.svelte'
git grep -n -E 'console\.(log|warn|error)|: any\b|as any' -- '*.ts' '*.svelte'
git grep -n -E 'innerHTML|{@html}|eval\(|new Function' -- '*.svelte' '*.ts'
```

当前快速扫描结果（阅读时复核）：

- 非测试 Rust 的 `unwrap/expect` 很少：`lib.rs` 启动、`state.rs` 资产缓存、`http.rs` 重试尾部；逐处确认是否可证明不 panic。
- 没有 `unsafe`。
- 没有前端 `console.log`/`any`/`@html` 命中。
- `docs/TODO.md` 只有“账号页复刻”一项，不要把它当成完整 backlog。

### 12.3 测试覆盖地图

当前 `cargo test` 约 56 个测试，集中在：

- domain：关系、排序、hidden 聚合。
- application：单一 load 路径、错误传播。
- infrastructure：arena、设置、关注名单、server resolver、ship catalog、replay 映射、economy。
- providers：fixture 映射、hidden、fallback。
- contracts：sample JSON、phase 序列化、结果映射。

明显缺口：

- 前端没有 vitest/组件测试；只能手工矩阵。
- `GameAssetStore`/`AssetBundle` 有临时目录 bundle 单测；真实 idx/pkg 解包仍靠抽取器手工验证。
- `replay_results` 仅 3 个单测 + 6 个 economy 测试；大量分支靠 30 局样本。
- providers 没有真实网络集成测试；fixture 与线上响应可能漂移。
- 没有 NSIS 安装/升级自动化；发布 workflow 负责构建，安装/更新仍需实机。

### 12.4 性能/隐私/安全

- 冷启动、空闲 CPU、开战加载：按 ADR 的预算手工测量。
- 日志是否包含账号 ID、代理 URL、完整路径、玩家名？是否可接受？
- 代理 URL、API 响应、replay 路径是否进入错误 toast？
- 资产路径是否可能逃逸出 `gui/…`（`..`、反斜杠、绝对路径）？抽取器是否只读游戏目录？
- 剪贴板、WebView、命令权限是否有注入面？

---

## 13. 横切热点表

| 文件 | 行数 | 为什么先看 |
| --- | ---: | --- |
| `crates/infrastructure/src/replay_results.rs` | 1193 | 硬编码游戏下标最多，越界/类型错误会伪造结算数据 |
| `crates/infrastructure/src/replay_results/economy.rs` | 648 | 浮点、ceil、惩罚/补偿、负收益分支 |
| `apps/desktop/src-tauri/src/contracts.rs` | 610 | Rust DTO ↔ 手写 TS 契约，字段漂移风险 |
| `apps/desktop/src/lib/state/battleSession.svelte.ts` | 451 | 事件/加载/结算/预览的状态竞态 |
| `apps/asset-extractor/src/unpack.rs` + `crates/infrastructure/src/game_assets.rs` | ≈900 | 不可信二进制解析、文件镜像、路径校验、缓存、base64 内存 |
| `crates/providers/src/vortex.rs` | 453 | 并发、错误、MoE/隐藏数据 |
| `crates/providers/src/wg.rs` | 411 | envelope、批量映射、hidden |
| `crates/infrastructure/src/arena.rs` | 353 | 文件格式/半写入/目录扫描 |
| `apps/desktop/src-tauri/src/orchestrator.rs` | 212 | 加载状态机、provider 选择、错误映射 |
| `apps/desktop/src-tauri/src/watcher.rs` | 118 | 轮询/去重/结束检测 |
| `scripts/release/build-release.ps1` + `make-latest-json.ps1` | 158 | 发布阻断项、updater 签名/清单 |
| `.github/workflows/release.yml` | 106 | GitHub Release 自动发布 |
| `apps/desktop/src/styles/*.css` + `app.css` 外壳 | 233 | 只在前端逻辑读完后看视觉/布局 |

---

## 14. 时间有限的快速路径

**4–6 小时 blocker pass**（只找发布阻断项）：

1. 阶段 0：发布面（0.5h）。
2. 阶段 1：主链（1h）。
3. 阶段 5：`replay_results` + `economy` 的读入口、边界、测试（2h）。
4. 阶段 7：`commands`/`state`/`orchestrator` 的并发与错误（1h）。
5. 阶段 9：打包/updater/GitHub Release（0.5h）。
6. 跑自动门禁 + 一次 `tauri dev` 手工主流程（1h）。

**1 天**：加阶段 2（domain）+ 阶段 4（providers）+ 阶段 8 的 `battleSession`/`ipc`。

**2 天全量**：按第 2–12 节顺序全部读完，补手工矩阵（无网络、损坏 replay、隐藏战绩、历史回放、深/浅色、125%/150% DPI、NSIS 安装/更新/卸载）。

---

## 15. 发布前必须回答的 12 个问题

1. 一场对局是否只有一条加载路径？并发加载会怎样？
2. 半写入的 arena/replay 是否只会报错，不会崩溃/伪造数据？
3. 网络失败/部分玩家失败时，UI 是否把“不可用”当成“0”？
4. `Known` / `Hidden` / `Unavailable` 是否端到端保持区分？
5. 单服务器自动识别失败时，账号 ID、军团、关注状态是否按已识别服务器隔离？
6. 结算的每个硬编码下标是否有界？短数组会返回什么？
7. 经济页的 ceil/负值/惩罚/补偿是否有真值或明确近似？
8. 恶意/损坏的游戏文件或 replay 是否可能让应用卡死/占满内存？
9. `%LOCALAPPDATA%\com.joxos.neoradar` 的写入是否原子？坏文件是否能恢复？
10. 日志/错误/toast 是否泄露账号 ID、代理、路径或玩家隐私？
11. NSIS 安装/更新、Tauri updater 公钥/私钥、GitHub Release `latest.json` 是否可复现？
12. 前端 loading/error/empty/ended/historical 的每个状态是否都有明确 UI，且 timer/listener 正确清理？

---

## 16. 已知文档/代码漂移（阅读时确认）

这些不是结论，而是**重点核对项**：

- ADR-0001 的 MSIX 打包/更新决策已被 ADR-0002（NSIS + GitHub Releases）取代；阅读 ADR-0001 时不要把 MSIX 段落当成当前实现。

- ADR 开头说用 `ts-rs` 生成 TS 类型，末尾又说 `ts-rs` 未接入；实际 `apps/desktop/src/lib/types.ts` 是手写。需要确认 `contracts.rs` ↔ `types.ts` 字段一致。ADR 还提到 `src/lib/contracts.ts`，实际文件名是 `types.ts`。
- ADR 数据流写 `notify(FileSystemWatcher)` + 250ms debounce + 5s fallback poll；同一篇 ADR 末尾又写 1.5s 轮询 + 300ms 防抖。实际 `watcher.rs` 是 1.5s 轮询 + 300ms sleep。确认这是最新决策，更新 ADR 或代码注释。
- ADR 列的 IPC 命令名（`get_app_state`、`refresh_latest`、`update_settings`、`pick_replay` 等）与实际 `commands.rs` 不完全一致；以实际命令为准，更新文档。
- ADR 说 `windows.startupTask` 自启；manifest 中 `NeoRadarStartup` 默认关闭，代码也没有启用逻辑。确认首版是否需要自启。
- README 说日志在 `%LOCALAPPDATA%\com.joxos.neoradar\logs\NeoRadar.log`；已实测，但确认打包/非打包路径一致。
- README/ADR 的“截图功能已移除”“输出文本已移除”等描述，确认 UI 没有残留入口。

---

## 17. 建议的审查产出

至少产出四份清单：

1. **P0 发布阻断项**：必须修完才能发。
2. **P1 已知问题**：可在首版后修，但要有记录。
3. **测试缺口**：哪些路径没有自动化/手工覆盖。
4. **文档修正**：ADR/README 与代码不一致处。

最后用 `cargo test`、`pnpm check`、`tauri build`、`build-release.ps1` 和一次真实对局复核。
