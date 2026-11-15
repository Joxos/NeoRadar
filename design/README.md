# 设计稿说明

`mock.html` 是 Quiet Bridge 方向的静态高保真原型，用来对齐视觉与信息层级，不是可运行的应用。

## 查看

直接用 Edge 打开（无依赖、无构建）：

```powershell
start .\design\mock.html
```

查询参数：

| 参数 | 作用 |
| --- | --- |
| `?theme=light` | 强制浅色主题 |
| `?static=1` | 关闭入场动画（截图用） |
| `?hover=1` | 固定展示第一名我方玩家的详情卡 |

界面内可交互：主题切换、行悬停详情卡、复制按钮（toast）。

## 截图

`shots/quiet-bridge-dark.png`、`shots/quiet-bridge-light.png`、`shots/quiet-bridge-detail.png` 由 Edge headless 在 1600×1000 下生成：

```powershell
$edge = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
& $edge --headless=new --disable-gpu --hide-scrollbars --window-size=1600,1000 `
  --virtual-time-budget=6000 --user-data-dir="$env:TEMP\neoradar-shot" `
  --screenshot="design\shots\quiet-bridge-dark.png" `
  "file:///D:/source/dsh/NeoApeRadar/design/mock.html?static=1"
```

`shots/app-svelte-dark.png` 是 Svelte 实现的实际渲染（浏览器预览，1544×944）；数据来自 Rust 领域层生成的 `apps/desktop/public/sample-battle.json`，与 Tauri 命令返回的 DTO 同形。

实现截图：

- `shots/app-svelte-dark.png` / `shots/app-svelte-light.png`：深/浅色主界面（纵列账号/单船、自适应切角舰种图标、等级跟在图标后、填满行高的方形成分标签、自己标记、KDE）
- `shots/app-settings.png`：设置对话框（游戏路径、服务器、数据源、输出模板、游戏数据扫描入口）
- `shots/app-onboarding.png`：首次运行（先设置游戏路径）
- `shots/app-menu.png`：右键玩家菜单（关注切换、取消关注、复制战绩）
- `shots/app-game-data.png`：游戏数据扫描（版本/构建/本地化、船名列表、内置结算字段索引）
- `shots/app-results-overview.png` / `app-results-team.png` / `app-results-personal.png` / `app-results-economy.png`：全屏结算四页

## 已知取舍

- 数据为虚构样例；舰种颜色、阈值与文案只用于走查。
- 未实现空状态、加载/重试、设置页、真实 MSIX 标题栏；这些在实现阶段补齐。
- 详情卡的“账号 / 单船”字段以旧版信息结构为参考，最终以领域模型为准。
