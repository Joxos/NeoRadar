# NeoApeRadar

World of Warships 对局伴侣的 Windows 重写版：监听 `tempArenaInfo.json` / `.wowsreplay`，取回公开战绩，渲染双方战力，并生成可粘贴到游戏聊天的输出文本。

- 技术栈：Tauri 2.12 + Svelte 5 + TypeScript + Rust
- 平台：Windows 11（x64），MSIX 交付
- 使用场景：个人自用；不迁移旧版 ApeRadar 数据
- 状态：**设计 / 架构已定，尚未开始实现**

## 文档

- [ADR-0001：技术栈、架构与 MSIX 交付](docs/ADR-0001-stack-and-packaging.md)
- [设计方向：Quiet Bridge](docs/design-direction.md)
- [设计稿](design/mock.html) ｜ 截图：[深色](design/shots/quiet-bridge-dark.png) · [浅色](design/shots/quiet-bridge-light.png) · [详情卡](design/shots/quiet-bridge-detail.png)

## 设计稿

`design/mock.html` 是自包含的交互原型（无依赖，用 Edge 直接打开）：

- `?theme=light` 浅色；`?static=1` 关闭入场动画；`?hover=1` 固定展示详情卡
- 数据为虚构样例，仅用于视觉走查；不连接游戏或 API
- 仅在 1600×1000 下人工走查过；真实实现按 100%–150% DPI 适配

## 计划中的结构

```text
crates/
  domain/            Battle / Participant / PlayerStats / 加权胜率 / 排序 / 输出模板
  application/       BattleIntake 用例、端口、状态机、重试/取消
  providers/         WG Public / Vortex / Yuyuko
  infrastructure/    replay 读取、文件监听、Settings、ShipCatalog、WatchList、日志
apps/desktop/
  src/               Svelte 5 + TS 前端
  src-tauri/         Tauri shell、命令、事件、托盘、窗口
packaging/           MSIX 清单、签名脚本、App Installer 清单
```

## 待定

1. MSIX 只做侧载，还是同时上架 Microsoft Store（影响 AppData 虚拟化与签名策略）。
2. 首版范围：核心闭环（检测 → 面板 → 输出 → 复制）还是全功能对等。
