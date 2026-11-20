# neoradar-application

NeoRadar 的应用层：定义用例、端口和一次战斗加载的编排，不关心数据从哪里来、如何持久化或如何显示。

## 职责

- 定义 `BattleSource` 端口：从路径读取一场 `Battle`。
- 定义 `StatsProvider` 端口：为 `Battle` 补充玩家/舰船统计。
- 定义 `WatchList` 端口：在聚合前应用本地关注标记。
- 提供 `BattleIntake`：固定顺序执行 source → stats → watchlist → `Battlefield::from_battle`，避免每个入口重复编排。
- 定义应用层错误 `AppError` 和进度回调 `ProgressSink`。

## 模块

只有 `src/lib.rs`，有意保持很小：

| 类型 | 作用 |
| --- | --- |
| `BattleSource` | 读取战斗文件/回放，返回尚未补统计的 `Battle` |
| `StatsProvider` | 为参与者写入账号/舰船统计；实现可以调用 WG、Vortex 或 fallback |
| `WatchList` | 修改参与者的 `watch_status` |
| `BattleIntake` | 唯一的标准加载路径；桌面壳只负责组装端口 |
| `ProgressSink` | `(done, total)` 回调，供 UI 显示真实进度 |
| `AppError` | `Source` / `Format` / `Stats` 三类可展示错误 |

## 依赖边界

```text
application ──> domain
```

`application` 不依赖 infrastructure、providers 或 Tauri。数据源和持久化通过端口注入。

## 测试

```powershell
cargo test -p neoradar-application
```

测试用固定 `BattleSource` 和 `StatsProvider` 验证编排顺序、错误传播和战场聚合。

## 非目标

- 不解析 replay / `tempArenaInfo.json`；
- 不发起 HTTP 请求；
- 不读写设置、关注名单或游戏资源；
- 不包含任何 Tauri 命令或窗口逻辑。
