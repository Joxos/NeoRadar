# 结算页「银币与经验」公式拟合报告（30 局真实回放）

> 输入：`D:\Games\World_of_Warships_CN360\replays` 的 30 份 `.wowsreplay` → `dump_results_json` 的 30 份结算 JSON（`dump/*.json`）。
> 唯一 UI 真值：截图局 `20261116_235536_PBSB110-Conqueror_46_Estuary`（失败），四页截图见 `scratch-shots/economy_full.png`、`personal_full.png`、`team_full.png`、`detailed_full.png`。
> 客户端文案：CN 15.10.0.13533442 的 `bin/13533442/res/texts/zh_cn/LC_MESSAGES/global.mo`（只读解析，用来确认行文案与产品系数）。
> 结论标注约定：**【数据可证】**＝30 局 dump 或截图像素可复现；**【推断】**＝有旁证但本批样本无法唯一确定；**【未观测】**＝30 局中该分支/字段从未出现。

---

## 0. 公式速览

对每一局、每一列 `col ∈ {无高账, 有高账}`：

```text
# 基础
credits_base = init[0] - init[1] + init[4]          # 银币、银币惩罚、银币补偿
exp_base     = init[3] - init[2]                    # 基础经验、经验惩罚

# 获得（经济页「获得」行）
earned_credits(col) = ceil(credits_base * f_cred(col))
earned_exp(col)     = ceil(exp_base     * f_exp(col))

# 加成（经济页「加成」行）：subtotal[3]=银币, [2]=战舰经验, [4]=指挥官经验
rows(col) = [ ceil(earned(col) * pct) for (kind,id,pct) in subtotal[cat].mod
                                                + subtotal[cat].base
                                                + subtotal[cat].sse ]
bonus(col) = Σ rows

# 银币
spent        = ce[1] + ce[4] + ce[5] + ce[9] + ce[11]   # 修理+弹药+涂装+信号旗+收益加成
net_credits  = earned_credits + bonus_credits - spent    # 经济页「总共」
personal_credits = earned_credits + bonus_credits        # 个人页「战斗所得」(326009)

# 战舰经验
ship_total(col) = earned_exp + bonus_exp                 # 经济页「总共」白色星

# 全局经验（绿色星，挂在战舰经验「总共」行）
free(col) = ceil(earned_exp(col) * ce[21]
                 * (1 + Σ subtotal[1].mod/base/sse pct))

# 指挥官经验 / 精英指挥官经验
crew_total(col) = earned_exp + bonus_crew(col)
elite(col)      = ceil(crew_total(col) * 0.05)
```

其中 `ceil = math.ceil`（向上取整，见 §8）：

| 列 | 银币系数 `f_cred` | 经验系数 `f_exp` | 截图局取值 |
|---|---:|---:|---:|
| 无高级账号 | 1.0 | 1.0 | — |
| 有战舰高级账号（`premium_type=2`） | `ce[24] wows_premium_credits_factor` | `ce[25] wows_premium_exp_factor` | 1.5 / 1.65 |

**结论：截图局的 36 项对照（34 个 UI 数字 + 2 个派生值）全部由上式复现，误差 0。**（`analyze_economy.py` 的 `screenshot checks: 36/36 pass`）

---

## 1. 输入、方法与证据等级

### 1.1 30 局清单

| 类型 | 局数 | 说明 |
|---|---:|---|
| RandomBattle 标准战 | 25 | 12v12；其中 6 局是「每日获胜奖励」首胜局 |
| EventBattle（e15 Bermuda Triangle） | 5 | 7v7 + AI 船；经济里没有修理/弹药支出 |
| 胜 / 负 | 17 / 13 | `commonList[3] == playersPublicInfo[me][6]` 判胜 |

30 局 dump 的 `playersPublicInfo` 每人 550 项、`privateDataList` 56 项、`commonList` 18 项，结构一致；`privateDataList[7..9]` 全部齐全。共 918 条玩家记录（含 289 个 bot 负账号 id）。

### 1.2 三类证据

1. **回放结算 JSON（30 局）**：唯一能给出每局基础值、加成明细、支出明细的数据源。
2. **截图局 UI（1 局）**：唯一能确认「UI 行文案、取整、运算顺序、两列口径」的真值。逐数字表见 §3.6。
3. **客户端本地化 `global.mo`**：只用于确认文案 key 与产品系数（如「战舰高级账号 = +65% 经验 / +50% 银币」），不参与数值计算。

### 1.3 不能从回放直接得到的东西

- 原始（折前）修理费：回放只给折后金额与折扣系数；
- 胜局的「胜利加成」是否在 UI 里单独成行（截图是败局，见 §4.5）；
- `premium_type` 0/1 的列标题/系数；本批 30/30 都是 2；
- 惩罚/补偿/deficit/SSE/涂装/信号旗/收益加成/金币支出非零时的 UI 行为；本批全部为 0。

---

## 2. 数据结构：`privateDataList[7..9]`

### 2.1 `[7] init_economics`（5 项）

| 下标 | 名称 | 本批 30 局 |
|---:|---|---|
| 0 | `credits` | 56142 ~ 380023，全非零 |
| 1 | `credits_penalty` | **恒 0** |
| 2 | `exp_penalty` | **恒 0** |
| 3 | `exp` | 499 ~ 2304，全非零；**始终等于 `playersPublicInfo[me][416]`（exp）** |
| 4 | `credits_compensation` | **恒 0** |

`init[3] == exp` 在 30/30 成立（见 §11），而 `exp` 对败方等于 `raw_exp`、对胜方等于 `1.5×raw_exp` 附近。所以 **经济页的经验基础已经包含胜利 ×1.5**；`init[3]` 不是 raw_exp。

### 2.2 `[8] common_economics`（32 项，本报告用到的）

| 下标 | 字段 | 截图局 | 用途 |
|---:|---|---:|---|
| 0 | `auto_repair_list` | `[[IDS_SSE_REPAIR_DISCOUNT,0.0],[IDS_CLAN_SUPPLY_REPAIR_DISCOUNT,-0.15]]` | 修理折扣明细；UI 的 `-15%` |
| 1 | `auto_repair_credits` | 127500 | 折后修理费，UI 直接显示 |
| 2 | `auto_repair_factor` | 0.85 | = 1 + Σ list 折扣；还原原价 |
| 3 | `auto_load_list` | `[[180,54000],[0,0]×6]` | 弹药 [射击数, 银币] |
| 4 | `auto_load_credits` | 54000 | 弹药支出，= list 银币之和 |
| 5/6 | `auto_camo_credits/gold` | 0/0 | 涂装支出（未观测非零） |
| 7/8 | `auto_camo_list/signals_list` | []/[] | 消耗品明细（未观测） |
| 9 | `auto_signals_credits` | 0 | 信号旗支出（未观测） |
| 10/11/12 | `auto_boost_list/credits/gold` | []/0/0 | 收益加成支出（未观测） |
| 13 | `deficit_list` | [] | 「未补给/用尽」列表（未观测） |
| 14–20 | `*_enabled` 布尔 | 全 true | 各经济项开关（未观测 false） |
| 21 | `free_exp_factor` | 0.1 | 全局经验转化率 |
| 22/23 | `premium_credits_factor` / `premium_exp_factor` | 1.5 / 1.5 | Wargaming 高级账号系数 |
| 24/25 | `wows_premium_credits_factor` / `wows_premium_exp_factor` | 1.5 / 1.65 | 战舰高级账号系数 |
| 26–29 | `camo/signals/boost/serve_applied` | 全 true | — |
| 30/31 | `aogas_factor` / `aogas_online` | 1.0 / 时间戳 | 收益倍率（本批恒 1.0） |

### 2.3 `[9] subtotal_economics`（6 项）

每项是 `{"base": [...], "mod": [...], "sse": [...]}`，不是数字。下标与币种：

| 下标 | 币种 | 在 UI 的位置 |
|---:|---|---|
| 0 | `elite_exp` | 指挥官「总共」行的灰色数字（精英指挥官经验） |
| 1 | `free_exp` | 战舰经验「总共」行的绿色数字（全局经验） |
| 2 | `ship_exp` | 战舰经验区 |
| 3 | `credits` | 银币区 |
| 4 | `crew_exp` | 指挥官经验区 |
| 5 | `acc_level` | 不显示（本批全空） |

条目格式：

```json
// mod：数字 id（客户端不翻译，按币种显示 “+N% 银币/战舰经验/…”）
[4272943024, 1.0, true, 0]
// base：字符串名（客户端有文案），本批只出现两种
["CLAN_SUPPLY_BONUS", 0.05, true, 0]   // UI: 军团奖励 +5%
["FIRST_WIN", 0.5, true, 0]            // UI: 每日获胜奖励 +50%（客户端 IDS_FIRST_WIN）
// sse：本批 30 局全部为空
```

`mod` 的 id 只是经济加成道具的标识（如 4272943024=+100% 战舰经验、4270845872=+800%、4250922928=+600% 全局、4282380208=+40% 银币、4283428784=+20%、4284870576=事件模式全项 +100%/+10%），**不需要也无法在 UI 里翻译**；UI 只显示百分比与金额。

---

## 3. 银币

### 3.1 两列与系数

- 左列标题 `IDS_WITHOUT_PREM = 无高级账号`，系数 1.0。
- 右列标题 `IDS_WITH_PREM_WOWS = 有战舰高级账号`（`premium_type=2` 时），系数 `1.5 / 1.65`。
- 客户端还存在第三个标题 `IDS_WITH_PREM = 有Wargaming高级账号`，对应 `premium_*` 系数（1.5/1.5）。因此 **两列并非永久固定为「无高账 / 有战舰高账」**，右列标题随账号高账类型变化；本批 30/30 是 `premium_type=2`，所以截图只能看到「有战舰高级账号」。详见 §7。
- 银币两列都用 `wows_premium_credits_factor` 还是 `premium_credits_factor`？**本批两者都等于 1.5，30 局无法区分**。按右列标题「有战舰高级账号」与 `IDS_PREMIUM_ACCOUNT_SUBHEADER`（+50% 银币/+65% 经验）选 `wows_premium_credits_factor`；经验侧有 1.65 的硬证据（§4.1），银币侧只能算【推断】。

### 3.2 「获得」与「加成」

```text
credits_base = init[0] - init[1] + init[4]
earned(col)  = ceil(credits_base * f_cred(col))
row(col, e)  = ceil(earned(col) * e.pct)      # e 遍历 subtotal[3] 的 mod/base/sse
bonus(col)   = Σ row(col, e)
```

- 截图局：`earned(无)=155242`；`earned(高)=ceil(155242×1.5)=232863`。
- 加成只有一条 `mod 0.4`：`ceil(155242×0.4)=62097`；`ceil(232863×0.4)=93146`。
- 银币的 `subtotal[3].base` 在 30 局里**始终为空**（没有军团/首胜银币加成），所以银币「加成」只有 mod 行。
- UI 行文案：`加成`（`IDS_MODIFIERS`）→ 明细行 `+40% 银币`（百分比来自 `pct`，币种来自 `IDS_ECONOMIC_BOOST_TYPE_CREDITSFACTOR_SIMPLE_SUMMARY_TOOLTIP = 银币`）。

> **「战斗所得」的歧义（重点）**：经济页银币区的「战斗所得」行显示的就是 `earned`（截图 155242 / 232863），「加成」是同级独立分组；而个人页的「战斗所得」是 `earned + bonus`（326009 = 232863+93146）。两个页面同名但语义不同，详见 §3.6 与 §10.6 第 8 条。

### 3.3 已花费

```text
spent = ce[1] + ce[4] + ce[5] + ce[9] + ce[11]
```

| UI 行 | 字段 | 截图局 | 规则 |
|---|---|---:|---|
| 修理（-15%） | `ce[1]` | -127500 | 显示折后金额；`-15%` = Σ `ce[0]` 中非零折扣值 |
| 弹药补充 | `ce[4]` | -54000 | = Σ `ce[3][i][1]`；`[180,54000]` 的 180 是射击数 |
| 涂装 | `ce[5]` | 0（行隐藏） | 银币；`ce[6]` 是金币（本批 0） |
| 信号旗 | `ce[9]` | 0（行隐藏） | — |
| 收益加成 | `ce[11]` | 0（行隐藏） | 银币；`ce[12]` 是金币（本批 0） |
| 其他 | — | — | 32 项里没有别的银币支出字段；`deficit_list` 不是金额 |
| 已花费合计 | Σ | -181500 | UI 显示负号 |

**修理还原**：

```text
repair_factor = ce[2]                    # 0.85
discount_sum  = Σ e[1] (e in ce[0])      # -0.15
assert repair_factor ≈ 1 + discount_sum
repair_full   = ce[1] / ce[2]            # 127500/0.85 = 150000（本批 30/30 整除）
```

- UI 显示的是**折后**金额，不是原价；原价只能这样反推，回放没有直接字段。
- `-15%` 来自 `IDS_CLAN_SUPPLY_REPAIR_DISCOUNT`。注意这两个 `IDS_*_REPAIR_DISCOUNT` **不在 `global.mo` 里**（不是客户端文案 key），所以 UI 不可能显示它们的名字，只显示合计百分比——这与截图「修理 -15%」一致。
- 30 局：5 局事件战 `ce[1]=ce[4]=0`；其余 25 局修理 127500/19550/63750（BB/CV 不同），弹药 3832~109791；30/30 满足 `ce[4] == Σ ce[3][i][1]`、`ce[2] == 1 + Σ折扣`、`repair_full` 为整数。

### 3.4 总共

```text
net(col) = earned(col) + bonus(col) - spent
```

截图局：`155242+62097-181500=35839`；`232863+93146-181500=144509`。

- 4 局的无高账列净收益为负（224449、231429、232741、234927，最低 -61742）。公式不截断；`deficit_list` 仍为空。UI 是否把负数标红/截断 **【未观测】**（本批没有这些局的截图）。
- 事件战没有支出，`总共 = 战斗所得 + 加成`。

### 3.5 惩罚 / 补偿（本批全 0）

`init[1] credits_penalty`、`init[2] exp_penalty`、`init[4] credits_compensation` 在 30/30 都是 0，所以：

- 它们对 30 局任何 UI 数字都没有贡献；
- 公式里暂按 `credits_base = init[0] - init[1] + init[4]`、`exp_base = init[3] - init[2]` 处理（即惩罚先减、补偿后加）；
- 但 `init[0]` 是否已经是净值、UI 是否把它们单列成「造成队友伤害的赔偿 / 队友造成伤害的补偿」行（客户端有 `IDS_BATTLE_STATS_FINE_OF_DAMAGE` / `IDS_BATTLE_STATS_FINE_FOR_DAMAGE`），**【未观测】**。建议实现时把它们作为可选的独立行/独立扣加项，而不是硬编码进基数。

### 3.6 截图局逐数字（银币）

| UI 行 | 无高级账号 | 有战舰高级账号 | 公式 |
|---|---:|---:|---|
| 战斗所得 | 155242 | 232863 | `init[0]`；`ceil(init[0]×1.5)` |
| 获得 | 155242 | 232863 | 同上 |
| 加成 | 62097 | 93146 | `ceil(earned×0.4)` |
| +40% 银币 | +40% / 62097 | +40% / 93146 | `subtotal[3].mod[0]=(4282380208,0.4)` |
| 已花费 | -181500 | -181500 | `127500+54000` |
| 修理 | -15% / -127500 | 同左 | `ce[1]`；`ce[2]=0.85` |
| 弹药补充 | -54000 | 同左 | `ce[4]` |
| 总共 | 35839 | 144509 | `earned+bonus-spent` |
| 个人页战斗所得 | — | **326009** | `earned+bonus`（不含支出） |

---

## 4. 战舰经验

### 4.1 获得

```text
exp_base = init[3] - init[2]          # 截图局 830
earned(col) = ceil(exp_base * f_exp(col))
             = 830 (无) / ceil(830×1.65)=1370 (高)
```

- **硬证据**：截图高账列「获得/战斗所得」= 1370。`830×1.65=1369.5→1370`；若用 `premium_exp_factor`(1.5) 得 1245，直接与截图不符。因此 `premium_type=2` 必须用 `wows_premium_exp_factor`。
- `init[3]` 对胜方已含胜利 ×1.5（§11），所以胜局的「获得」应是 `ceil(exp×1.65)`（exp 已是 1.5×raw）；败局即 raw。

### 4.2 加成（`subtotal[2]` 的聚合）

```text
rows(col) = [ceil(earned(col)*pct) for each mod/base/sse]
bonus(col) = Σ rows
```

截图局：

| UI 行 | 无高账 | 有高账 | 来源 |
|---|---:|---:|---|
| +100% 战舰经验 | +100% / 830 | +100% / 1370 | `mod (4272943024, 1.0)` |
| 军团奖励 | +5% / 42 | +5% / 69 | `base ["CLAN_SUPPLY_BONUS", 0.05]` |
| 加成合计 | 872 | 1439 | `830+42` / `1370+69` |

- **mod 行没有名字**（数字 id），UI 显示为 `+N% 战舰经验`；**base 行有名字**：`CLAN_SUPPLY_BONUS → 军团奖励`（`IDS_CLAN_SUPPLY_BONUS`），`FIRST_WIN → 每日获胜奖励`（`IDS_FIRST_WIN`）。
- 「加成」合计 = 各行金额之和（截图 872 = 830+42，1439 = 1370+69），**不是**「先加总百分比再取整」的单一 ceil（见 §8.2）。
- 30 局里每类最多只有 1 条 mod；base 可能有 2 条（`FIRST_WIN` + `CLAN_SUPPLY_BONUS`，6 局首胜局）。多 mod 的排序/分组【未观测】。
- `FIRST_WIN` 只出现在 **每艘船每天第一场胜利**：6 局（222821/224449/231429/155113/153435/162428），且 5 局事件战的胜利没有 `FIRST_WIN`。这与客户端文案「您用各艘战舰获胜一次或以上所得到的每日经验奖励」一致；事件战不计入每日首胜是【数据可证】（若事件战计入，21:01 的 Siegfried 首胜就会拿到 FIRST_WIN，而它没有，且 22:28 的随机战首胜拿到了）。

### 4.3 总共

```text
ship_total(col) = earned(col) + bonus(col)
```

截图：1702 / 2809。UI 同一行还显示绿色全局经验（§5）。

### 4.4 `exp` 与 `raw_exp` 的关系

- `playersPublicInfo[me][415] raw_exp`、`[416] exp`。
- 918 条玩家记录：**586 个败方记录 `exp == raw_exp`（100%，0 例外）**；**332 个胜方记录 `exp - 1.5×raw_exp ∈ {-1, -0.5, 0, +0.5}`，没有任何一例 |差| > 1**。
- 结论：`exp ≈ 1.5 × raw_exp`（胜方），败方 `exp = raw_exp`。±0.5/±1 的抖动来自服务器对「小数基础经验」的两次独立取整（`raw_exp` 与 `exp` 各自取整），不是别的加成；`FIRST_WIN` 不影响 `exp`（6 个首胜局仍是 1.5×）。
- 因此 **`init[3]` 用 `exp`，不要用 `raw_exp`**；否则胜局的经验/全局/指挥官会整体少 1/3。

### 4.5 胜局的「战斗所得」结构（【推断】）

经济页的「战斗所得」是一个分组，截图（败局）里它的唯一子行是「获得」。客户端里还存在 `IDS_BATTLE_BONUS = 胜利加成`。因此胜局很可能是：

```text
战斗所得 2142
  获得     1428   (= raw_exp)
  胜利加成 714    (= exp - raw_exp)
```

但本批没有胜局截图：**「胜利加成」是否真的在 UI 单列、以及 `获得` 显示 raw 还是 exp，无法证明**。数值层面不变——所有百分比加成、总共、全局、指挥官都以 `init[3]`（= exp，含胜利）为基数；本报告的实现建议直接以 `init[3]` 作为「战斗所得/获得」，若要单列胜利加成再用 `raw_exp` 拆（显示层可选项）。

---

## 5. 全局经验（绿色星）

```text
free_pct = Σ pct(subtotal[1].mod) + Σ pct(subtotal[1].base) + Σ pct(subtotal[1].sse)
free(col) = ceil(earned_exp(col) * free_exp_factor * (1 + free_pct))
```

截图局：`free_exp_factor=0.1`，`free_pct = 6.0(mod) + 0.5(clan) = 6.5`：

| 列 | 算式 | UI |
|---|---|---:|
| 无高账 | `ceil(830 × 0.1 × 7.5) = ceil(622.5)` | 623 |
| 有高账 | `ceil(1370 × 0.1 × 7.5) = ceil(1027.5)` | 1028 |

- 为什么 830→623：全局经验 = 战舰经验 × 10%，再吃 +650% 的全局加成（×7.5）。
- 为什么 1370→1028：高账先把战舰经验抬到 1370，再 ×10% ×7.5。
- **全局加成不单独出现在「加成」分组里**（截图「加成」872 = 战舰经验的 100%+5%，不含全局的 +650%）；它只体现在「总共」行的绿色数字。
- 30 局中 `free_exp` 的 mod 有 12 局为空、base 恒有 `CLAN_SUPPLY_BONUS`；`FIRST_WIN` 也会进 `subtotal[1].base`，所以首胜局的全局也额外 +50%。
- 用 `earned_exp(col)`（已取整）还是未取整的 `base×1.65` 计算，截图局无法区分（两者都 623/1028）；按 V1 口径（§8.2）统一用已取整的 earned。

---

## 6. 指挥官经验与精英指挥官经验

```text
earned_crew(col) = earned_exp(col)           # 与战舰经验同一基础（830/1370）
rows(col) = [ceil(earned_crew*pct) for subtotal[4].mod/base/sse]
crew_total(col) = earned_crew + Σ rows
elite(col) = ceil(crew_total(col) * 0.05)
```

截图局：

| 行 | 无高账 | 有高账 | 算式 |
|---|---:|---:|---|
| 战斗所得 | 830 | 1370 | 同战舰经验 |
| 加成 | 1785 | 2946 | `ceil(830×2.0)+ceil(830×0.15)=1660+125`；`2740+206` |
| 总共-精英（灰） | 131 | 216 | `ceil(2615×0.05)=ceil(130.75)`；`ceil(4316×0.05)=ceil(215.8)` |
| 总共-指挥官 | 2615 | 4316 | `830+1785`；`1370+2946` |

- **精英恒为 `ceil(指挥官总经验 × 5%)`**：客户端文案 `IDS_ELITE_XP_DESC` / `IDS_CURRENCY_ELITEXP_GET_DESCRIPTION` 明确写「相当于所获指挥官经验总额的 5%」。30 局全部按此式成立（我没有发现 `subtotal[0]` 非空的情况）。
- `subtotal[0] elite_exp` 在 30 局全为空；如果将来有精英加成，按同构逻辑应把它的 mod/base/sse 也加进 `elite` 基数（【推断】，未观测）。
- 指挥官加成 `+215%` = `mod 2.0` + `base CLAN_SUPPLY_BONUS 0.15`。UI 的「加成」是两行之和（截图指挥官区折叠，只能看到合计）。

---

## 7. 高账状态（`premium_type`）

| `premium_type` | 本批局数 | 右列标题（客户端 key） | 银币系数 | 经验系数 | 证据 |
|---:|---:|---|---:|---:|---|
| 0 | 0 | ？（可能只有「无高级账号」） | 1.0 | 1.0 | 【未观测】 |
| 1 | 0 | `IDS_WITH_PREM` = 有Wargaming高级账号 | `ce[22]` = 1.5 | `ce[23]` = 1.5 | 【推断】 |
| 2 | 30 | `IDS_WITH_PREM_WOWS` = 有战舰高级账号 | `ce[24]` = 1.5 | `ce[25]` = 1.65 | **【数据可证】** |

- 截图局 `premium_type=2`，高账列经验 1370 = `ceil(830×1.65)`，**排除** `premium_exp_factor`(1.5→1245)。
- 客户端文案 `IDS_PREMIUM_ACCOUNT_SUBHEADER`（战舰高级账号）写「+65% 经验和 +50% 银币」，与 `wows_premium_exp_factor=1.65 / wows_premium_credits_factor=1.5` 完全对应；`IDS_PREMIUM_ACCOUNT_WG`/`IDS_PREMIUM_ACCOUNT_WOWS` 两个产品并存，说明 `premium_*` 是 WG 高级账号的系数。
- **两列不是固定的「无高账 / 有战舰高账」**：客户端同时存在 `IDS_WITH_PREM`（WG）和 `IDS_WITH_PREM_WOWS`（WoWS）两个右列标题。截图只能证明 type=2 时显示后者。type=0 是否两列都显示、type=1 是否切换到 WG 列，**【未观测】**；实现时应把「右列标题 + 系数」绑定到 `premium_type`。
- 个人页摘要（326009/2809/1028）在 type=2 时等于高账列，**【数据可证】**；type=1/0 时取哪一列（推断：取实际高账类型的系数列）未观测。

---

## 8. 取整规则、运算顺序与反例

### 8.1 结论：全部 `ceil`（向上取整）

截图局足以排除其他三种：

| 算式 | 精确值 | UI | 排除 |
|---|---:|---:|---|
| `232863 × 0.4` | 93145.2 | **93146** | floor(93145)、round(93145) |
| `155242 × 0.4` | 62096.8 | **62097** | floor(62096) |
| `1370 × 1.05` | 1438.5 | **1439** | 银行家舍入（1438） |
| `830 × 0.1 × 7.5` | 622.5 | **623** | 银行家舍入（622） |
| `2615 × 0.05` | 130.75 | **131** | floor(130) |
| `830 × 3.15` | 2614.5 | **2615** | 银行家舍入（2614） |

注意 `93145.2→93146` 是唯一同时排除 floor 和 round 的反例；`1438.5→1439` 排除银行家舍入。30 局里共有 **169 个「加成明细」金额带小数**，如果改用 floor/round，会在大量局里与截图局同类行差 1。

### 8.2 运算顺序（两个歧义）

**(A) 明细基于「已取整的获得」还是「未取整的 base×factor」？**

采用 **V1：先 `earned = ceil(base×factor)`，再 `row = ceil(earned×pct)`**。证据：截图指挥官高账加成 = **2946**。

- V1：`ceil(830×1.65)=1370` → `ceil(1370×2.0)+ceil(1370×0.15)=2740+206=2946` ✅
- V2：`830×1.65=1369.5` → `ceil(1369.5×2.0)+ceil(1369.5×0.15)=2739+206=2945` ❌

V1 与 V2 在 30 局里有 22 处不同：Pobeda 的 **+800% 战舰经验**最多差 7（如 163710/170736/233734），指挥官 +215% 普遍差 1。**必须用 V1**，否则这些局的 UI 会差 1~7。

**(B) 「加成」= 逐行 ceil 后求和，还是「先加总百分比再 ceil」？**

采用 **逐行求和**（截图 872 = 830+42、1439 = 1370+69，面板各行金额必须能加出合计）。两种写法在 30 局里有 5 处差 1（1 处战舰经验、4 处指挥官），最大差 1；截图局两者同值，所以这条是【推断】（但逐行求和与截图「明细行相加=加成」的结构一致）。

### 8.3 反例清单（错误实现会得到什么）

| 错误写法 | 截图局结果 | 正确值 | 说明 |
|---|---:|---:|---|
| 经验系数用 `premium_exp_factor` 1.5 | 1245 | 1370 | 高账经验 |
| 明细基于未取整基数（V2） | 2945 | 2946 | 指挥官加成 |
| floor | 93145 | 93146 | 银币加成 |
| round | 93145 | 93146 | 银币加成 |
| 银行家舍入 | 1438 | 1439 | 战舰经验加成 |
| 先加总百分比再 ceil（某局） | 2978 | 2979 | 153435 战舰经验加成 |
| 银币基数漏加补偿 / 漏减惩罚 | 本批同值 | — | 全 0，无法验证 |

---

## 9. 边界情况（30 局里实际出现过的）

| 情况 | 局数 | 公式是否仍成立 | 备注 |
|---|---:|---|---|
| 无某类 mod（空 `mod`） | 银币 3、战舰经验 4、指挥官 1、全局 12 | ✅ | `加成=0`，只有 base 行 |
| 无某类 base（空 `base`） | 银币 30、精英 30、账号等级 30 | ✅ | 银币加成永远只有 mod 行 |
| 无支出（`spent=0`） | 5（事件战） | ✅ | `总共=战斗所得+加成` |
| 负净收益 | 4（无高账列） | ✅（不截断） | 最低 -61742；UI 是否截断未观测 |
| 胜局（经验含 ×1.5） | 17 | ✅ | `init[3]=exp`，不是 raw_exp |
| 每日首胜 `FIRST_WIN` | 6 | ✅ | base 行 +50%，进战舰/全局/指挥官，不进银币 |
| 事件战（PvE、7v7+bot） | 5 | ✅ | 无修理/弹药；模式 mod id 4284870576 同时给银币+10%、经验+100% |
| bot 玩家（负账号 id） | 289 条记录 | ✅ | exp/raw 规则同样成立 |
| `sse` 非空 | 0 | — | 【未观测】；公式把 sse 当第三类明细 |
| `deficit_list` 非空 | 0 | — | 【未观测】；推断是「未补给/用尽」而非金额 |
| 惩罚/补偿非零 | 0 | — | 【未观测】 |
| 涂装/信号旗/收益加成/金币支出非零 | 0 | — | 【未观测】；字段齐全，按 `ce[5/9/11]` 加 |
| `*_enabled=false` | 0 | — | 【未观测】 |
| `aogas_factor != 1` | 0 | — | 【未观测】；若 <1 可能整体缩收益 |
| 多 mod 明细 | 0 | — | 【未观测】；每个币种最多 1 条 mod |
| 精英加成（`subtotal[0]` 非空） | 0 | — | 【未观测】；现公式只取 5% |

---

## 10. 详细报告页数字复核（截图局）

`check_detailed.py` 对截图中的每个数字逐项断言，**88/88 PASS**（`detailed-check.json`）。下表「下标」均指 `playersPublicInfo[me]`（interactions 除外）。

### 10.1 顶部 6 艘受伤敌舰

| # | UI | 玩家 / 军团 | 下标/规则 |
|---:|---:|---|---|
| 1 | 37305 | 菲菲公主的五星骑士 / BHG | `interactions[7059126562]` 父字段伤害求和 |
| 2 | 29359 | 梵影刀锋 / RY | `interactions[7048401300]` |
| 3 | 28084 | 好人是我000 / 重庆舰队 | `interactions[7048570374]` |
| 4 | 26434 | 暗影-铁血 / BHG | `interactions[7050584406]` |
| 5 | 5745 | 无法用星星表达我的意思 / HXJD | `interactions[7060787274]` |
| 6 | 4761 | 无畏级企业号12 / AABBC | `interactions[7048258813]` |
| 合计 | 131688 | — | 6 舰求和 = `public[438]` |

- **伤害求和规则**：只加 interactions 的「父」伤害字段（下标 49–61、65–66、70–76、80、84–92、94），**不加** `_avia/_alt/_airsupport/_manual` 子项，**不加** 93 `damage_adbomb`（与 65 `damage_dbomb_airsupport` 等值），**不加** 95 `damage_shields`，**不加** 217–236 的飞机伤害字段。
- 30/30 局验证：这样求和 = `public[438]`（0 例外）。
- 若把所有 `damage_*` 都加：131688 → **138140**，受伤敌舰 6 → **7**（多算那艘只吃飞机伤害的敌舰 破山阙J）。

### 10.2 左列「造成的伤害」

| UI | 值 | 下标/规则 |
|---|---:|---|
| 造成的伤害 | 131688 | `public[438]` |
| 主炮组 | 53 / 91060 | `68+69+70` / `160+161+162` |
| 高爆弹(HE) | 53 / 91060 | `[70] hits_main_he` / `[162] damage_main_he` |
| 炮弹射击数 | 180 | `[37] shots_main_he` |
| 穿甲弹(AP) | 0 / 0 | `[68]` / `[160]` |
| 空袭 | 0 / 0 | `[98] hits_dbomb_airsupport` / `[203] damage_dbomb_airsupport` |
| 深水炸弹 | 0 / 0 | `[89] hits_dbomb` / `[183]+[184]` |
| 投掷的炸弹 | 0 | `[63] shots_dbomb` |
| 次要武器 | 0 / 0 | `[71..76]` / `[163..168]` |
| 次要 HE | 0 / 0 | `[73]` / `[165]` |
| 次要炮弹射击数 | 0 | `[38..43]` |
| 其它 | 40628 | `[438] - 主炮 - 副炮`（本局只剩火灾） |
| 火灾 | 10 / 40628 | `[87] hits_fire` / `[181] damage_fire` |
| 对飞机造成的伤害 | 3226 | `[434] damage_airdefense + [435] damage_planes_by_plane` |
| 对空防御 | 3226 | `[434]` |

### 10.3 中列

| UI | 值 | 下标/规则 |
|---|---:|---|
| 已摧毁战舰 | 0 | `[32] ships_killed` |
| 伤害的战舰 | 6 | interactions 父字段伤害 > 0 的敌人数（不是 7） |
| 击毁飞机 | 2 | `[292] planes_killed_by_ship + [293] planes_killed_by_plane` |
| 击毁飞机子行 | 2 | `[480]`/`[292]`/`[292]+[293]` 三者同值，【推断】，见下 |
| 在您侦察下造成的伤害 | 44563 | `[424] scouting_damage` |
| 潜在伤害 | 2921050 | `[428]+[429]+[430]+[431] = 2856250+0+64800+0` |
| 侦察航空中队数 | 3 | `[28] first_planes_spotted_by_ship`（**不是 226**） |
| 占领点数 | 0 / 60 | `[426] cp_capture_points / [432] team_captured_points` |
| 防御点数 | 8 / 79 | `[427] cp_dropped_points / [433] team_dropped_points` |
| 目标点数 | 0 | `sum([443..477])`（35 项 victory_points） |
| 开始时间 | 23:56 | `commonList[2]=1794844582` → UTC+8 |
| 战斗持续时间 | 756s=12:36 | `commonList[8]` |
| 战斗消耗时间 | 756s=12:36 | `[22] life_time_sec` |
| 航行距离 | 39.78 km | `[23] distance = 39.783`（**已是公里**） |

> **「击毁飞机 2」与子行 2**：
> - 总数必须用 `[292]+[293]`。本局 `by_plane=0`，所以只取 `[292]` 也等于 2；这是一个**假阳性**，若玩家用战斗机击落过飞机，只取 `[292]` 会少算。
> - 子行是「图标 + 2」。本局有三个候选字段同时等于 2：
>   - `[292] planes_killed_by_ship = 2`（按来源：舰船防空）；
>   - `[480] planes_killed_fighters = 2`（按机型：战斗机）；
>   - `[292]+[293] = 2`（合计复述）。
>   参照同列「瘫痪」子行（其唯一非零项是 `[287]` 防空炮模块，合计也=1），它既可能是「按模块类型」分解，也可能是「图标+合计」复述。**数据无法唯一判定**，标【推断】。实现时建议读全部候选，按 UI tooltip/多类型局再定。

### 10.4 右列「受到的伤害」

| UI | 值 | 下标/规则 |
|---|---:|---|
| 受到的伤害 | 132667 | 顶层类别求和（见下） |
| 火炮 | 66 / 131734 | HE(8/8759) + AP(58/122975) |
| 高爆弹(HE) | 8 / 8759 | `[106]+[109]` / `[208]+[223]`（本局 HE 全部来自副炮） |
| 穿甲弹(AP) | 58 / 122975 | `[104]+[107]` / `[206]+[221]` |
| 火箭 | 1 / 933 | `[129]` / `[238]` |
| 瘫痪 | 1 | `sum([284..288])` |
| 瘫痪子行 | 1 | `[287] received_module_breaks_air_defense`（唯一非零模块类型） |
| 损失飞机数 | 0 | `[490] planes_lost` |

- **「受到的伤害」总和规则**：只加**顶层类别**（主炮 AP/CS/HE、鱼雷、炸弹、鱼雷机炸弹、冲撞、副炮、火灾、进水、event、火箭、空袭深弹、导弹……），**不加** `_avia/_alt/_airsupport/_manual` 子项。本局唯一会重复计数的是 `[239] received_damage_rocket_avia = 933`（与 `[238]` 同值）：把所有 206–271 相加会得到 **133600**，比 UI 多 933。
- 「火炮」的 HE/AP 子行是**跨主/副炮按弹种归组**：本局 AP 58 全来自主炮，HE 8 全来自副炮（`received_hits_main_he=0`）。不要按「主炮 HE / 副炮 HE」去取。
- `[272] module_breaks = 39` 是**你打坏敌方模块**，与「瘫痪 1」（你被瘫痪）方向相反，别用错。

### 10.5 个人页战斗表现

| UI | 值 | 下标 |
|---|---:|---|
| 伤害 | 131688 | `[438]` |
| 协助摧毁 | 1 | `[547] RIBBON_ASSIST` |
| 使敌舰起火 | 10 | `[499] RIBBON_BURN` |
| 已发现 | 3 | `[512] RIBBON_DETECTED` |
| 命中 | 53 | `[493] RIBBON_MAIN_CALIBER` |
| 击落 | 2 | `[496] RIBBON_PLANE` |
| 防御 | 1 | `[502] RIBBON_BASE_DEFENSE` |
| 战斗所得 | 326009 / 2809 / 1028 | 高账列 `earned+bonus` / `ship_total` / `free` |

### 10.6 对 `detailed-report-numbers.md` 的误读/待修正点

1. **航行距离**：文档写「`distance` 39783.17 → 39.78 公里」。实际 dump 的 `playersPublicInfo[me][23] = 39.783`（**已经是公里**）；UI 39.78。39783.17 是 ×1000 的单位误读。
2. **击毁飞机**：文档写「击毁飞机 = `planes_killed_by_ship` 2」。总数应为 `[292]+[293]`；本局 `by_plane=0` 只是恰好相等。
3. **interactions 求和**：文档写「对敌伤害（interactions 的 damage_* 求和）」。直接对所有 `damage_*` 求和会得到 138140/7 艘；必须用父字段并排除飞机伤害/子项/adbomb/护盾。
4. **受到伤害**：三项相加（122975+8759+933）是对的，但文档没提醒「不要把 `_avia` 子项再加一遍」，否则 133600。
5. **瘫痪**：文档的「`received_module_breaks_*` 之和 = 1」是对的；需要补一句「不是 `module_breaks`(39)」。
6. **损失飞机**：`planes_lost`(490)=0 是对的；`ships_lost`(489)=1 是损失舰船。
7. **侦察航空中队数**：字段表第三列 226 是「有值条数」，不是下标；下标是 28。用 226 会读到 0。
8. **银币「战斗所得」**：文档第 175 行说「银币『战斗所得』= 高账后的获得 + 加成（未扣支出）」。这只对**个人页**成立（326009）；经济页的「战斗所得」行是 **155242/232863（=获得）**，「加成」是独立分组，`总共 = 战斗所得 + 加成 - 已花费`。两个页面同名不同义。
9. **队伍页「基础经验」**：文档结论（用 `exp` 而不是 `raw_exp`）是对的；这里补一句：该列是客户端所说的「基础经验（应用加成前）」，即**含胜利 ×1.5**、不含经济加成，所以 2142 = 1.5×1428。
10. **图标行**：文档只描述了图标，没有给出字段。中列图标行 2 同时等于 `[292]`、`[480]`、`[292]+[293]`（来源/机型/合计，【推断】）；右列图标行 1 同时等于 `[287]` 和 `sum([284..288])`（类型分解/合计，【推断】）。

---

## 11. 队伍成绩页经验口径

**结论：队伍页的经验列用 `playersPublicInfo[i][416] exp`，不是 `raw_exp`；差异就是胜利方 ×1.5（带服务器取整抖动）。**

- 截图局：敌方第一行 2142、`raw_exp` 1428，`1428×1.5=2142`；我方全败，`exp=raw`。
- 我用 dump 重排了双方各 12 行（按 exp 降序）的 `(exp, ships_killed, planes_killed_by_ship+planes_killed_by_plane)`，与 `team_full.png` **24/24 完全一致**（包括 830/774/…/267 与 2142/…/887、击杀、击落）。
- 918 条记录：败方 586/586 `exp==raw`；胜方 332/332 `exp≈1.5×raw`（差 -1/-0.5/0/+0.5，|差|≤1）。
- `FIRST_WIN` 不影响 `exp`：6 个首胜局的胜方仍是 1.5×raw；所以队伍页的差异**总是胜利加成**，不是每日首胜/经济加成。
- 注意：队伍页的「击落飞机」列 = `[292]+[293]`；「击杀」= `[32] ships_killed`。

---

## 12. 可直接写进 Rust / TS 的伪代码

### 12.1 常量

```rust
const PD_PREMIUM_TYPE: usize = 4;
const PD_INIT: usize = 7;
const PD_COMMON: usize = 8;
const PD_SUBTOTAL: usize = 9;

const CE_REPAIR_LIST: usize = 0;
const CE_REPAIR_CREDITS: usize = 1;
const CE_REPAIR_FACTOR: usize = 2;
const CE_LOAD_CREDITS: usize = 4;
const CE_CAMO_CREDITS: usize = 5;
const CE_SIGNALS_CREDITS: usize = 9;
const CE_BOOST_CREDITS: usize = 11;
const CE_DEFICIT_LIST: usize = 13;
const CE_FREE_EXP_FACTOR: usize = 21;
const CE_PREMIUM_CREDITS_FACTOR: usize = 22;
const CE_PREMIUM_EXP_FACTOR: usize = 23;
const CE_WOWS_PREMIUM_CREDITS_FACTOR: usize = 24;
const CE_WOWS_PREMIUM_EXP_FACTOR: usize = 25;

const SUB_ELITE: usize = 0;
const SUB_FREE: usize = 1;
const SUB_SHIP: usize = 2;
const SUB_CREDITS: usize = 3;
const SUB_CREW: usize = 4;
const SUB_ACC: usize = 5;
```

### 12.2 取整与列

```rust
fn ceil_i(x: f64) -> i64 { (x - 1e-9).ceil() as i64 }

#[derive(Clone, Copy, PartialEq)]
enum PremiumColumn { NoPremium, Actual }

/// 右列系数：premium_type=2 用 wows_*；=1 推断用 premium_*；=0 只有左列
fn premium_factors(ce: &[Value], premium_type: i64) -> (f64, f64) {
    match premium_type {
        2 => (ce[CE_WOWS_PREMIUM_CREDITS_FACTOR].as_f64().unwrap(),
              ce[CE_WOWS_PREMIUM_EXP_FACTOR].as_f64().unwrap()),
        1 => (ce[CE_PREMIUM_CREDITS_FACTOR].as_f64().unwrap(),
              ce[CE_PREMIUM_EXP_FACTOR].as_f64().unwrap()),
        _ => (1.0, 1.0),
    }
}
```

### 12.3 计算一列

```rust
struct Row { label: String, pct: f64, amount: i64 }
struct Column { earned: i64, rows: Vec<Row>, bonus: i64, pre_spend: i64 }

fn column(base: f64, factor: f64, rows: &[(String, f64)]) -> Column {
    let earned = ceil_i(base * factor);
    let mut out = Vec::new();
    let mut bonus = 0i64;
    for (label, pct) in rows {
        let amount = ceil_i(earned as f64 * pct);   // V1：基于已取整的 earned
        bonus += amount;
        out.push(Row { label: label.clone(), pct: *pct, amount });
    }
    Column { earned, rows: out, bonus, pre_spend: earned + bonus }
}

fn compute_economy(init: &[f64], ce: &[Value], subtotal: &[Subtotal], premium_type: i64) -> Economy {
    let credits_base = init[0] - init[1] + init[4];
    let exp_base     = init[3] - init[2];
    let (f_cred, f_exp) = premium_factors(ce, premium_type);

    let credits = column(credits_base, f_cred, &entries(&subtotal[SUB_CREDITS]));
    let ship    = column(exp_base,     f_exp,  &entries(&subtotal[SUB_SHIP]));
    let crew    = column(exp_base,     f_exp,  &entries(&subtotal[SUB_CREW]));

    let free_pct: f64 = entries(&subtotal[SUB_FREE]).iter().map(|(_, p)| *p).sum();
    let free = ceil_i(ship.earned as f64
                      * ce[CE_FREE_EXP_FACTOR].as_f64().unwrap()
                      * (1.0 + free_pct));

    let elite = ceil_i(crew.pre_spend as f64 * 0.05);

    let spent = ce[CE_REPAIR_CREDITS].as_i64().unwrap_or(0)
              + ce[CE_LOAD_CREDITS].as_i64().unwrap_or(0)
              + ce[CE_CAMO_CREDITS].as_i64().unwrap_or(0)
              + ce[CE_SIGNALS_CREDITS].as_i64().unwrap_or(0)
              + ce[CE_BOOST_CREDITS].as_i64().unwrap_or(0);

    Economy {
        credits_earned: credits.earned,          // UI 经济页「战斗所得 / 获得」
        credits_bonus: credits.bonus,            // UI「加成」
        credits_net: credits.pre_spend - spent,  // UI「总共」
        credits_personal: credits.pre_spend,     // 个人页「战斗所得」
        ship_earned: ship.earned,
        ship_bonus: ship.bonus,
        ship_total: ship.pre_spend,
        free_exp: free,
        crew_total: crew.pre_spend,
        elite_exp: elite,
        spent,
    }
}

/// subtotal[i] 的 mod/base/sse 展开成 (label, pct)。
/// - mod: label = `+{pct*100}% {币种}`（无名字）
/// - base: CLAN_SUPPLY_BONUS → "军团奖励"，FIRST_WIN → "每日获胜奖励"，其他用原名
/// - sse: 本批为空，按同构处理
fn entries(s: &Subtotal) -> Vec<(String, f64)> { /* ... */ }
```

### 12.4 个人页与队伍页

```rust
// 个人页摘要：premium_type=2 时就是右列（本批 30/30）
// 实际实现里对每局算两列：no_prem 与 actual（actual 的系数见 premium_factors）
let summary = match premium_type {
    2 => actual,          // 326009 / 2809 / 1028（本批全部走这里）
    1 => actual,          // 推断：用 premium_* 系数（本批未观测）
    _ => no_prem,
};

// 队伍页：直接用 exp，不要 raw_exp
fn team_page_exp(player: &Player) -> f64 { player.exp }  // playersPublicInfo[i][416]
```

### 12.5 TS 版核心

```ts
const ceil = (x: number) => Math.ceil(x - 1e-9);

function column(base: number, factor: number, rows: {label: string; pct: number}[]) {
  const earned = ceil(base * factor);
  const out = rows.map(r => ({...r, amount: ceil(earned * r.pct)}));
  const bonus = out.reduce((s, r) => s + r.amount, 0);
  return { earned, rows: out, bonus, preSpend: earned + bonus };
}

function computeEconomy(init: number[], ce: any[], se: any[], premiumType: number) {
  const creditsBase = init[0] - init[1] + init[4];
  const expBase = init[3] - init[2];
  const [fCred, fExp] = premiumType === 2
    ? [ce[24], ce[25]]
    : premiumType === 1 ? [ce[22], ce[23]] : [1, 1];

  const credits = column(creditsBase, fCred, entries(se[3]));
  const ship = column(expBase, fExp, entries(se[2]));
  const crew = column(expBase, fExp, entries(se[4]));
  const freePct = entries(se[1]).reduce((s, r) => s + r.pct, 0);
  const free = ceil(ship.earned * ce[21] * (1 + freePct));
  const elite = ceil(crew.preSpend * 0.05);

  const spent = ce[1] + ce[4] + ce[5] + ce[9] + ce[11];
  return {
    credits: {...credits, net: credits.preSpend - spent},
    ship, free, crew, elite, spent,
  };
}
```

---

## 13. 30 局统计总表

（完整列见 `per-battle.csv`；这里给关键结果。「净」= 银币总共；经验是战舰经验总计；全局/指挥官/精英为 无高账/高账 两列。）

| # | 回放 | 胜负 | 首胜 | 事件 | 银币基础 | 支出 | 无高账净 | 高账净 | 无高账经验 | 高账经验 | 全局 无/高 | 指挥官 无/高 | 精英 无/高 |
|---:|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|---|
| 1 | 20261114_210104 | 胜 |  | 是 | 288975 | 0 | 317873 | 476810 | 3799 | 6269 | 453/747 | 3890/6418 | 195/321 |
| 2 | 20261114_211732 | 胜 |  | 是 | 257372 | 0 | 283110 | 424664 | 3602 | 5943 | 429/708 | 3688/6085 | 185/305 |
| 3 | 20261114_212540 | 胜 |  | 是 | 132902 | 0 | 146193 | 219289 | 2292 | 3783 | 273/451 | 2346/3873 | 118/194 |
| 4 | 20261114_213401 | 胜 |  | 是 | 271634 | 0 | 298798 | 448197 | 3486 | 5752 | 415/685 | 3569/5889 | 179/295 |
| 5 | 20261114_214919 | 胜 |  | 是 | 380023 | 0 | 418026 | 627039 | 4839 | 7985 | 576/951 | 4954/8175 | 248/409 |
| 6 | 20261114_220245 | 负 |  |  | 183243 | 195400 | 24492 | 134438 | 2009 | 3315 | 735/1213 | 3087/5094 | 155/255 |
| 7 | 20261114_221701 | 负 |  |  | 148504 | 169500 | 8705 | 97808 | 1630 | 2690 | 597/984 | 2505/4133 | 126/207 |
| 8 | 20261114_222821 | 胜 | 是 |  | 139440 | 142260 | 52956 | 150564 | 1828 | 3017 | 590/973 | 1946/3211 | 98/161 |
| 9 | 20261114_224449 | 胜 | 是 |  | 106475 | 154500 | -26730 | 37156 | 2946 | 4861 | 924/1525 | 4217/6957 | 211/348 |
| 10 | 20261114_225628 | 胜 |  |  | 179408 | 195200 | 20090 | 127735 | 3256 | 5374 | 1191/1966 | 5003/8257 | 251/413 |
| 11 | 20261114_231429 | 胜 | 是 |  | 141587 | 183812 | -42225 | 28569 | 2163 | 3569 | 1116/1842 | 5093/8403 | 255/421 |
| 12 | 20261114_232741 | 负 |  |  | 146861 | 208603 | -61742 | 11689 | 887 | 1463 | 633/1045 | 2659/4388 | 133/220 |
| 13 | 20261114_234348 | 负 |  |  | 262829 | 237291 | 25538 | 156953 | 1561 | 2575 | 1115/1839 | 4681/7724 | 235/387 |
| 14 | 20261115_155113 | 胜 | 是 |  | 204037 | 194100 | 91552 | 234379 | 4667 | 7701 | 1464/2416 | 6680/11023 | 334/552 |
| 15 | 20261115_161135 | 负 |  |  | 129468 | 163500 | 17756 | 108383 | 1579 | 2606 | 578/954 | 2426/4004 | 122/201 |
| 16 | 20261115_162718 | 胜 |  |  | 205639 | 213300 | 74595 | 218543 | 3606 | 5952 | 1320/2178 | 5541/9145 | 278/458 |
| 17 | 20261116_153435 | 胜 | 是 |  | 102628 | 24283 | 98871 | 160448 | 2969 | 4900 | 233/385 | 3085/5092 | 155/255 |
| 18 | 20261116_155042 | 胜 |  |  | 56142 | 23382 | 43989 | 77674 | 6326 | 10444 | 105/174 | 2202/3636 | 111/182 |
| 19 | 20261116_160823 | 负 |  |  | 58629 | 66763 | 3592 | 38770 | 5150 | 8498 | 86/141 | 1793/2958 | 90/148 |
| 20 | 20261116_162428 | 胜 | 是 |  | 78139 | 69696 | 24071 | 70955 | 10620 | 17525 | 223/367 | 4059/6699 | 203/335 |
| 21 | 20261116_163710 | 胜 |  |  | 143826 | 77876 | 94716 | 181011 | 13729 | 22662 | 228/376 | 4779/7888 | 239/395 |
| 22 | 20261116_165428 | 负 |  |  | 74572 | 71350 | 18137 | 62880 | 4516 | 7458 | 75/124 | 1572/2596 | 79/130 |
| 23 | 20261116_170736 | 胜 |  |  | 104375 | 71856 | 53394 | 116020 | 10806 | 17838 | 180/296 | 3762/6209 | 189/311 |
| 24 | 20261116_224401 | 胜 |  |  | 119858 | 73216 | 70614 | 142529 | 11811 | 19494 | 196/324 | 4111/6786 | 206/340 |
| 25 | 20261116_225954 | 负 |  |  | 109646 | 70096 | 61480 | 127267 | 7059 | 11648 | 117/194 | 2457/4055 | 123/203 |
| 26 | 20261116_231227 | 负 |  |  | 152816 | 70656 | 112724 | 204413 | 9630 | 15892 | 160/264 | 3352/5532 | 168/277 |
| 27 | 20261116_232739 | 负 |  |  | 81915 | 69402 | 28896 | 78046 | 5711 | 9431 | 95/157 | 1988/3283 | 100/165 |
| 28 | 20261116_233734 | 负 |  |  | 78817 | 67903 | 26678 | 73969 | 5222 | 8625 | 87/143 | 1818/3002 | 91/151 |
| 29 | 20261116_234927 | 负 |  |  | 73992 | 150900 | -47311 | 4484 | 1038 | 1712 | 380/627 | 1594/2631 | 80/132 |
| 30 | 20261116_235536 | 负 |  |  | 155242 | 181500 | 35839 | 144509 | 1702 | 2809 | 623/1028 | 2615/4316 | 131/216 |

校验汇总：

- 截图局 36/36 项对照精确匹配（误差 0）。
- 30/30 局 `internal_check_ok`（加成=各行之和、总共=获得+加成−支出）。
- 30/30 局 `exp[3] == playersPublicInfo[me][416]`。
- 918 条玩家：败方 `exp==raw` 586/586；胜方 `|exp−1.5raw|≤1` 332/332。

---

## 14. 未观测项与风险（实现前必读）

1. **`premium_type` 0/1**：本批全是 2。右列标题/系数随类型变化的映射（`IDS_WITH_PREM` vs `IDS_WITH_PREM_WOWS`）是【推断】；type=0 是否只有一列【未观测】。
2. **胜局的「胜利加成」行**：`init[3]` 已含 ×1.5 是【数据可证】；UI 是否把它拆成「获得(raw) + 胜利加成(+50%)」两行【未观测】。数值基数不变（用 `init[3]`）。
3. **惩罚/补偿**：`init[1]/[2]/[4]` 全 0。公式采用「先减惩罚、后加补偿」是【推断】；`init[0]` 是否已净值未知。
4. **`sse` 非空、多 mod 行**：未观测。公式把 sse 当第三类明细；多 mod 的排序按「mod→base→sse、同类保持数组顺序」【推断】。
5. **涂装/信号旗/收益加成/金币支出、`deficit_list`、`*_enabled=false`、`aogas_factor<1`**：未观测；字段已接入支出求和，但 UI 行的显示/隐藏规则未验证。
6. **修理原价**：只能 `ce[1]/ce[2]` 反推；回放不存原价，UI 也不显示原价（只显示折后 + 折扣%）。
7. **负净收益**：公式不截断；UI 是否截断/红字/记 deficit 未观测。
8. **全局经验的运算顺序**：`ceil(earned × fef × (1+pct))` 与 `ceil(base × factor × fef × (1+pct))` 在截图局同值；按 V1 统一。
9. **「击毁飞机」子行**：`[480]`（机型）/ `[292]`（来源）/ `[292]+[293]`（合计复述）本局同值 2，无法唯一判定；标【推断】（「瘫痪 1」子行同理：`[287]` 与 `sum([284..288])` 同值）。
10. **精确复现浮点**：所有 `ceil` 都建议 `ceil(x - 1e-9)` 防二进制误差（例如 `68.49999999999999`）。

---

## 附录 A：字段下标速查

`privateDataList`：

| 下标 | 字段 |
|---:|---|
| 4 | `premium_type` |
| 7 | `init_economics` |
| 8 | `common_economics` |
| 9 | `subtotal_economics` |

`common_economics`：0 修理明细、1 修理折后、2 修理系数、3 弹药明细、4 弹药支出、5/6 涂装银/金、7 涂装明细、8 信号旗明细、9 信号旗支出、10 收益加成明细、11/12 收益加成银/金、13 deficit、14–20 开关、21 全局系数、22/23 WG 高账系数、24/25 WoWS 高账系数、26–29 applied、30 aogas_factor、31 aogas_online。

`subtotal_economics`：0 精英、1 全局、2 战舰经验、3 银币、4 指挥官、5 账号等级。

`playersPublicInfo`（本报告用到的）：6 队伍、7 船 id、15/20/21 血量/存活、22 存活时间、23 距离(km)、32 击杀、35–43 射击数、63 深弹发射、68–76 命中、87/88 火灾/进水次数、89 深弹命中、104–129 受击命中、160–168 伤害、181/182 火灾/进水伤害、183/184 深弹伤害、203 空袭深弹伤害、206–271 受击伤害、272 模块损坏、284–288 被瘫痪模块、292/293 击落飞机（按来源）、415/416 raw_exp/exp、417 interactions、424 侦察伤害、426/427 占领/打断、428–431 潜在伤害、432/433 队伍占领/防御、434/435 对飞机伤害、438 总伤害、480 击落战斗机、489/490 损失舰船/飞机、493–549 勋带。

`commonList`：2 开始时间、3 胜方队伍、8 实际时长。

## 附录 B：复现

```powershell
$py='C:\Users\xyg\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\python.exe'
& $py D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\analyze_economy.py   # per-battle.csv + formulas.json
& $py D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\check_detailed.py    # detailed-check.json
```

产物：

- `per-battle.csv`：30 行，含基础值、加成比例、支出明细、两列最终值、公式值、误差列、原始 `privateDataList[7..9]` 关键字段（JSON 列）。
- `formulas.json`：常量、公式、截图局 36 项校验、队伍页 24 行校验、918 条 exp/raw 统计、30 局校验向量。
- `check_detailed.py` / `detailed-check.json`：详细报告/个人页/队伍页逐数字断言（88/88 PASS）。
- `analyze_economy.py`：本报告所有经济数字的生成器。
