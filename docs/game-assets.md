# 游戏资产：一个抽取应用、一个目录、一个接口

游戏内资产（船剪影、舰种/勋带/成就/精通/卓越印记图标、船只目录、客户端文案）一律由**一个抽取应用**从客户端抽出到**一个目录**，桌面程序只通过**一个接口**读取。运行时不再打开 `res_packages`，也不在代码里写任何游戏文案或船名。

```text
游戏安装 (bin/<build>/idx + res_packages)          ← 只有抽取器读
        │  cargo run -p neoradar-asset-extractor
        ▼
apps/desktop/game-assets/                           ← 唯一产物目录（不入 git）
        ├─ manifest.json     ships / achievements / texts / 来源信息
        └─ gui/…             客户端文件按虚拟路径镜像
        │  打包：Tauri resource `game-assets/`
        ▼
neoradar_infrastructure::GameAssetStore             ← 唯一接口
        ├─ ship_catalog()    船名/舰种/等级/国家
        └─ snapshot(req)     一局的图标、成就名、文案（GameAssetsDto）
        │  Tauri command `load_game_assets`
        ▼
Svelte UI（gameAssets.svelte.ts / gameText()）
```

## 1. 抽取应用

```powershell
$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'
cargo run -p neoradar-asset-extractor                      # 默认输出 apps/desktop/game-assets
cargo run -p neoradar-asset-extractor -- --game-root <dir> --out <bundle dir>
```

- 只读客户端：`game_info.xml`（build）、`bin/<build>/idx/{gui,system_data}.idx`、`res_packages`、`res/texts/<locale>/LC_MESSAGES/global.mo`。
- 每次抽取先删除 `<out>/gui`，避免残留已下架船只的图标；`manifest.json` 整体重写。
- 输出摘要（本机 15.10 CN 客户端实测）：1246 艘船、437 个成就、52 条文案、3134 个文件、约 11.5 MB。
- 镜像的客户端目录：`gui/ship_icons`、`gui/ship_dead_icons`、`gui/ribbons`、`gui/achievements`、`gui/mastery_system`、`gui/ship_achievements`，以及 `gui/fla/minimap/ship_icons/minimap_*`、`gui/service_kit/battle_results/icon_stat_*`。

## 2. 产物目录

| 项 | 说明 |
| --- | --- |
| 位置 | `apps/desktop/game-assets/`（`--out` 可覆盖） |
| 是否入库 | **不入 git**：`.gitignore` 忽略其内容，只提交占位的 `.gitkeep` |
| 打包 | `tauri.conf.json` 的 `bundle.resources` 把目录装进安装包的 `$RESOURCE/game-assets/` |
| 生成本地发布 | `scripts/release/build-release.ps1` 在 `WOWS_GAME_PATH` 存在时自动重跑抽取 |
| CI 发布 | GitHub Actions 没有游戏安装，安装包里没有资产 → 界面降级（无图标/文案、船名 `#id`） |

## 3. 清单格式（`manifest.json`）

```json
{
  "schema": 1,
  "generatedBy": "cargo run -p neoradar-asset-extractor",
  "clientBuild": "13533442",
  "locale": "zh_cn",
  "ships": { "<ship id>": { "index": "PBSB110", "nameZhCn": "征服者", "nameEnUs": "…", "nation": "united_kingdom", "class": "BB", "tier": 10 } },
  "achievements": { "<achievement id>": { "uiName": "FIREPROOF", "name": "耐火专精" } },
  "texts": { "IDS_BATTLE_STATS_DAMAGED_BY_1": "…" }
}
```

- `ships.<id>.index` 同时决定图标路径 `gui/ship_icons/<index>.png` 与 `gui/ship_dead_icons/<index>.png`。
- 运行时 UI 只查 `texts`：`gameText(key)` / `gt(key)`，缺失时留空（不合成游戏文案）。
- `achievements.<id>.uiName` 决定成就图标路径 `gui/achievements/icon_achievement_<uiName>.png`，`name` 是本地化名。
- `texts` 收录结算四页要打印的客户端文案：`IDS_BATTLE_STATS_*`（战报行、被击毁整族等）、`IDS_RIBBON_RIBBON_*` / `IDS_RIBBON_SUBRIBBON_*`（勋带名）、`IDS_SPACES/*`（地图名），以及徽章/精通 tooltip、结果标题、舰种、战斗类型、经济页行名等散装 key（本机 15.10 共 587 条）。
- 客户端没有的 id（如 `IDS_BATTLE_STATS_DAMAGED_BY_12/15–19` 等）界面回退同族 `_0` 或留空，不自行拼句、不写死中文。
- 仍未抽的少量文案：队伍表头排序提示、"火炮"汇总行、空状态说明等——它们在客户端 `global.mo` 里没有可直接对应的独立 key（搜索验证），属于应用自有文案，保留在前端代码里。
- 格式定义与读取在 `crates/game-assets`（包 `neoradar-game-assets`），`schema` 不匹配会拒绝加载。

## 4. 运行时接口

`neoradar_infrastructure::GameAssetStore` 是程序接触游戏资产的唯一入口：

| 方法 | 用途 |
| --- | --- |
| `GameAssetStore::open(dir)` | 打开抽取目录并校验清单；路径只允许 `gui/…` 相对路径 |
| `GameAssetStore::unavailable()` | 没有资产包时的空实现（不合成素材） |
| `ship_catalog()` | 从清单构建 `ShipCatalog`，船名缺失回退 `#id` |
| `snapshot(&GameAssetsRequest)` | 一局所需的图标/成就名/文案，输出 `GameAssetsDto` |

目录解析顺序（`apps/desktop/src-tauri/src/assets.rs`）：

1. `NEORADAR_GAME_ASSETS`（测试/自定义布局）；
2. 安装包的 `$RESOURCE/game-assets/`；
3. 开发构建的 `<src-tauri>/../game-assets`。

找不到目录或清单损坏时记一条 warn 并降级：`GameAssetsDto` 为空、船只目录为空（`#id`）。UI 侧只有 `gameAssets.svelte.ts`（`shipIconSrc` / `ribbonIconSrc` / `gameText` 等）一个模块。

## 5. 更新流程

客户端大版本更新后：

```powershell
$env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'
cargo run -p neoradar-asset-extractor
cargo run -p neoradar-infrastructure --example game_assets_probe -- apps/desktop/game-assets
```

确认 `clientBuild`、`locale`、船数/成就数/文案数符合预期后重新打包。资产目录不进版本库，因此 CI 产物默认不含资产；需要带资产的发布请在本地用 `build-release.ps1`（或先手动抽取再 `pnpm tauri build`）。
