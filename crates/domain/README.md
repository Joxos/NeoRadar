# neoradar-domain

NeoRadar 的纯领域模型。这里只描述“战斗是什么”，不处理文件、网络、Tauri、设置或 UI。

## 职责

- 定义一场战斗的稳定数据形状：服务器、关系、舰船、参与者、玩家统计、关注状态。
- 定义 `Battlefield`：按阵营拆分后的战场视图，以及双方的平均统计。
- 定义统计值的三态语义：已知、玩家隐藏、数据源不可用。
- 提供不依赖 IO 的排序/聚合规则，保证 UI 和数据源看到的是同一套领域语义。

## 模块

| 文件 | 内容 |
| --- | --- |
| `battle.rs` | `Server`、`Relation`、`ShipClass`、`ShipNameLanguage`、`ShipInfo`、`Participant`、`Battle`，以及卓越印记类型 |
| `battlefield.rs` | `Battlefield`、`TeamAggregate`；按原 ApeRadar 规则分阵营、排序和求平均 |
| `stats.rs` | `StatValue`、`AccountStats`、`ShipStats`、`PlayerStats` |
| `watch.rs` | `WatchStatus`（本地关注标记） |

## 关键约束

- `Server` 只表示已经解析出的服务器；`auto` 属于设置层，不属于 `Battle`。
- `Relation::SelfPlayer` 和 `Relation::Ally` 都算友方。
- `StatValue` 不能用 `-1` 之类的哨兵值：`Hidden` 表示玩家隐藏，`Unavailable` 表示数据源没拿到，两者在 UI 上语义不同。
- `Battlefield::from_battle` 的排序是稳定的：舰种、等级降序、账号胜率降序；未知统计排在同类最后，完全相同的键保持原始名单顺序。
- 团队平均值只统计 `Known` 值，`Hidden` / `Unavailable` 不参与分母。

## 依赖边界

```text
domain  <-  application  <-  infrastructure / providers / desktop
```

`domain` 不应依赖 workspace 中的任何其他 crate。当前只依赖 `serde` 和 `chrono`。

## 测试

```powershell
cargo test -p neoradar-domain
```

## 非目标

- 不读取 `tempArenaInfo.json` / replay；
- 不调用 WG / Vortex；
- 不读写设置、关注名单或游戏资产；
- 不处理 Tauri IPC 或任何 UI 状态。
