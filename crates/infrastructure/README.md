# neoradar-infrastructure

NeoRadar 的基础设施适配层：把 Windows 文件系统、游戏目录、回放容器、设置和游戏资产接到应用层端口上。

## 职责

- 读取 `tempArenaInfo.json` 和 `.wowsreplay` 中的战斗元数据。
- 把 `tempArenaInfo.json` 映射成领域 `Battle`，并用抽取出的资产包补全名称/舰种/等级/国家。
- 在已完成回放中提取结算 JSON，并转换成 UI 使用的结算/经济数据模型。
- 通过 `GameAssetStore` 提供游戏图标、船剪影、成就名和本地化文本（只读资产包，不在运行时解包）。
- 读写设置、关注名单和用户数据目录，处理并发的原子写入。
- 根据 `profile/clientrunner.log` 自动判定服务器。

## 模块

| 文件 | 职责 |
| --- | --- |
| `arena.rs` | 读取 `tempArenaInfo.json` 或 replay 头部的 JSON；查找最新战斗文件/已完成回放；`battle_from_arena` 映射为 `Battle` |
| `file_source.rs` | `BattleSource` 的本地实现：arena → domain battle，再用 `ShipCatalog` 补船名 |
| `game_assets.rs` | **唯一游戏资产接口** `GameAssetStore`：打开抽取目录，`ship_catalog()` + `snapshot()` 输出 `GameAssetsDto`；无包时降级为空 |
| `paths.rs` | 用户数据目录、设置文件、关注名单文件路径 |
| `replay_results.rs` | 从完成回放的 packet stream 提取结算 JSON，映射玩家/武器/成就/交互数据 |
| `replay_results/economy.rs` | 将 `privateDataList` 映射为游戏内“银币与经验”两列 |
| `server_resolver.rs` | 单服务器自动识别：读取 `profile/clientrunner.log` 最后一个 `Selected realm:` |
| `settings.rs` | 设置模型、校验、JSON 原子保存、坏文件备份 |
| `ship_catalog.rs` | 从资产包 `manifest.json` 的 `ships` 构建船只目录，按语言返回 `ShipInfo` |
| `watchlist.rs` | 按服务器/账号保存关注状态，并在加载战斗时应用 |

资产包的格式、抽取应用和更新流程见[游戏资产文档](../../docs/game-assets.md)。

## 关键约束

- **用户数据目录**是 `%LOCALAPPDATA%\com.joxos.neoradar`，不能和 NSIS 安装目录 `%LOCALAPPDATA%\NeoRadar` 混用；卸载器会删除安装目录。
- 游戏文件可能正在被客户端替换，Windows 打开文件时使用共享读写模式。
- `temp.wowsreplay` 是录制中的临时文件；旁边存在 `.wowsreplay.temp` 时不算“已完成回放”。
- 设置/关注名单写入使用临时文件 + rename，避免半写文件；设置 JSON 损坏时改名为 `.json.bad` 并回退默认值。
- `replay_results.rs` 的 `PUBLIC_*` 字段索引绑定当前客户端 build；游戏大版本更新时这是首要校准点。
- 资产包只读：路径限定在 `gui/…` 之下（拒绝 `..`、反斜杠和绝对路径），缺失文件只是省略，不合成素材；清单损坏或无包时返回空 DTO 与空目录，不让 UI 崩溃。

## 依赖边界

```text
infrastructure ──> application ──> domain
infrastructure ──> game-assets（资产包清单/读取，不含解包代码）
```

不依赖 `providers` 或 Tauri。`FileBattleSource` 实现 `application::BattleSource`，`WatchListStore` 实现 `application::WatchList`。

## 测试与诊断

```powershell
cargo test -p neoradar-infrastructure
cargo run -p neoradar-infrastructure --example replay_results -- <path>
cargo run -p neoradar-infrastructure --example replay_stream_stats -- <path>
cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets
cargo run -p neoradar-infrastructure --example ship_catalog_probe -- apps/desktop/game-assets
```

`examples/` 是本地诊断工具，不进入发布流程。

## 非目标

- 不决定调用哪个统计源（由 `providers` 负责）；
- 不包含 Tauri 命令、窗口、托盘或前端逻辑；
- 不读取游戏安装包（`res_packages`/idx），那是 `apps/asset-extractor` 的职责；
- 不把游戏资源或用户数据提交进仓库。
