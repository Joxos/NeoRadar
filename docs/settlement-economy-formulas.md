# 结算四页与“银币与经验”公式

> 适用版本：World of Warships 15.10（CN 客户端，build 13533442）
> 数据源：demo 包流末尾的结算 JSON（`playersPublicInfo` / `privateDataList` / `commonList`）与 demo 文件头的 meta JSON
> 真值截图：`2026-11-16 23:56 46_Estuary`，Conqueror，失败（30 场样本中的最后一局）
> 30 局校验样本：`D:\Games\World_of_Warships_CN360\replays` 下 30 个有效 `.wowsreplay`

结算页的四个标签（`个人成绩 / 队伍成绩 / 详细报告 / 银币与经验`）不是四块独立数据，而是同一份结算 JSON 的四个视图：

| 页面 | 主要数据 |
| --- | --- |
| 个人成绩 | `playersPublicInfo[自己]` 的伤害/勋带/planes、`interactions`、`privateDataList[7]` 收益摘要 |
| 队伍成绩 | 全体 `playersPublicInfo` 的 `exp`、`ships_killed`、`planes_killed_by_ship/plane`、`achievements`、存活状态 |
| 详细报告 | `playersPublicInfo[自己].interactions`（按敌人）、`received_damage_*`、`agro_*`、`cp_*`、`module_*`、`distance`、`life_time_sec` |
| 银币与经验 | `privateDataList[4]`（高账）、`[7]`（基础经济）、`[8]`（系数/支出）、`[9]`（加成明细） |

**运行时只读 demo 的 JSON**；下面的公式用于把 demo 里的原始字段还原成游戏 UI 的显示值，不依赖任何外部接口或拟合模型。基础收益（`init[0]`/`[3]`）本身的拟合研究见 [base-earnings-fit.md](base-earnings-fit.md)，那是统计近似，不替换页面数据。**页面上的基础银币/经验直接使用 demo 的 `init[0]/[3]`；目标类型、伤害占比、击杀奖励、占领/点亮、胜负等规则已经包含在这两个基础值里，本文的显示层公式不重新计算它们。**

## 0. 先分清两层：基础收益 vs 结算显示

### A. 基础收益（demo 只给最终值）

游戏在战斗结束时先把战斗表现折算成两个基础值：

- `init[0] credits`：基础银币；
- `init[3] exp`：基础经验（胜局已含胜利 ×1.5）。

这一层会用到：对舰伤害及其目标类型/等级权重、击杀奖励（社区常说的“击杀按目标血量约 10% 折算收益”一类规则）、占领/防御/点亮/协助、胜负等。具体权重由客户端/服务器计算，demo 只保存最终结果，不保存逐项分解。

几局对比（两局 Conqueror、一局 Pobeda，本机 30 局样本）：

| 回放 | 结果 | 伤害 | 击杀 | `raw_exp` | `init[3]` | `init[0]` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 50_Gold_harbor | 胜 | 159 846 | 2 | 1 173 | 1 759 | 205 639 |
| 46_Estuary | 负 | 131 688 | 0 | 830 | 830 | 155 242 |
| 14_Atlantic（Pobeda） | 负 | 19 041 | 0 | 569 | 569 | 58 629 |

可以看到基础值随战斗表现/胜负变化；目标类型、伤害占比、击杀奖励等都已经体现在这些数字里。

### B. 结算显示（本文后面的公式）

从 A 的两个基础值出发，套高账系数、加成、支出、取整，得到“银币与经验”页的两列。本文后面的公式只描述 B 层，不再重复计算 A 层。

### 记号

- `init` = `privateDataList[7]`（`init_economics`，5 项）。
- `ce` = `privateDataList[8]`（`common_economics`，32 项）。`ce[1]` 是下标 1 的 `auto_repair_credits`（折后修理费），不是“第 1 项收益”；本文用到的下标见下一节表格。
- `subtotal` = `privateDataList[9]`（`subtotal_economics`，6 项）。
- `ceil(x)` = 向上取整；实现里对距离整数小于 `1e-9` 的浮点噪声先归一。

**页面为什么不用拟合值替换基础值？** 基础收益的统计拟合已经单独做了：[基础银币/经验的可拟合模型](base-earnings-fit.md)。PvP 基础经验 LOBO R² 0.892 / MAE 78 XP，基础银币 R² 0.703 / MAE 21k；但它是 30 局的统计近似，不是服务端原公式，截图局本身就有 174 XP / 12.7k 银币的误差。结算页要显示游戏内的精确数字，仍直接使用 demo 的 `init[0]`/`init[3]`；拟合模型用于解释/归因/缺字段 fallback。

## 1. 经济输入

### `playersPublicInfo[自己]`

- `415 raw_exp`：应用胜利加成前的经验。
- `416 exp`：**含胜利 ×1.5** 的经验；30 局里 `init_economics[3] == exp` 恒成立。
- 队伍成绩页的经验列用的就是 `416 exp`，所以胜方 2142 而不是 1428；败方二者相等。

### `privateDataList[7] init_economics`

| 下标 | 字段 | 用途 |
| ---: | --- | --- |
| 0 | `credits` | 基础银币 |
| 1 | `credits_penalty` | 银币惩罚（从基础银币扣除） |
| 2 | `exp_penalty` | 经验惩罚（从基础经验扣除） |
| 3 | `exp` | 基础经验（胜局已含胜利 ×1.5） |
| 4 | `credits_compensation` | 银币补偿（加回基础银币） |

```text
credits_base = init[0] - init[1] + init[4]
exp_base     = init[3] - init[2]
```

30 局里 `init[1]`、`init[2]`、`init[4]` 全为 0；本批截图局也是如此。非零分支在客户端里按上式折叠进基础值，不单独显示成一行。

### `privateDataList[8] common_economics`

| 下标 | 字段 | 截图局 | 用途 |
| ---: | --- | ---: | --- |
| 0 | `auto_repair_list` | 两条折扣 | 修理折扣百分比 |
| 1 | `auto_repair_credits` | 127500 | 折后修理费（UI 直接显示） |
| 2 | `auto_repair_factor` | 0.85 | 1 + Σ折扣；UI 显示 -15% |
| 3 | `auto_load_list` | `[[180, 54000], …]` | 弹药 `[射击数, 银币]` |
| 4 | `auto_load_credits` | 54000 | 弹药费 |
| 5 / 9 / 11 | `auto_camo_credits` / `auto_signals_credits` / `auto_boost_credits` | 0 | 涂装/信号旗/收益加成支出 |
| 21 | `free_exp_factor` | 0.1 | 全局经验 = 10% 战舰经验 |
| 24 | `wows_premium_credits_factor` | 1.5 | 战舰高账银币系数 |
| 25 | `wows_premium_exp_factor` | 1.65 | 战舰高账经验系数 |

30 局的涂装/信号旗/收益加成/`deficit_list` 均为 0；公式按“存在则扣减”处理。

本文用到的 `ce` 下标：`ce[1]` 修理费、`ce[4]` 弹药费、`ce[5]` 涂装费、`ce[9]` 信号旗费、`ce[11]` 收益加成费、`ce[21]` 全局经验系数、`ce[24]/[25]` 战舰高账系数。`ce[22]/[23]` 是 WG 高级账号系数，本批未出现。

### `privateDataList[9] subtotal_economics`

6 项，顺序为 `0 精英/1 全局/2 战舰/3 银币/4 指挥官/5 账号等级`。每项形如：

```json
{
  "base": [["CLAN_SUPPLY_BONUS", 0.05, true, 0]],
  "mod":  [[4272943024, 1.0, true, 0]],
  "sse":  []
}
```

- `mod`/`sse` 是经济加成（信号旗/涂装/收益加成）；本批 30 局里每个货币最多一个 `mod`。
- `base` 是客户端基数加成，本批只出现两种：
  - `CLAN_SUPPLY_BONUS` → UI“军团奖励 +N%”；
  - `FIRST_WIN` → UI“每日获胜奖励 +N%”（每艘船每天首胜；本批 6 局）。
- `mod` 的数字 id 只是道具标识，UI 不翻译；只显示百分比和金额。

## 2. 两列与高账系数

经济页固定两列：

| 列 | 银币系数 | 经验系数 |
| --- | ---: | ---: |
| 无高级账号 | 1.0 | 1.0 |
| 有战舰高级账号（`premium_type=2`） | `ce[24] wows_premium_credits_factor` = 1.5 | `ce[25] wows_premium_exp_factor` = 1.65 |

30 局全部 `premium_type=2`。`premium_type` 0/1（WG 高级账号）未在本批出现；客户端本地化里存在“有Wargaming高级账号”的列标题，但系数/标题未观测，代码按同一结构处理并保留 `premium_type` 字段。

## 3. 公式

所有“行”独立向上取整；先取整“获得”，再逐条计算加成行，最后求和。银币的“战斗所得”行 = 获得（**不是**获得+加成），个人页的“战斗所得”才是获得+加成。

```text
# col = 无高账 / 有战舰高账
f_cred(col) = col.premium ? ce[24] (wows_premium_credits_factor) : 1.0
f_exp(col)  = col.premium ? ce[25] (wows_premium_exp_factor)  : 1.0

earned_credits(col) = ceil(credits_base * f_cred(col))
earned_exp(col)     = ceil(exp_base * f_exp(col))

# 加成：subtotal[3]=银币 / [2]=战舰 / [4]=指挥官
# 每个 mod/sse/base 条目单独一行、单独 ceil，再求和
bonus_rows(col) = [ ceil(earned * pct) for each entry in mod + sse + base ]
bonus(col)      = Σ bonus_rows(col)

# 银币
spent        = ce[1]    # auto_repair_credits：折后修理费
             + ce[4]    # auto_load_credits：弹药费
             + ce[5]    # auto_camo_credits：涂装费
             + ce[9]    # auto_signals_credits：信号旗费
             + ce[11]   # auto_boost_credits：收益加成费
net_credits  = earned_credits + bonus_credits - spent
personal_credits = earned_credits + bonus_credits   # 个人页“战斗所得”

# 战舰经验（经济页“总共”的白色星）
ship_total = earned_exp + bonus_ship

# 全局经验（经济页“总共”的绿色星；单次 ceil）
# ce[21] = free_exp_factor (0.1)
free = ceil(earned_exp * ce[21] * (1 + Σ subtotal[1] mod/base/sse))

# 指挥官经验 / 精英指挥官经验
crew_total = earned_exp + bonus_crew
elite      = ceil(crew_total * 0.05)
```

截图局的逐行结果：

| 行 | 无高级账号 | 有战舰高级账号 |
| --- | ---: | ---: |
| 银币 战斗所得 / 获得 | 155 242 | 232 863 |
| 银币 加成（+40%） | 62 097 | 93 146 |
| 银币 已花费（修理 127 500 + 弹药 54 000） | -181 500 | -181 500 |
| 银币 总共 | 35 839 | 144 509 |
| 战舰经验 战斗所得 / 获得 | 830 | 1 370 |
| 战舰经验 加成（+100% 与军团 +5%） | 872 | 1 439 |
| 战舰经验 总共（全局 / 战舰） | 623 / 1 702 | 1 028 / 2 809 |
| 指挥官 战斗所得 | 830 | 1 370 |
| 指挥官 加成（+200% 与军团 +15%） | 1 785 | 2 946 |
| 指挥官 总共（精英 / 指挥官） | 131 / 2 615 | 216 / 4 316 |
| 个人页战斗所得（银币/战舰/全局） | — | 326 009 / 2 809 / 1 028 |

### 取整顺序的反例

- `232863 × 0.4 = 93145.2 → 93146`：排除 floor/round。
- `1370 × 1.05 = 1438.5 → 1439`：排除银行家舍入。
- `1370 × 2.0 = 2740`，`1370 × 0.15 = 205.5 → 206`，合计 `2946`；不是 `ceil(1370 × 2.15) = ceil(2945.5) = 2946`（本局相同，但 30 局里 22 处不同，必须逐行取整再求和）。
- `622.5 → 623`、`1027.5 → 1028`：全局经验用一次 ceil；不能用 `round`。
- 浮点噪声：`1312 × 0.1 × 7.5` 在 f64 里是 `984.0000000000001`，而游戏/精确算术是 984；实现里先判断“与整数的差 < 1e-9”再 ceil，避免多 1。

## 4. 30 局校验

下面的校验只覆盖 **B 层（基础值之后的显示）**，不校验 A 层的基础收益公式。

- 30/30 局的 `credits_base / exp_base / 两列 11 项显示值 / personal 3 项` 共 750 个值与独立复算完全一致（误差 0）。
- 918 条玩家记录中：
  - 败方 `exp == raw_exp`：586/586；
  - 胜方 `|exp - 1.5 × raw_exp| ≤ 1`：332/332。
- 6 局出现 `FIRST_WIN`（每日获胜奖励）；事件战（e15 Bermuda Triangle，5 局）不计首胜。
- 4 局的无高账列净收益为负（最低约 -61 742）；公式不截断，UI 的红字/负数样式未在本批截图中观测。

复跑：

```powershell
cargo run -p neoradar-infrastructure --example dump_economy -- "D:\Games\World_of_Warships_CN360\replays"
```

## 5. 详细报告与队伍成绩的关键口径

- **顶部受伤敌舰轮播**：`playersPublicInfo[自己][417] interactions` 的**父字段**伤害求和，按降序取前 6 艘；父字段下标为 `49–61, 65–66, 70–76, 80, 84–92, 94`。不要加 `_avia/_alt/_airsupport/_manual` 子项、`93 damage_adbomb`（与 65 重复）、`95 damage_shields` 或 217–236 的飞机伤害；30/30 局这样求和等于 `public[438]` 总伤害。
- **受到的伤害**：按主/副炮 AP/CS/HE、鱼雷（normal/deep/alter）、炸弹、鱼雷机炸弹、火箭、跳弹、深水炸弹、火灾、进水、冲撞、导弹/激光等父字段求和；火箭只取 `received_damage_rocket`，不要再加 `rocket_avia`。
- **瘫痪**：`received_module_breaks_artillery/torpedo/atba/air_defense/depth_charge`（284–288）之和，不是 `module_breaks`（272）。
- **损失飞机**：`planes_lost`（490），不是 `ships_lost`（489）。
- **击毁飞机**：`planes_killed_by_ship`（292）+ `planes_killed_by_plane`（293）；个人页/详细报告中列图标行可显示来源分解。
- **侦察航空中队数**：`first_planes_spotted_by_ship`（28）；本批 29 为 0，代码按 28+29 处理。
- **航行距离**：`[23] distance` 已经是**公里**（39.783），不要再 ÷1000。
- **开始时间** `commonList[2]`、**持续时间** `commonList[8]`、**战斗消耗时间** `[22] life_time_sec`。
- **队伍成绩**：按 `exp`（416）降序；该列含胜利 ×1.5、不含经济加成。击沉 `ships_killed`（32）、击落 `planes_killed_by_ship + by_plane`、成就 `achievements`（10）。
- **个人页“战斗所得”**：高账列（或实际高账列）的 `earned + bonus`；经济页同名行只显示 `earned`，两者不要混用。
- **勋带**：`RIBBON_*` 493–548；个人页固定显示伤害 + 协助摧毁/起火/发现/命中/击落/防御，非零的击毁/进水/装甲区可作为补充。

## 6. 未观测/限制

- `premium_type` 0/1 的列标题与经验系数未在本批出现。
- 惩罚/补偿/deficit、涂装/信号旗/收益加成非零、SSE 非空、`*_enabled=false`、`aogas_factor<1`、负净收益的 UI 样式没有截图真值；代码按同一公式处理。
- 胜局的“胜利加成”是否在 UI 单列一行未观测；`init[3]` 已含胜利 ×1.5，显示口径按“基础经验已含胜利加成”处理。
- 详细报告只对录制者（自己）存在完整 `interactions`；其他玩家的逐敌人数据不在 demo 里。
- 成就只有 id/次数，没有客户端成就名称/图标目录；UI 用通用勋章图标。
- 地图中文名是内置的样本映射（30 局覆盖的地图），新地图回退到内部名。
