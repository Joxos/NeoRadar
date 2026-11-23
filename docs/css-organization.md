# CSS 组织

## 目标

全局只保留三类东西：设计 token、元素 base、真正共享的原语。其余样式跟着组件走，由 Svelte scoped CSS 负责隔离。`app.css` 退化为入口和 app 外壳。

## 目录

| 文件 | 负责什么 | 行数 |
| --- | --- | ---: |
| `src/styles/tokens.css` | 深浅色 token、`--z-*` 堆叠顺序、`--titlebar-h` | 68 |
| `src/styles/base.css` | reset、body、`button`、reduced-motion | 23 |
| `src/styles/primitives.css` | 2 个以上组件共用的类 | 107 |
| `src/app.css` | 三行 `@import` + `.app` 外壳 | 35 |
| 各组件 `<style>` | 自己的布局、排版、状态样式 | 见文件 |

`primitives.css` 目前只有这些：

- `.mono`、`.micro` — 排版工具类；
- `.icon-btn`、`.copy-btn`、`.ghost-btn` — 跨组件按钮；
- `.hollow-name` — 沉船舰名的共享语义；
- `.overlay-surface` — 悬浮卡和玩家菜单共用的边框/背景/阴影/毛玻璃。

## 规则

1. 颜色、字号、z-index、标题栏高度 → `tokens.css`。组件里不发明新的色值体系。
2. reset、`body`、`button`、`prefers-reduced-motion` → `base.css`。
3. 只有**至少两个组件**用到的类才进 `primitives.css`；一个组件用的放它自己的 `<style>`。
4. 组件 `<style>` 只写自己模板里的类。要伸进子组件 DOM（lucide 图标、`ShipTypeIcon`）必须用 `:global(...)`，并在旁边写明原因。
5. 悬浮层的 `z-index` 一律用 `--z-*`，不再写 60/70/71/74/75/76 这类魔数。

## 这次修掉的隐性耦合

迁移前，`app.css` 里有些“看起来属于 A 组件”的全局类，实际也命中了结算页：

- `.detail-grid` / `.detail-col`（DetailCard）命中了 DetailedReport，后者悄悄拿到 `margin-top: 10px` 和 `display: flex; gap: 5px`。现在这些声明显式写进 DetailedReport 自己的 `<style>`，标注 `absorbed`，像素不变。
- `.tier` 的 `min-width: 1.2em; text-align: center` 命中了 PersonalReport。现在由 PersonalReport 自己声明，击杀行恢复原来的对齐。
- `.team-head` 的 padding/border（TeamTable）命中了 TeamReport。去掉后队头排序按钮恢复 38px 全高，排序箭头可见；这是移除错误耦合后的修正。
- `.ship` 的 `flex: 1 1 auto` / `overflow: hidden`（TeamTable）命中了 EconomyReport 的总计数字。去掉后两组总计数字按组右对齐，不再出现中间大段空白；同样是修正。
- `.toast svg`、`.watch-inline svg`、`.win-btn svg`、`.mini-btn svg` 都指向子组件渲染的 SVG，迁移后改为 `:global(svg)`；`ShipTypeIcon` 的主题反色改为 `:global(html[data-theme="dark"]) .ship-type-icon`。

这些正是 `svelte-check` 的 unused-selector 警告能帮上忙的地方：全局 CSS 不会凭空告诉你某条规则已经没人用了。

## 验证

- `pnpm check`：0 errors，0 warnings。
- `pnpm build`：通过。
- 1440×900 十个视图（主界面深浅色、悬浮卡、菜单、Toast、四个结算页、设置）加 1280/1080/700 三个断点截图对比：
  - 主界面、悬浮卡、菜单、Toast、详细报告、设置：只有标题栏的实时计时文字不同（设置页 0 像素差）；
  - 个人成绩：吸收 `.tier` 规则后 0 像素差；
  - 队伍成绩、银币与经验：只有上面说明的两处“移除错误耦合”的修正。
- 体积相对重构前：CSS gzip 10.69 → 11.22 KB，JS gzip 54.35 → 54.67 KB，合计约 +0.85 KB。scoped hash 会带来这点开销，收益在隔离和可维护性。

截图：`scratch-shots/css-final/before` 与 `scratch-shots/css-final/after`。

## 后续

- 可以给 `app.css` 加一层 `@layer tokens, base, primitives;`，让组件 scoped 样式在层叠顺序上始终压过原语；目前没有互相覆盖，属于可选的加固。
- `.hollow-name` 仍然靠 `span.hollow-name.hollow-name` 提高特异性压过组件里的名字颜色；等各组件自己的名字色收敛后可以简化。
- 新样式默认写组件 `<style>`；进 `primitives.css` 必须说明第二个使用者是谁。
