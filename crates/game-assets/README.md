# neoradar-game-assets

游戏资产包的**格式定义与读取层**，不含任何解包代码。

`apps/asset-extractor` 是唯一读取游戏安装（`bin/<build>/idx` + `res_packages`）的程序，它把一个目录写成：

```text
<out>/manifest.json   schema、来源 build/locale、ships、achievements、texts
<out>/gui/…           客户端 GUI 文件按虚拟路径镜像
```

本 crate 提供：

| 项 | 说明 |
| --- | --- |
| `BundleManifest` / `ShipRecord` / `AchievementRecord` | `manifest.json` 的类型（`SCHEMA` 不匹配会被拒绝） |
| `AssetBundle::open(dir)` | 打开并校验资产包 |
| `AssetBundle::read("gui/…")` | 只读 `gui/` 下的相对路径，拒绝 `..`、反斜杠、绝对路径 |
| `catalog_entries()` | 清单里的船只 id → 记录 |

使用方：

- `crates/infrastructure` 的 `GameAssetStore`：程序唯一的资产接口（`ship_catalog()` + `snapshot()`）；
- `apps/asset-extractor`：写入 `manifest.json`。

架构、更新流程与发布打包见[游戏资产文档](../../docs/game-assets.md)。

## 测试

```powershell
cargo test -p neoradar-game-assets
```
