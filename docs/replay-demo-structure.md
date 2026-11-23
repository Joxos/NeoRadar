# 战舰世界回放（demo）结构全解

> 适用版本：World of Warships 15.10.0.13533442（CN 客户端）
> 样本：`D:\Games\World_of_Warships_CN360\replays` 下全部 30 个有效 `.wowsreplay`（另有 1 个 0 字节的 `temp.wowsreplay`）
> 字段名来源：社区维护的 wows-constants 15.10 数据（build 13533378），逐字段在 30 局、1392 条玩家记录上做了类型和取值校验
> 分析方法：`wows_replays` 解密容器，提取包流中的 `0x22` 结算包；再用 15.10 常量表把数组下标翻译成字段名

## 0. 先说结论

1. **游戏内的结算界面确实就是四个标签**：`个人成绩`、`队伍成绩`、`详细报告`、`银币与经验`。这四个词在客户端本地化里的 key 分别是 `IDS_BATTLE_STATS_PERSONAL_REPORT`、`IDS_BATTLE_STATS_TEAM_REPORT`、`IDS_BATTLE_STATS_DETAILED_REPORT`、`IDS_BATTLE_STATS_CREDITS_AND_EXP`，已从 `bin\13533442\res\texts\zh_cn\LC_MESSAGES\global.mo` 里核对过。
2. **但 demo 里的结算数据不是按这四个标签存的**。一个 demo 是整场战斗的录像；结算数据只是包流末尾的一个 `0x22` 包，里面是一个 JSON，按“公共 / 私有 / 交互”三块组织。四个标签是从这些数据里各自取一部分渲染出来的**视图**，不是四个独立的数据块。
3. **demo 远不止结算**。除了结算 JSON，它还有 28 个键的回放元数据、约 17.7 万个战斗包（位置、实体属性/方法、相机、地图、聊天等）、预编队信息、PvE 建筑、剧情任务、活动进度、排位/军团/行为标记等。结算 JSON 只占解压后包流的约 1.8%。
4. **规模**：`playersPublicInfo` 每人 **550 个字段**，`commonList` 18 个，`privateDataList` 56 个，`interactions` 每个敌人 238 个字段。本批样本里 550 个公共字段只有 339 个真正有值，其余是给其他模式/武器/活动预留的。
5. **一处需要注意的偏移**：15.10 里 `playersPublicInfo[24]`（`capture_points`）和 `[25]`（`dropped_capture_points`）在这 30 局里恒为 0；真正有值的是 `[426]`（`cp_capture_points`）和 `[427]`（`cp_dropped_points`）。结算页已改为读 426/427（旧代码读 24/25 时占领/防御分会一直是 0）。

## 1. 这批 demo 的构成

| 类别 | 局数 | 人数结构 | 说明 |
| --- | ---: | --- | --- |
| 随机战 | 13 | 12 局 24 人 + 1 局 18 人，0 bot | `game_mode=7`，`domination_3point/4point`、`armsrace` 等 |
| 活动 PvE（Bermuda 等） | 17 | 每局 7 名真人 + 35–70 个 bot | `game_mode=14/15`，bot 名字是 `IDS_BER_BOT_*` 这类本地化 key |
| **合计** | **30** | **1392 条玩家记录**（425 真人 + 967 bot） | 单局 18–77 条记录 |

- 30 个文件都成功解出结算 JSON，结构完全一致：8 个顶层键、`playersPublicInfo` 每条都是 550 项、`privateDataList` 56 项、`commonList` 18 项。
- `temp.wowsreplay` 是 0 字节，客户端正在写或已中止，不是有效 demo。

全部 30 局（文件名做了截断，完整名见同目录）：

| # | 文件 | 日期 | 地图 | 人数（真人+bot） | 结果 | 时长(s) |
| ---: | --- | --- | --- | --- | :---: | ---: |
| 1 | `20261114_185017_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 18:50:17 | e15_Bermuda_Triangle_2 | 69（7+62） | 胜 | 584 |
| 2 | `20261114_185450_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 18:54:50 | e15_Bermuda_Triangle_2 | 67（7+60） | 胜 | 609 |
| 3 | `20261114_190834_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 19:08:34 | e15_Bermuda_Triangle_2 | 69（7+62） | 胜 | 556 |
| 4 | `20261114_192148_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 19:21:48 | e15_Bermuda_Triangle_2 | 73（7+66） | 胜 | 502 |
| 5 | `20261114_193158_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 19:31:58 | e15_Bermuda_Triangle_2 | 59（7+52） | 胜 | 675 |
| 6 | `20261114_194532_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 19:45:32 | e15_Bermuda_Triangle_2 | 62（7+55） | 胜 | 403 |
| 7 | `20261114_195332_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 19:53:32 | e15_Bermuda_Triangle_2 | 67（7+60） | 胜 | 386 |
| 8 | `20261114_200113_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 20:01:13 | e15_Bermuda_Triangle_2 | 62（7+55） | 胜 | 474 |
| 9 | `20261114_201132_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 20:11:32 | e15_Bermuda_Triangle_2 | 42（7+35） | 负 | 603 |
| 10 | `20261114_202616_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 20:26:16 | e15_Bermuda_Triangle_2 | 58（7+51） | 胜 | 532 |
| 11 | `20261114_203822_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 20:38:22 | e15_Bermuda_Triangle_2 | 68（7+61） | 胜 | 475 |
| 12 | `20261114_204844_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 20:48:44 | e15_Bermuda_Triangle_2 | 66（7+59） | 胜 | 491 |
| 13 | `20261114_210104_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 21:01:04 | e15_Bermuda_Triangle_2 | 73（7+66） | 胜 | 508 |
| 14 | `20261114_211732_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 21:17:32 | e15_Bermuda_Triangle_2 | 65（7+58） | 胜 | 395 |
| 15 | `20261114_212540_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 21:25:40 | e15_Bermuda_Triangle_2 | 65（7+58） | 胜 | 467 |
| 16 | `20261114_213401_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 21:34:01 | e15_Bermuda_Triangle_2 | 44（7+37） | 胜 | 632 |
| 17 | `20261114_214919_PXSC999-Siegfried-1510_e15_Ber…` | 14.11.2026 21:49:19 | e15_Bermuda_Triangle_2 | 77（7+70） | 胜 | 570 |
| 18 | `20261114_220245_PASB017-Montana-1945_18_NE_ice…` | 14.11.2026 22:02:45 | 18_NE_ice_islands | 24（24+0） | 负 | 704 |
| 19 | `20261114_221701_PASB017-Montana-1945_20_NE_two…` | 14.11.2026 22:17:01 | 20_NE_two_brothers | 24（24+0） | 负 | 568 |
| 20 | `20261114_222821_PGSC110-Hindenburg_47_Sleeping…` | 14.11.2026 22:28:21 | 47_Sleeping_Giant | 24（24+0） | 胜 | 862 |
| 21 | `20261114_224449_PASB017-Montana-1945_53_Shores…` | 14.11.2026 22:44:49 | 53_Shoreside | 24（24+0） | 胜 | 1145 |
| 22 | `20261114_225628_PASB017-Montana-1945_23_Shards` | 14.11.2026 22:56:28 | 23_Shards | 24（24+0） | 胜 | 978 |
| 23 | `20261114_231429_PASA020-Essex_44_Path_warrior` | 14.11.2026 23:14:29 | 44_Path_warrior | 24（24+0） | 胜 | 698 |
| 24 | `20261114_232741_PASA020-Essex_28_naval_mission` | 14.11.2026 23:27:41 | 28_naval_mission | 24（24+0） | 负 | 868 |
| 25 | `20261114_234348_PASA020-Essex_56_AngelWings` | 14.11.2026 23:43:48 | 56_AngelWings | 24（24+0） | 负 | 1200 |
| 26 | `20261115_155113_PBSB110-Conqueror_47_Sleeping_…` | 15.11.2026 15:51:13 | 47_Sleeping_Giant | 24（24+0） | 胜 | 795 |
| 27 | `20261115_161135_PBSB110-Conqueror_35_NE_north_…` | 15.11.2026 16:11:35 | 35_NE_north_winter | 24（24+0） | 负 | 798 |
| 28 | `20261115_162718_PBSB110-Conqueror_50_Gold_harb…` | 15.11.2026 16:27:18 | 50_Gold_harbor | 24（24+0） | 胜 | 926 |
| 29 | `20261116_153435_PRSA106-Serov_17_NA_fault_line` | 16.11.2026 15:34:35 | 17_NA_fault_line | 18（18+0） | 胜 | 707 |
| 30 | `20261116_155042_PRSA106-Serov_20_NE_two_brothe…` | 16.11.2026 15:50:42 | 20_NE_two_brothers | 24（24+0） | 胜 | 886 |

## 2. demo 文件本身的结构

### 2.1 容器布局

以 `20261115_162718_PBSB110-Conqueror_50_Gold_harbor.wowsreplay` 为例（文件 2,632,047 字节）：

| 偏移 | 长度 | 内容 | 本例的值 |
| ---: | ---: | --- | --- |
| 0x00 | 4 | magic | `12 32 34 11`（小端 `0x11343212`） |
| 0x04 | 4 | 块数量 `block_count`（含 meta，附加块是 `block_count-1` 个） | 3 |
| 0x08 | 4 | 元数据长度 `meta_len` | 3064 |
| 0x0C | `meta_len` | 元数据 JSON（UTF-8） | 28 个键，见 2.4 |
| … | 4+0 | 附加块 0 | 长度 0，空块 |
| … | 4+27 | 附加块 1 | `7064438076.4485910451809499`（`accountDBID.arenaUniqueID`） |
| … | 4 | 解压后包流长度 | 7,907,779 |
| … | 4 | 压缩后包流长度 | 2,628,928 |
| … | 2,628,928 | Blowfish 加密 + zlib 压缩的包流 | 解压后即战斗包流 |

也就是说：**头部是明文 JSON，后面的战斗数据是“先 zlib 压缩、再 Blowfish-CBC 式加密”的包流**。Blowfish key 是客户端固定常量（`wows_replays` 里写死的那 16 字节），解密时每个 8 字节块先解密、再与前一个明文块异或。

### 2.2 包流

解压后是一串包，每个包 12 字节头 + 负载：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `size` | u32 | 负载长度 |
| `type` | u32 | 包类型 |
| `clock` | f32 | 录像时钟（秒），从载入战斗前开始计时 |
| payload | `size` 字节 | 包体 |

同一局共 **176,989 个包、7,907,779 字节**。按数量排前几类：

| 类型 | 次数 | 字节数 | 说明 |
| --- | ---: | ---: | --- |
| `0x07` | 49718 | 726027 | EntityProperty（实体属性变化） |
| `0x08` | 40435 | 1931007 | EntityMethod（开火/命中/击杀/聊天等事件） |
| `0x0a` | 24906 | 1120770 | Position（位置） |
| `0x2c` | 14271 | 456672 | PlayerOrientation（朝向） |
| `0x23` | 11752 | 181815 | NestedProperty（嵌套属性） |
| `0x18` | 9366 | 487032 | 未映射 |
| `0x25` | 9366 | 561960 | Camera（相机） |
| `0x1d` | 9338 | 37352 | 未映射 |
| `0x0e` | 6887 | 55096 | 未映射 |
| `0x2a` | 420 | 13440 | 未映射 |
| `0x32` | 221 | 1768 | CruiseState（巡航状态） |
| `0x05` | 99 | 65479 | EntityCreate（创建实体） |
| `0x2f` | 92 | 92 | CameraFreeLook |
| `0x04` | 87 | 348 | EntityLeave |
| `0x28` | 7 | — | Map（地图） |
| `0x22` | 1 | 144285 | BattleResults（结算 JSON） |
| `0xffffffff` | 1 | 16 | 哨兵/结束包 |

- `0x22` 就是**结算包**：第 176,988 个包，`size=144,285`，`clock≈981.3s`；它后面还有一个 `0xffffffff` 的 16 字节哨兵包。
- 结算包体不是纯 JSON：前面有一小段二进制，后面是带空格缩进的 JSON（原始约 143,720 字节；压成紧凑 JSON 约 99,004 字节）。`wows_replays` 的常规做法是从包体里找 `"playersPublicInfo"`，再向前找 `{`、向后配平括号，把整个对象抠出来。
- 其余包才是“录像本体”：舰船位置（`0x0a`）、实体属性/方法（`0x07`/`0x08`）、朝向（`0x2c`）、嵌套属性（`0x23`）、相机/地图等。战斗中的伤害事件、消耗品、聊天、命中判定都在这些包里，所以 demo 可以完整回放整场战斗，而不只是看结算。

### 2.3 包流里还有什么

- 所有舰船的逐帧位置/朝向（`0x0a`/`0x2c`），可还原航迹。
- 实体属性变化（`0x07`）：血量、模块状态、着火/进水、烟雾、雷达等。
- 实体方法调用（`0x08`）：开火、命中、击杀、消耗品、聊天等事件。
- 地图/相机/视角包（`0x28`/`0x25` 等）。
- 开局创建玩家/实体（`0x00`/`0x01`/`0x05`）。

这也是为什么 demo 只有 2–3 MB，解压后却有 8 MB：它记录的是整场战斗的事件流，不是视频。

### 2.4 元数据 JSON（28 个键）

| 键 | 本例值 | 说明 |
| --- | --- | --- |
| `battleDuration` | 1200 | 模式上限秒数（本例 1200） |
| `battleItemTrees` | {} | 战斗通行证/物品树，空 |
| `clientVersionFromExe` | "15,10,0,13533442" | 客户端版本（exe） |
| `clientVersionFromXml` | "15,10,0,13533442" | 客户端版本（xml） |
| `dateTime` | "15.11.2026 16:27:18" | 战斗开始本地时间 |
| `disabledShipClasses` | [] | 禁用的舰种，空 |
| `duration` | 1200 | 同 battleDuration |
| `eventType` | "" | 活动类型（随机战为空） |
| `filtersByShipConfigName` | {} | 分房过滤，空 |
| `gameMode` | 7 | 模式 id |
| `gameType` | "RandomBattle" | GameType（RandomBattle/EventBattle） |
| `gameTypeGameParamId` | 0 | 活动参数 id |
| `mapBorder` | null | 地图边界，null |
| `mapDisplayName` | "50_Gold_harbor" | 地图显示名 |
| `mapId` | 30 | 地图 id |
| `mapName` | "spaces/50_Gold_harbor" | 地图资源路径 |
| `matchGroup` | "pvp" | 匹配组（event/pvp） |
| `name` | "12x12" | 分房名（如 12x12、7x7） |
| `playerID` | 0 | 恒 0 的占位值 |
| `playerName` | "用户_43255140057" | 录制者名字 |
| `playerVehicle` | "PBSB110-Conqueror" | 录制者舰船（客户端 key） |
| `playersPerTeam` | 12 | 每队人数上限 |
| `scenario` | "domination_4point" | 场景/脚本名 |
| `scenarioConfigId` | 332 | 场景配置 id |
| `scenarioUiCategoryId` | 0 | 场景 UI 分类 |
| `teamsCount` | 2 | 队伍数 |
| `vehicles` | [{"id": 1029121, "name": "醉美不过", "relation": 1, "s… | 开局名单（relation 0=自己/1=队友/2=敌方） |
| `weatherParams` | {"0": ["PCOW005_Evening"], "1": ["PCOW003_Cloudy"]… | 天气预设 |

几个容易误读的点：

- `duration` / `battleDuration` 是**模式上限**（本例 1200 秒），不是实际时长；实际时长在结算的 `commonList[8]`（本例 926 秒）。
- `playerID` 在这 30 局里恒为 0，是占位值，不要拿它索引 `vehicles`。
- `vehicles` 是开局名单：随机战列双方（本批 18 或 24 项），活动 PvE 只列本队 7 项；`relation` 0=自己，1=队友，2=敌方。自己不一定在数组第 0 位。
- `clientVersionFromExe` / `clientVersionFromXml` 是 `15,10,0,13533442`，和 `bin\13533442` 目录一致；版本变化时结算数组长度和下标会变。

## 3. 结算 JSON 的结构

### 3.1 顶层 8 个键

| 键 | 类型 | 含义 |
| --- | --- | --- |
| `accountDBID` | int | 录制者（本机玩家）账号 id |
| `arenaUniqueID` | int | 对局唯一 id，与 `commonList[0]` 相同 |
| `keepUntilTime` | float | 结算结果保留到的时间戳；实测 = 开局 + 实际时长 + 约 1810 秒（战斗结束后 30 分钟） |
| `commonList` | array[18] | 整局公共结果（胜负、时长、地图、模式、剧情任务等） |
| `playersPublicInfo` | object | 账号 id → 550 项数组，所有玩家可见的战绩 |
| `privateDataList` | array[56] | 只属于录制者的私有结果（经济、排位、活动、行为标记等） |
| `preBattlesInfo` | object | 预编队/组队信息，按队伍分组 |
| `buildings` | object | PvE 场景建筑，按建筑 id 索引 |

**关键点**：`playersPublicInfo` 是“所有人看所有人”的数据；`privateDataList` 只有录制者一份。所以队伍成绩、详细报告里“别人的部分”只能来自公共字段，经济/排位/活动只有自己。

### 3.2 `commonList`（18 项）

| 索引 | 字段 | 本例（Gold harbor） | 说明 |
| ---: | --- | --- | --- |
| 0 | `arena_id` | 4485910451809499 | 对局唯一 id，与顶层 arenaUniqueID 相同 |
| 1 | `cluster_id` | 4093 | 服务器集群 id |
| 2 | `start_dt` | 1794731285 | 开局 Unix 时间戳（秒） |
| 3 | `winner_team_id` | 1 | 胜方队伍：0/1 |
| 4 | `win_type_id` | 13 | 胜负判定原因 id（FINISH_REASONS） |
| 5 | `team_build_type_id` | 0 | 分房/队伍构成类型 |
| 6 | `clan_season_type` | "regular" | 军团战赛季类型（随机战里也是 "regular"） |
| 7 | `clan_season_id` | 35 | 军团战赛季 id |
| 8 | `duration_sec` | 926 | 实际战斗时长（秒） |
| 9 | `map_type_id` | 30 | 地图 id |
| 10 | `scenario_name` | "domination_4point" | 场景/脚本名 |
| 11 | `survey_id` | 0 | 问卷 id |
| 12 | `game_mode` | 7 | 游戏模式 id（7=随机，14/15=活动） |
| 13 | `sse_info` | "" | 服务器脚本事件信息，本批为空 |
| 14 | `battle_logic_info` | {} | 剧情/活动任务：drop + tasks |
| 15 | `weather_preset_id` | 0 | 天气预设 id |
| 16 | `pve_operation_id` | 0 | PvE 行动 id，本批为 0 |
| 17 | `event_operation_id` | 0 | 活动 id，本批 17 局非 0 |

- `winner_team_id`：0/1，对应 `playersPublicInfo[*][6]` 的 `team_id`。
- `duration_sec`：实际战斗时长（秒）。
- `game_mode`：7=随机战，14/15=活动模式（本批）。
- `battle_logic_info`：剧情/活动任务，`drop` 记录双方掉落点，`tasks` 是任务列表（id、目标值、当前值、状态、开始/结束时间）。随机战里通常为空。
- `event_operation_id`：活动 id；本批 17 局非 0。
- `sse_info`、`pve_operation_id`、`survey_id` 在本批里都是空/0。

### 3.3 `playersPublicInfo`（每人 550 项）

- 键是账号 id 的字符串；bot 是负 id（如 `-13690342`），名字是 `IDS_BER_BOT_23` 这类本地化 key。
- 每个值的数组长度固定 550；本批 1392 条记录全部是 550，没有长短不一。
- 数值类型有 int/float 混用：`life_time_sec` 可能是 int 或 float；bot 的 `is_hidden` 是 int 1，真人是 bool；不少武器字段对 bot 是 `null`。解析时要按“缺省 0/False”处理。
- 本批 550 个字段里 **339 个有值、211 个恒为默认值**。恒 0 的多数是其他模式/武器/活动的预留位（AP 副炮、深弹 alt、水雷、光子鱼雷、酸液、压制勋带等）。

字段按区段分组如下（`有值` 是该字段在 1392 条记录里非默认值的条数）：

#### 0–34 身份、账号与基础战绩

账号/名字/军团/队伍/船 id、血量、存活、存活时间、距离、击杀、预编队等。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 0 | `account_db_id` | 1392 |
| 1 | `name` | 1392 |
| 2 | `clan_id` | 358 |
| 3 | `clan_tag` | 358 |
| 4 | `clan_color` | 357 |
| 5 | `clan_league` | 1392 |
| 6 | `team_id` | 1108 |
| 7 | `vehicle_type_id` | 1392 |
| 8 | `prebattle_id` | 12 |
| 9 | `home_realm` | 425 |
| 10 | `achievements` | 71 |
| 11 | `rank_battles_season_id` | 0 |
| 12 | `rank_info_dump` | 69 |
| 13 | `prebattle_sign` | 1380 |
| 14 | `initial_prebattle_id` | 13 |
| 15 | `max_health` | 1392 |
| 16 | `is_hidden` | 967 |
| 17 | `playerMode` | 967 |
| 18 | `isMercenary` | 0 |
| 19 | `brawl_rating_data` | 0 |
| 20 | `remained_hp` | 430 |
| 21 | `is_alive` | 430 |
| 22 | `life_time_sec` | 1392 |
| 23 | `distance` | 1392 |
| 24 | `capture_points` | 0 |
| 25 | `dropped_capture_points` | 0 |
| 26 | `first_ships_spotted_by_ship` | 306 |
| 27 | `first_ships_spotted_by_plane` | 27 |
| 28 | `first_planes_spotted_by_ship` | 226 |
| 29 | `first_planes_spotted_by_plane` | 30 |
| 30 | `first_plane_items_spotted_by_ship` | 226 |
| 31 | `first_plane_items_spotted_by_plane` | 30 |
| 32 | `ships_killed` | 295 |
| 33 | `team_ships_killed` | 0 |
| 34 | `killer_building_id` | 0 |

#### 35–67 射击（`shots_*`，33 项）

主炮（AP/SAP/HE）、副炮、鱼雷、俯冲炸弹、鱼雷机炸弹、跳弹、火箭、深弹、水雷、导弹、激光的发射次数。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 35 | `shots_main_ap` | 271 |
| 36 | `shots_main_cs` | 310 |
| 37 | `shots_main_he` | 172 |
| 38 | `shots_atba_ap` | 0 |
| 39 | `shots_atba_cs` | 47 |
| 40 | `shots_atba_he` | 299 |
| 41 | `shots_atba_ap_manual` | 0 |
| 42 | `shots_atba_cs_manual` | 9 |
| 43 | `shots_atba_he_manual` | 6 |
| 44 | `shots_tpd` | 168 |
| 45 | `shots_bomb` | 35 |
| 46 | `shots_bomb_avia` | 20 |
| 47 | `shots_bomb_alt` | 6 |
| 48 | `shots_bomb_airsupport` | 9 |
| 49 | `shots_dbomb_airsupport` | 66 |
| 50 | `shots_tbomb` | 18 |
| 51 | `shots_tbomb_avia` | 18 |
| 52 | `shots_tbomb_alt` | 0 |
| 53 | `shots_tbomb_airsupport` | 0 |
| 54 | `shots_rocket` | 23 |
| 55 | `shots_rocket_avia` | 19 |
| 56 | `shots_rocket_alt` | 5 |
| 57 | `shots_rocket_airsupport` | 0 |
| 58 | `shots_skip` | 5 |
| 59 | `shots_skip_avia` | 5 |
| 60 | `shots_skip_alt` | 0 |
| 61 | `shots_skip_airsupport` | 0 |
| 62 | `shots_adbomb` | 66 |
| 63 | `shots_dbomb` | 9 |
| 64 | `shots_sea_mine` | 0 |
| 65 | `shots_missile` | 267 |
| 66 | `shots_phaser_laser` | 330 |
| 67 | `shots_phaser_laser_splash` | 23 |

#### 68–103 命中（`hits_*`，36 项）

上述武器的命中数，另有撞击、着火、进水、深弹、火箭、跳弹、导弹/激光命中。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 68 | `hits_main_ap` | 248 |
| 69 | `hits_main_cs` | 210 |
| 70 | `hits_main_he` | 167 |
| 71 | `hits_atba_ap` | 0 |
| 72 | `hits_atba_cs` | 46 |
| 73 | `hits_atba_he` | 216 |
| 74 | `hits_atba_ap_manual` | 0 |
| 75 | `hits_atba_cs_manual` | 5 |
| 76 | `hits_atba_he_manual` | 4 |
| 77 | `hits_tpd` | 101 |
| 78 | `hits_bomb` | 31 |
| 79 | `hits_bomb_avia` | 16 |
| 80 | `hits_bomb_alt` | 6 |
| 81 | `hits_bomb_airsupport` | 9 |
| 82 | `hits_tbomb` | 17 |
| 83 | `hits_tbomb_avia` | 17 |
| 84 | `hits_tbomb_alt` | 0 |
| 85 | `hits_tbomb_airsupport` | 0 |
| 86 | `hits_ram` | 4 |
| 87 | `hits_fire` | 336 |
| 88 | `hits_flood` | 234 |
| 89 | `hits_dbomb` | 1 |
| 90 | `hits_rocket` | 22 |
| 91 | `hits_rocket_avia` | 18 |
| 92 | `hits_rocket_alt` | 5 |
| 93 | `hits_rocket_airsupport` | 0 |
| 94 | `hits_skip` | 5 |
| 95 | `hits_skip_avia` | 5 |
| 96 | `hits_skip_alt` | 0 |
| 97 | `hits_skip_airsupport` | 0 |
| 98 | `hits_dbomb_airsupport` | 24 |
| 99 | `hits_adbomb` | 24 |
| 100 | `hits_sea_mine` | 0 |
| 101 | `hits_missile` | 160 |
| 102 | `hits_phaser_laser` | 231 |
| 103 | `hits_phaser_laser_splash` | 23 |

#### 104–159 受击命中（`received_hits_*`，56 项）

被各类武器命中的次数；`from_buildings_*` 是 PvE 建筑打你的部分。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 104 | `received_hits_main_ap` | 455 |
| 105 | `received_hits_main_cs` | 499 |
| 106 | `received_hits_main_he` | 286 |
| 107 | `received_hits_atba_ap` | 0 |
| 108 | `received_hits_atba_cs` | 425 |
| 109 | `received_hits_atba_he` | 581 |
| 110 | `received_hits_atba_ap_manual` | 0 |
| 111 | `received_hits_atba_cs_manual` | 16 |
| 112 | `received_hits_atba_he_manual` | 6 |
| 113 | `received_hits_tpd` | 184 |
| 114 | `received_hits_bomb` | 66 |
| 115 | `received_hits_bomb_avia` | 32 |
| 116 | `received_hits_bomb_alt` | 14 |
| 117 | `received_hits_bomb_airsupport` | 21 |
| 118 | `received_hits_tbomb` | 37 |
| 119 | `received_hits_tbomb_avia` | 37 |
| 120 | `received_hits_tbomb_alt` | 0 |
| 121 | `received_hits_tbomb_airsupport` | 0 |
| 122 | `received_hits_ram` | 74 |
| 123 | `received_hits_fire` | 758 |
| 124 | `received_hits_flood` | 401 |
| 125 | `received_hits_phaser_laser` | 414 |
| 126 | `received_hits_phaser_laser_splash` | 312 |
| 127 | `received_hits_sea_mine` | 0 |
| 128 | `received_hits_dbomb` | 1 |
| 129 | `received_hits_rocket` | 65 |
| 130 | `received_hits_rocket_avia` | 48 |
| 131 | `received_hits_rocket_alt` | 21 |
| 132 | `received_hits_rocket_airsupport` | 0 |
| 133 | `received_hits_skip` | 15 |
| 134 | `received_hits_skip_avia` | 15 |
| 135 | `received_hits_skip_alt` | 0 |
| 136 | `received_hits_skip_airsupport` | 0 |
| 137 | `received_hits_dbomb_airsupport` | 15 |
| 138 | `received_hits_missile` | 338 |
| 139 | `received_hits_from_buildings_main_ap` | 0 |
| 140 | `received_hits_from_buildings_main_cs` | 0 |
| 141 | `received_hits_from_buildings_main_he` | 0 |
| 142 | `received_hits_from_buildings_atba_ap` | 0 |
| 143 | `received_hits_from_buildings_atba_cs` | 0 |
| 144 | `received_hits_from_buildings_atba_he` | 0 |
| 145 | `received_hits_from_buildings_fire` | 0 |
| 146 | `received_hits_from_buildings_flood` | 0 |
| 147 | `received_hits_from_buildings_bomb_avia` | 0 |
| 148 | `received_hits_from_buildings_tbomb_avia` | 0 |
| 149 | `received_hits_from_buildings_rocket_avia` | 0 |
| 150 | `received_hits_from_buildings_skip_avia` | 0 |
| 151 | `received_hits_from_buildings_bomb_alt` | 0 |
| 152 | `received_hits_from_buildings_tbomb_alt` | 0 |
| 153 | `received_hits_from_buildings_rocket_alt` | 0 |
| 154 | `received_hits_from_buildings_skip_alt` | 0 |
| 155 | `received_hits_from_buildings_bomb_airsupport` | 0 |
| 156 | `received_hits_from_buildings_dbomb_airsupport` | 0 |
| 157 | `received_hits_from_buildings_tbomb_airsupport` | 0 |
| 158 | `received_hits_from_buildings_rocket_airsupport` | 0 |
| 159 | `received_hits_from_buildings_skip_airsupport` | 0 |

#### 160–205 造成伤害（`damage_*`，46 项）

按武器/来源拆分的伤害：主炮/副炮/鱼雷/炸弹/火箭/跳弹/深弹/水雷/导弹/激光/活动武器。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 160 | `damage_main_ap` | 241 |
| 161 | `damage_main_cs` | 209 |
| 162 | `damage_main_he` | 164 |
| 163 | `damage_atba_ap` | 0 |
| 164 | `damage_atba_cs` | 45 |
| 165 | `damage_atba_he` | 209 |
| 166 | `damage_atba_ap_manual` | 0 |
| 167 | `damage_atba_cs_manual` | 4 |
| 168 | `damage_atba_he_manual` | 4 |
| 169 | `damage_tpd_normal` | 94 |
| 170 | `damage_tpd_deep` | 7 |
| 171 | `damage_tpd_alter` | 2 |
| 172 | `damage_bomb` | 31 |
| 173 | `damage_bomb_avia` | 16 |
| 174 | `damage_bomb_alt` | 6 |
| 175 | `damage_bomb_airsupport` | 9 |
| 176 | `damage_tbomb` | 17 |
| 177 | `damage_tbomb_avia` | 17 |
| 178 | `damage_tbomb_alt` | 0 |
| 179 | `damage_tbomb_airsupport` | 0 |
| 180 | `damage_ram` | 4 |
| 181 | `damage_fire` | 317 |
| 182 | `damage_flood` | 181 |
| 183 | `damage_dbomb_direct` | 0 |
| 184 | `damage_dbomb_splash` | 1 |
| 185 | `damage_sea_mine` | 0 |
| 186 | `damage_rocket` | 22 |
| 187 | `damage_rocket_avia` | 18 |
| 188 | `damage_rocket_alt` | 5 |
| 189 | `damage_rocket_airsupport` | 0 |
| 190 | `damage_skip` | 5 |
| 191 | `damage_skip_avia` | 5 |
| 192 | `damage_skip_alt` | 0 |
| 193 | `damage_skip_airsupport` | 0 |
| 194 | `damage_wave` | 0 |
| 195 | `damage_charge_laser` | 0 |
| 196 | `damage_pulse_laser` | 0 |
| 197 | `damage_axis_laser` | 0 |
| 198 | `damage_phaser_laser` | 231 |
| 199 | `damage_phaser_laser_splash` | 23 |
| 200 | `damage_event_1` | 0 |
| 201 | `damage_event_2` | 2 |
| 202 | `damage_event_3` | 0 |
| 203 | `damage_dbomb_airsupport` | 24 |
| 204 | `damage_adbomb` | 24 |
| 205 | `damage_missile` | 160 |

#### 206–269 受击伤害（`received_damage_*`，64 项）

被各类武器/来源打出的伤害。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 206 | `received_damage_main_ap` | 449 |
| 207 | `received_damage_main_cs` | 493 |
| 208 | `received_damage_main_he` | 284 |
| 209 | `received_damage_tpd_normal` | 172 |
| 210 | `received_damage_tpd_deep` | 11 |
| 211 | `received_damage_tpd_alter` | 4 |
| 212 | `received_damage_bomb` | 63 |
| 213 | `received_damage_bomb_avia` | 32 |
| 214 | `received_damage_bomb_alt` | 14 |
| 215 | `received_damage_bomb_airsupport` | 18 |
| 216 | `received_damage_tbomb` | 37 |
| 217 | `received_damage_tbomb_avia` | 37 |
| 218 | `received_damage_tbomb_alt` | 0 |
| 219 | `received_damage_tbomb_airsupport` | 0 |
| 220 | `received_damage_ram` | 4 |
| 221 | `received_damage_atba_ap` | 0 |
| 222 | `received_damage_atba_cs` | 418 |
| 223 | `received_damage_atba_he` | 571 |
| 224 | `received_damage_atba_ap_manual` | 0 |
| 225 | `received_damage_atba_cs_manual` | 14 |
| 226 | `received_damage_atba_he_manual` | 6 |
| 227 | `received_damage_fire` | 603 |
| 228 | `received_damage_flood` | 243 |
| 229 | `received_damage_event_1` | 0 |
| 230 | `received_damage_event_2` | 3 |
| 231 | `received_damage_event_3` | 0 |
| 232 | `received_damage_phaser_laser` | 414 |
| 233 | `received_damage_phaser_laser_splash` | 312 |
| 234 | `received_damage_mirror` | 0 |
| 235 | `received_damage_sea_mine` | 0 |
| 236 | `received_damage_special` | 18 |
| 237 | `received_damage_dbomb` | 1 |
| 238 | `received_damage_rocket` | 65 |
| 239 | `received_damage_rocket_avia` | 48 |
| 240 | `received_damage_rocket_alt` | 21 |
| 241 | `received_damage_rocket_airsupport` | 0 |
| 242 | `received_damage_skip` | 14 |
| 243 | `received_damage_skip_avia` | 14 |
| 244 | `received_damage_skip_alt` | 0 |
| 245 | `received_damage_skip_airsupport` | 0 |
| 246 | `received_damage_dbomb_airsupport` | 15 |
| 247 | `received_damage_adbomb` | 15 |
| 248 | `received_damage_missile` | 338 |
| 249 | `received_damage_from_buildings_main_ap` | 0 |
| 250 | `received_damage_from_buildings_main_cs` | 0 |
| 251 | `received_damage_from_buildings_main_he` | 0 |
| 252 | `received_damage_from_buildings_atba_ap` | 0 |
| 253 | `received_damage_from_buildings_atba_cs` | 0 |
| 254 | `received_damage_from_buildings_atba_he` | 0 |
| 255 | `received_damage_from_buildings_fire` | 0 |
| 256 | `received_damage_from_buildings_flood` | 0 |
| 257 | `received_damage_from_buildings_bomb_avia` | 0 |
| 258 | `received_damage_from_buildings_tbomb_avia` | 0 |
| 259 | `received_damage_from_buildings_rocket_avia` | 0 |
| 260 | `received_damage_from_buildings_skip_avia` | 0 |
| 261 | `received_damage_from_buildings_bomb_alt` | 0 |
| 262 | `received_damage_from_buildings_tbomb_alt` | 0 |
| 263 | `received_damage_from_buildings_rocket_alt` | 0 |
| 264 | `received_damage_from_buildings_skip_alt` | 0 |
| 265 | `received_damage_from_buildings_bomb_airsupport` | 0 |
| 266 | `received_damage_from_buildings_dbomb_airsupport` | 0 |
| 267 | `received_damage_from_buildings_tbomb_airsupport` | 0 |
| 268 | `received_damage_from_buildings_rocket_airsupport` | 0 |
| 269 | `received_damage_from_buildings_skip_airsupport` | 0 |

#### 270–288 护盾与模块（19 项）

护盾伤害/承受（活动），模块损毁/故障，起火/进水计数。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 270 | `damage_shields` | 709 |
| 271 | `received_damage_shield` | 730 |
| 272 | `module_breaks` | 168 |
| 273 | `module_crits` | 153 |
| 274 | `module_major_crits` | 153 |
| 275 | `module_fires` | 336 |
| 276 | `module_floods` | 234 |
| 277 | `received_module_crits_artillery` | 62 |
| 278 | `received_module_crits_torpedo_tube` | 64 |
| 279 | `received_module_crits_atba` | 0 |
| 280 | `received_module_crits_air_defense` | 0 |
| 281 | `received_module_crits_engine` | 51 |
| 282 | `received_module_crits_steering_gear` | 39 |
| 283 | `received_module_crits_pinger` | 12 |
| 284 | `received_module_breaks_artillery` | 0 |
| 285 | `received_module_breaks_torpedo_tube` | 6 |
| 286 | `received_module_breaks_atba` | 58 |
| 287 | `received_module_breaks_air_defense` | 171 |
| 288 | `received_module_breaks_depth_charge_gun` | 0 |

#### 289–335 事件掉落、飞机战果与损失（47 项）

掉落点拾取、队伍掉落、飞机击落/损失（按机种、来源、alt/空袭变体）。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 289 | `battle_drops_picked` | 6 |
| 290 | `battle_picked_drop_points` | 6 |
| 291 | `team_captured_drop_count` | 24 |
| 292 | `planes_killed_by_ship` | 187 |
| 293 | `planes_killed_by_plane` | 11 |
| 294 | `team_planes_killed` | 0 |
| 295 | `planes_lost_scouts` | 4 |
| 296 | `planes_lost_sfighters` | 18 |
| 297 | `planes_lost_fighters` | 22 |
| 298 | `planes_lost_fighters_avia` | 18 |
| 299 | `planes_lost_fighters_airsupport` | 0 |
| 300 | `planes_lost_bombers` | 41 |
| 301 | `planes_lost_bombers_avia` | 18 |
| 302 | `planes_lost_bombers_airsupport` | 16 |
| 303 | `planes_lost_tbombers` | 16 |
| 304 | `planes_lost_tbombers_avia` | 16 |
| 305 | `planes_lost_tbombers_airsupport` | 0 |
| 306 | `planes_lost_skipbombers` | 5 |
| 307 | `planes_lost_skipbombers_avia` | 5 |
| 308 | `planes_lost_skipbombers_airsupport` | 0 |
| 309 | `planes_lost_fighters_alt` | 5 |
| 310 | `planes_lost_bombers_alt` | 6 |
| 311 | `planes_lost_tbombers_alt` | 0 |
| 312 | `planes_lost_skipbombers_alt` | 0 |
| 313 | `scouts_total_killed` | 4 |
| 314 | `sfighters_total_killed` | 27 |
| 315 | `fighters_total_killed` | 69 |
| 316 | `fighters_total_killed_avia` | 50 |
| 317 | `fighters_total_killed_alt` | 26 |
| 318 | `fighters_total_killed_airsupport` | 0 |
| 319 | `bombers_total_killed` | 105 |
| 320 | `bombers_total_killed_avia` | 55 |
| 321 | `bombers_total_killed_alt` | 17 |
| 322 | `bombers_total_killed_airsupport` | 35 |
| 323 | `tbombers_total_killed` | 56 |
| 324 | `tbombers_total_killed_avia` | 56 |
| 325 | `tbombers_total_killed_alt` | 0 |
| 326 | `tbombers_total_killed_airsupport` | 0 |
| 327 | `skipbombers_total_killed` | 20 |
| 328 | `skipbombers_total_killed_avia` | 20 |
| 329 | `skipbombers_total_killed_alt` | 0 |
| 330 | `skipbombers_total_killed_airsupport` | 0 |
| 331 | `planes_killed_by_scouts` | 0 |
| 332 | `planes_killed_by_fighters` | 0 |
| 333 | `planes_killed_by_bombers` | 0 |
| 334 | `planes_killed_by_tbombers` | 0 |
| 335 | `planes_killed_by_sfighters` | 11 |

#### 336–414 航空击杀矩阵（79 项）

“谁击落了什么机种”的交叉计数：船/战斗机/轰炸机/鱼雷机/跳弹机/侦察机/水上战斗机。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 336 | `planes_killed_by_skipbombers` | 0 |
| 337 | `sfighters_killed_by_ship` | 26 |
| 338 | `sfighters_killed_by_fighters` | 0 |
| 339 | `sfighters_killed_by_bombers` | 0 |
| 340 | `sfighters_killed_by_tbombers` | 0 |
| 341 | `sfighters_killed_by_sfighters` | 2 |
| 342 | `sfighters_killed_by_scouts` | 0 |
| 343 | `sfighters_killed_by_skipbombers` | 0 |
| 344 | `scouts_killed_by_ship` | 4 |
| 345 | `scouts_killed_by_fighters` | 0 |
| 346 | `scouts_killed_by_bombers` | 0 |
| 347 | `scouts_killed_by_tbombers` | 0 |
| 348 | `scouts_killed_by_sfighters` | 0 |
| 349 | `scouts_killed_by_scouts` | 0 |
| 350 | `scouts_killed_by_skipbombers` | 0 |
| 351 | `fighters_killed_by_ship` | 69 |
| 352 | `fighters_killed_by_ship_avia` | 50 |
| 353 | `fighters_killed_by_ship_alt` | 26 |
| 354 | `fighters_killed_by_ship_airsupport` | 0 |
| 355 | `fighters_killed_by_fighters` | 0 |
| 356 | `fighters_killed_by_fighters_avia` | 0 |
| 357 | `fighters_killed_by_fighters_alt` | 0 |
| 358 | `fighters_killed_by_fighters_airsupport` | 0 |
| 359 | `fighters_killed_by_bombers` | 0 |
| 360 | `fighters_killed_by_tbombers` | 0 |
| 361 | `fighters_killed_by_sfighters` | 1 |
| 362 | `fighters_killed_by_sfighters_avia` | 1 |
| 363 | `fighters_killed_by_sfighters_alt` | 0 |
| 364 | `fighters_killed_by_sfighters_airsupport` | 0 |
| 365 | `fighters_killed_by_scouts` | 0 |
| 366 | `fighters_killed_by_skipbombers` | 0 |
| 367 | `bombers_killed_by_ship` | 101 |
| 368 | `bombers_killed_by_ship_avia` | 53 |
| 369 | `bombers_killed_by_ship_alt` | 17 |
| 370 | `bombers_killed_by_ship_airsupport` | 33 |
| 371 | `bombers_killed_by_fighters` | 0 |
| 372 | `bombers_killed_by_fighters_avia` | 0 |
| 373 | `bombers_killed_by_fighters_alt` | 0 |
| 374 | `bombers_killed_by_fighters_airsupport` | 0 |
| 375 | `bombers_killed_by_bombers` | 0 |
| 376 | `bombers_killed_by_tbombers` | 0 |
| 377 | `bombers_killed_by_sfighters` | 7 |
| 378 | `bombers_killed_by_sfighters_avia` | 3 |
| 379 | `bombers_killed_by_sfighters_alt` | 0 |
| 380 | `bombers_killed_by_sfighters_airsupport` | 4 |
| 381 | `bombers_killed_by_scouts` | 0 |
| 382 | `bombers_killed_by_skipbombers` | 0 |
| 383 | `tbombers_killed_by_ship` | 55 |
| 384 | `tbombers_killed_by_ship_avia` | 55 |
| 385 | `tbombers_killed_by_ship_alt` | 0 |
| 386 | `tbombers_killed_by_ship_airsupport` | 0 |
| 387 | `tbombers_killed_by_fighters` | 0 |
| 388 | `tbombers_killed_by_fighters_avia` | 0 |
| 389 | `tbombers_killed_by_fighters_alt` | 0 |
| 390 | `tbombers_killed_by_fighters_airsupport` | 0 |
| 391 | `tbombers_killed_by_bombers` | 0 |
| 392 | `tbombers_killed_by_tbombers` | 0 |
| 393 | `tbombers_killed_by_sfighters` | 5 |
| 394 | `tbombers_killed_by_sfighters_avia` | 5 |
| 395 | `tbombers_killed_by_sfighters_alt` | 0 |
| 396 | `tbombers_killed_by_sfighters_airsupport` | 0 |
| 397 | `tbombers_killed_by_scouts` | 0 |
| 398 | `tbombers_killed_by_skipbombers` | 0 |
| 399 | `skipbombers_killed_by_ship` | 20 |
| 400 | `skipbombers_killed_by_ship_avia` | 20 |
| 401 | `skipbombers_killed_by_ship_alt` | 0 |
| 402 | `skipbombers_killed_by_ship_airsupport` | 0 |
| 403 | `skipbombers_killed_by_fighters` | 0 |
| 404 | `skipbombers_killed_by_fighters_alt` | 0 |
| 405 | `skipbombers_killed_by_fighters_avia` | 0 |
| 406 | `skipbombers_killed_by_fighters_airsupport` | 0 |
| 407 | `skipbombers_killed_by_bombers` | 0 |
| 408 | `skipbombers_killed_by_tbombers` | 0 |
| 409 | `skipbombers_killed_by_sfighters` | 1 |
| 410 | `skipbombers_killed_by_sfighters_avia` | 1 |
| 411 | `skipbombers_killed_by_sfighters_alt` | 0 |
| 412 | `skipbombers_killed_by_sfighters_airsupport` | 0 |
| 413 | `skipbombers_killed_by_scouts` | 0 |
| 414 | `skipbombers_killed_by_skipbombers` | 0 |

#### 415–442 经验、交互、击杀者、侦察、目标点（28 项）

raw_exp/exp、interactions、buildingInteractions、killer_*、tpds_spotted、scouting_*、cp_*、agro_*、team_*、damage、resources、teamLadder。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 415 | `raw_exp` | 1392 |
| 416 | `exp` | 1392 |
| 417 | `interactions` | 1113 |
| 418 | `buildingInteractions` | 12 |
| 419 | `is_abuser` | 1 |
| 420 | `killer_db_id` | 956 |
| 421 | `killer_veh_id` | 956 |
| 422 | `killer_weapon` | 962 |
| 423 | `tpds_spotted` | 360 |
| 424 | `scouting_damage` | 504 |
| 425 | `scouting_fires` | 0 |
| 426 | `cp_capture_points` | 54 |
| 427 | `cp_dropped_points` | 103 |
| 428 | `agro_art` | 1268 |
| 429 | `agro_tpd` | 346 |
| 430 | `agro_air` | 148 |
| 431 | `agro_dbomb` | 1 |
| 432 | `team_captured_points` | 263 |
| 433 | `team_dropped_points` | 307 |
| 434 | `damage_airdefense` | 318 |
| 435 | `damage_planes_by_plane` | 14 |
| 436 | `vehicle_damage_by_airdefense` | 0 |
| 437 | `vehicle_damage_planes_by_plane` | 0 |
| 438 | `damage` | 824 |
| 439 | `resources` | 0 |
| 440 | `enemy_energy_burned` | 0 |
| 441 | `teamLadder` | 1392 |
| 442 | `key_target_markers` | 0 |

#### 443–477 胜利点（35 项）

占领/打断/击杀/护送/保护/终局等目标点贡献。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 443 | `victory_points_cp_base_capture` | 0 |
| 444 | `victory_points_cp_neutral_capture` | 39 |
| 445 | `victory_points_cp_team_capture` | 18 |
| 446 | `victory_points_cp_hold` | 49 |
| 447 | `victory_points_cp_base_block` | 0 |
| 448 | `victory_points_cp_neutral_block` | 25 |
| 449 | `victory_points_cp_team_block` | 13 |
| 450 | `victory_points_cp_earning_block` | 32 |
| 451 | `victory_points_cp_base_drop` | 0 |
| 452 | `victory_points_cp_neutral_drop` | 46 |
| 453 | `victory_points_cp_team_drop` | 16 |
| 454 | `victory_points_arms_race_drop_pickup` | 6 |
| 455 | `victory_points_kill_destroyer` | 33 |
| 456 | `victory_points_kill_cruiser` | 48 |
| 457 | `victory_points_kill_battleship` | 77 |
| 458 | `victory_points_kill_carrier` | 6 |
| 459 | `victory_points_kill_submarine` | 10 |
| 460 | `victory_points_own_ship_kill` | 109 |
| 461 | `victory_points_victory_by_kill` | 6 |
| 462 | `victory_points_victory_by_score_zero` | 3 |
| 463 | `victory_points_victory_by_capture` | 34 |
| 464 | `victory_points_cp_battle_end_base` | 0 |
| 465 | `victory_points_cp_battle_end_neutral` | 1 |
| 466 | `victory_points_cp_battle_end_team` | 2 |
| 467 | `victory_points_pull_pulled_to_destination` | 0 |
| 468 | `victory_points_pull_win_extermination` | 0 |
| 469 | `victory_points_pull_kill` | 0 |
| 470 | `victory_points_pull_pulling` | 0 |
| 471 | `victory_points_pull_enemy_blocking` | 0 |
| 472 | `victory_points_pull_pulling_while_blocked` | 0 |
| 473 | `victory_points_protection_attackers_lose` | 0 |
| 474 | `victory_points_protection_target_killed` | 0 |
| 475 | `victory_points_protection_target_reached` | 0 |
| 476 | `victory_points_protection_enemy_skip_kill` | 0 |
| 477 | `victory_points_victory_general` | 183 |

#### 478–492 飞机总数、舰船损失、PT 奖励（15 项）

planes_killed_* 汇总、ships_lost、planes_lost、pt_reward_boost/slow。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 478 | `planes_killed_scouts` | 4 |
| 479 | `planes_killed_sfighters` | 27 |
| 480 | `planes_killed_fighters` | 69 |
| 481 | `planes_killed_bombers` | 105 |
| 482 | `planes_killed_tbombers` | 56 |
| 483 | `planes_killed_skipbombers` | 20 |
| 484 | `he_hits_bomb` | 23 |
| 485 | `he_hits_bomb_avia` | 8 |
| 486 | `he_hits_bomb_airsupport` | 9 |
| 487 | `pierced_hits_main` | 241 |
| 488 | `team_damage` | 0 |
| 489 | `ships_lost` | 962 |
| 490 | `planes_lost` | 62 |
| 491 | `pt_reward_boost` | 0 |
| 492 | `pt_reward_slow` | 0 |

#### 493–549 勋带与导弹拦截（57 项）

56 个 RIBBON_* 计数 + SHOT_DOWN_MISSILE。

| 索引 | 字段 | 非默认值条数 |
| ---: | --- | ---: |
| 493 | `RIBBON_MAIN_CALIBER` | 521 |
| 494 | `RIBBON_TORPEDO` | 118 |
| 495 | `RIBBON_BOMB` | 34 |
| 496 | `RIBBON_PLANE` | 182 |
| 497 | `RIBBON_CRIT` | 153 |
| 498 | `RIBBON_FRAG` | 295 |
| 499 | `RIBBON_BURN` | 336 |
| 500 | `RIBBON_FLOOD` | 234 |
| 501 | `RIBBON_CITADEL` | 90 |
| 502 | `RIBBON_BASE_DEFENSE` | 83 |
| 503 | `RIBBON_BASE_CAPTURE` | 34 |
| 504 | `RIBBON_BASE_CAPTURE_ASSIST` | 21 |
| 505 | `RIBBON_SUPPRESSED` | 0 |
| 506 | `RIBBON_SECONDARY_CALIBER` | 264 |
| 507 | `RIBBON_MAIN_CALIBER_OVER_PENETRATION` | 216 |
| 508 | `RIBBON_MAIN_CALIBER_PENETRATION` | 517 |
| 509 | `RIBBON_MAIN_CALIBER_NO_PENETRATION` | 282 |
| 510 | `RIBBON_MAIN_CALIBER_RICOCHET` | 294 |
| 511 | `RIBBON_BUILDING_KILL` | 10 |
| 512 | `RIBBON_DETECTED` | 400 |
| 513 | `RIBBON_BOMB_OVER_PENETRATION` | 3 |
| 514 | `RIBBON_BOMB_PENETRATION` | 34 |
| 515 | `RIBBON_BOMB_NO_PENETRATION` | 21 |
| 516 | `RIBBON_BOMB_RICOCHET` | 2 |
| 517 | `RIBBON_ROCKET` | 22 |
| 518 | `RIBBON_ROCKET_PENETRATION` | 22 |
| 519 | `RIBBON_ROCKET_NO_PENETRATION` | 16 |
| 520 | `RIBBON_SPLANE` | 11 |
| 521 | `RIBBON_BULGE` | 154 |
| 522 | `RIBBON_BOMB_BULGE` | 2 |
| 523 | `RIBBON_ROCKET_BULGE` | 4 |
| 524 | `RIBBON_DBOMB` | 25 |
| 525 | `RIBBON_ACOUSTIC_HIT` | 22 |
| 526 | `RIBBON_DROP` | 6 |
| 527 | `RIBBON_ROCKET_RICOCHET` | 0 |
| 528 | `RIBBON_ROCKET_OVER_PENETRATION` | 0 |
| 529 | `RIBBON_WAVE_KILL_TORPEDO` | 0 |
| 530 | `RIBBON_WAVE_CUT_WAVE` | 0 |
| 531 | `RIBBON_WAVE_HIT_VEHICLE` | 0 |
| 532 | `RIBBON_ACOUSTIC_HIT_VEHICLE_NEW` | 22 |
| 533 | `RIBBON_ACOUSTIC_HIT_VEHICLE_CURR` | 10 |
| 534 | `RIBBON_ACOUSTIC_HIT_VEHICLE_BLOCK` | 12 |
| 535 | `RIBBON_ACID` | 0 |
| 536 | `RIBBON_DBOMB_FULL_DAMAGE` | 14 |
| 537 | `RIBBON_DBOMB_PARTIAL_DAMAGE` | 19 |
| 538 | `RIBBON_MINE` | 0 |
| 539 | `RIBBON_DEMINING_MINE` | 0 |
| 540 | `RIBBON_DEMINING_MINEFIELD` | 0 |
| 541 | `RIBBON_TORPEDO_PHOTON_HIT` | 0 |
| 542 | `RIBBON_TORPEDO_PHOTON_SPLASH` | 0 |
| 543 | `RIBBON_AIM_PULSE_TORPEDO_PHOTON` | 0 |
| 544 | `RIBBON_PHASER_LASER` | 254 |
| 545 | `RIBBON_SHIELD_HIT` | 706 |
| 546 | `RIBBON_SHIELD_REMOVED` | 352 |
| 547 | `RIBBON_ASSIST` | 278 |
| 548 | `RIBBON_MISSILE` | 144 |
| 549 | `SHOT_DOWN_MISSILE` | 0 |


#### 字段命名规则

- `_ap` / `_cs` / `_he`：AP / SAP（半穿甲，意大利系等）/ HE。`_cs` 在本批里对应意大利战列舰的 SAP，不是“巡洋舰”。
- `atba`：副炮（anti-torpedo-boat artillery）。
- `tpd`：鱼雷；`tpd_normal/deep/alter` 是普通/深水/替代鱼雷。
- `bomb`：俯冲轰炸机炸弹；`tbomb`：鱼雷机炸弹；`skip`：跳弹轰炸；`rocket`：火箭弹；`dbomb`：深水炸弹；`adbomb`：空投深弹；`sea_mine`：水雷；`missile`/`phaser_laser`：15.10 活动武器；`wave`/`charge_laser`/`pulse_laser`/`axis_laser`：活动/预留武器。
- `_avia`：航母飞机投放；`_alt`：alt 攻击/高空投弹变体；`_airsupport`：空袭支援。
- `agro_art` / `agro_tpd` / `agro_air` / `agro_dbomb`：潜在伤害（被主炮/鱼雷/飞机/深弹瞄准）。
- `RIBBON_*`：勋带计数；`victory_points_*`：目标点/胜利点贡献。

#### 几个关键字段

| 字段 | 下标 | 说明 |
| --- | ---: | --- |
| `account_db_id` | 0 | 账号 id |
| `name` | 1 | 玩家名 |
| `clan_tag` | 3 | 军团标签 |
| `team_id` | 6 | 0/1 |
| `vehicle_type_id` | 7 | 舰船 id |
| `max_health` / `remained_hp` | 15 / 20 | 最大/剩余血量 |
| `is_alive` / `life_time_sec` / `distance` | 21 / 22 / 23 | 存活/存活时间/航行距离 |
| `ships_killed` | 32 | 击杀数 |
| `raw_exp` / `exp` | 415 / 416 | 基础经验 / 含加成经验 |
| `damage` | 438 | 总伤害（不含护盾伤害） |
| `scouting_damage` | 424 | 侦察伤害 |
| `cp_capture_points` / `cp_dropped_points` | 426 / 427 | 占领分/打断分（15.10 实际有值的字段） |
| `interactions` | 417 | 对每个敌人的交互矩阵，见 3.4 |
| `achievements` | 10 | `[成就 id, 次数]` 列表 |
| `RIBBON_*` | 493–548 | 勋带计数 |
| `SHOT_DOWN_MISSILE` | 549 | 拦截导弹次数（15.10 新增） |

注意：`capture_points`（24）和 `dropped_capture_points`（25）在 15.10 的样本里恒 0，实际数据在 426/427。旧代码/旧常量如果还读 24/25，会得到 0。

### 3.4 `achievements` 与 `interactions`

- `achievements`：形如 `[[3935495088, 1], ...]`，每项是 `[成就 id, 获得次数]`。本批 1392 条记录里 71 条有成就。成就名称/图标不在 replay 里，需要客户端本地化或成就表。
- `interactions`：字典，键是**敌方账号 id**，值是 238 项数组，表示“我对这个敌人做了什么”。本批共 5,353 个“玩家-敌人”对，平均每人 3.8 个，最多 42 个；238 个字段里 133 个在本批出现过。字段表见附录 B。
- `interactions` 就是游戏内“详细报告”标签的数据源：谁先点亮了谁、对每个敌人命中了多少发什么弹、造成多少伤害、是否击杀、对飞机/模块做了什么。
- 配合 `killer_db_id`（420）、`killer_veh_id`（421）、`killer_weapon`（422），可以还原“你被谁用什么武器击杀”。422 是伤害来源 id，客户端按 `IDS_BATTLE_STATS_DAMAGED_BY_<id>` 取整句（整句自带动词，不要自己拼）；12、15–19 等 id 在 15.10 的中文 `global.mo` 里没有文案，回退到同族的 `_0`。这些字符串由 `neoradar-asset-extractor` 从客户端 `global.mo` 抽进资产包 `manifest.json` 的 `texts`（连同勋带名、地图名和战报行名），程序只通过 `GameAssetStore` 读取。

### 3.5 `privateDataList`（56 项）

| 索引 | 字段 | 本例值 | 说明 |
| ---: | --- | --- | --- |
| 0 | `team_id` | 1 | 本局所属队伍 |
| 1 | `killer_db_id` | 0 | 击杀者账号 id |
| 2 | `killer_building_id` | 0 | 击杀者建筑 id |
| 3 | `killer_building_params` | 0 | 击杀者建筑参数 |
| 4 | `premium_type` | 2 | 高账类型（0/2…） |
| 5 | `account_prev_tier` | 17 | 上一档位 |
| 6 | `account_points_prev` | 1346 | 上一积分 |
| 7 | `init_economics` | [205639, 0, 0, 1759, 0] | 基础经济 5 项 |
| 8 | `common_economics` | [[["IDS_SSE_REPAIR_DISCOUNT", 0.0, true, 0],… | 经济修正/支出 32 项 |
| 9 | `subtotal_economics` | [{"base": [], "mod": [], "sse": []}, {"base"… | 经验小计 6 项 |
| 10 | `globalboosts_mods` | {} | 全局加成 mods |
| 11 | `tasks` | {"MGS-6609_q02": {"conditions": [{"condition… | 活动任务 |
| 12 | `epics` | {} | 史诗/战役 |
| 13 | `chains` | {} | 链式任务 |
| 14 | `sse_bonuses` | {} | SSE 加成 |
| 15 | `campaign_tasks` | {"4119216048": [true, 5, 5]} | 战役任务 |
| 16 | `bonus_tags` | [] | 奖励标签 |
| 17 | `ship_aces` | {} | 船只王牌 |
| 18 | `strategic_actions` | {} | 战略行动 |
| 19 | `survey_info` | null | 问卷信息 |
| 20 | `rank_battles_season_id` | 0 | 排位赛季 id |
| 21 | `rank_stars_old` | 0 | 旧星数 |
| 22 | `rank_stars_gained` | 0 | 获得星数 |
| 23 | `rank_stars_new` | 0 | 新星数 |
| 24 | `rank_old` | 0 | 旧段位 |
| 25 | `rank_new` | 0 | 新段位 |
| 26 | `rank_league` | 0 | 段位联赛 |
| 27 | `rank_victories_old` | 0 | 旧胜场 |
| 28 | `rank_victories_new` | 0 | 新胜场 |
| 29 | `rank_victory_rewards` | [] | 段位胜利奖励 |
| 30 | `first_rank_rewards` | [] | 首胜奖励 |
| 31 | `rank_qualification_rewards` | [] | 资格赛奖励 |
| 32 | `fast_rank_qualification_rewards` | [] | 快速资格赛奖励 |
| 33 | `rank_victory_rewards_progress` | 0 | 奖励进度 |
| 34 | `battles_to_clean_abuse` | 0 | 违规清理场次 |
| 35 | `abuser_status` | 0 | 违规状态 |
| 36 | `abuser_cleaned` | 0 | 已清理 |
| 37 | `is_afk` | false | AFK |
| 38 | `is_leaver` | false | 退赛 |
| 39 | `is_tshooter` | false | 挂机 |
| 40 | `is_complained` | false | 被投诉 |
| 41 | `is_griefer` | false | 恶意行为 |
| 42 | `is_ineffective` | false | 无效局 |
| 43 | `crew_dump` | [59, 3862079440, "\u00017\u000322", 198640, … | 船员数据 |
| 44 | `pve_details` | {} | PvE 详情 |
| 45 | `arc_details` | {} | 活动详情 |
| 46 | `bonus_currency` | {} | 活动货币 |
| 47 | `isMercenary` | false | 雇佣兵 |
| 48 | `teamLadder` | 2 | 团队天梯 |
| 49 | `event_hub_rewards` | [] | 活动奖励 |
| 50 | `event_hub_next_rewards` | [] | 下次活动奖励 |
| 51 | `event_hub_next_points` | 0 | 下次活动点数 |
| 52 | `mastery_sign` | 2 | 精通标记 |
| 53 | `statist_achievements` | [{"achievementId": "45688e92-155e-4103-8aa6-… | 统计成就（15.10 新增） |
| 54 | `task_rewards` | null | 任务奖励（15.10 新增） |
| 55 | `narrative_campaign_progress` | [] | 叙事战役进度（15.10 新增） |

重点：

- `[7] init_economics`：基础经济，5 项 `[credits, credits_penalty, exp_penalty, exp, credits_compensation]`。
- `[8] common_economics`：32 项经济修正/支出，含维修、弹药、涂装、信号旗、加成、高账系数等，字段表见 3.5.1。
- `[9] subtotal_economics`：6 项（`elite_exp`、`free_exp`、`ship_exp`、`credits`、`crew_exp`、`acc_level`），每项是 `{base, mod, sse}` 的修正列表，而不是一个数字。
- `[4] premium_type`：高账类型（本批样本为 2）。
- `[53]–[55]` 是 15.10 新增：`statist_achievements`、`task_rewards`、`narrative_campaign_progress`。
- 排位、军团、活动、AFK/退赛/投诉等行为标记也都在这里，例如 `[37] is_afk`、`[38] is_leaver`、`[42] is_ineffective`。

#### 3.5.1 `common_economics` 的 32 项

| 索引 | 字段 | 本例值 |
| ---: | --- | --- |
| 0 | `auto_repair_list` | [["IDS_SSE_REPAIR_DISCOUNT", 0.0, true, 0], ["… |
| 1 | `auto_repair_credits` | 127500 |
| 2 | `auto_repair_factor` | 0.85 |
| 3 | `auto_load_list` | [[270, 81000], [0, 0], [0, 0], [0, 0], [0, 0],… |
| 4 | `auto_load_credits` | 85800 |
| 5 | `auto_camo_credits` | 0 |
| 6 | `auto_camo_gold` | 0 |
| 7 | `auto_camo_list` | [] |
| 8 | `auto_signals_list` | [] |
| 9 | `auto_signals_credits` | 0 |
| 10 | `auto_boost_list` | [] |
| 11 | `auto_boost_credits` | 0 |
| 12 | `auto_boost_gold` | 0 |
| 13 | `deficit_list` | [] |
| 14 | `ship_service_enabled` | true |
| 15 | `credits_enabled` | true |
| 16 | `exp_enabled` | true |
| 17 | `crew_exp_enabled` | true |
| 18 | `free_exp_enabled` | true |
| 19 | `acc_points_enabled` | true |
| 20 | `clan_supply_bonuses_enabled` | true |
| 21 | `free_exp_factor` | 0.1 |
| 22 | `premium_credits_factor` | 1.5 |
| 23 | `premium_exp_factor` | 1.5 |
| 24 | `wows_premium_credits_factor` | 1.5 |
| 25 | `wows_premium_exp_factor` | 1.65 |
| 26 | `camo_applied` | true |
| 27 | `signals_applied` | true |
| 28 | `boost_applied` | true |
| 29 | `serve_applied` | true |
| 30 | `aogas_factor` | 1.0 |
| 31 | `aogas_online` | 1794732219.689363 |

### 3.6 `preBattlesInfo` 与 `buildings`

- `preBattlesInfo`：`{"0": [{id, info}, null, ...], "1": [...]}`。按队伍分组，数组长度等于该队人数上限；有组队的玩家位置上是 `{id, info}`，单排是 `null`。本批只有部分局有非空项。
- `buildings`：`{建筑 id: [4 项数组]}`。随机战为空；PvE 局有值（如 `{"2147483647": [2165735, 2147483647, 0, 4263115696]}`）。这是场景建筑/据点对象，不是 `playersPublicInfo[418]` 的 `buildingInteractions`。

## 4. 四个结算标签与 replay 数据的对应

| 标签（本地化 key） | 游戏里显示什么 | replay 里的来源 | 完整性 |
| --- | --- | --- | --- |
| 个人成绩 `IDS_BATTLE_STATS_PERSONAL_REPORT` | 自己的伤害/击杀/勋带/成就/收益摘要 | `playersPublicInfo[自己]` 的 550 项（尤其射击/命中/伤害/模块/航空/勋带）+ `achievements` + `privateDataList[7]` | 原料齐全；勋带/成就名称、名次、百分比要自己算 |
| 队伍成绩 `IDS_BATTLE_STATS_TEAM_REPORT` | 双方每名玩家的基础经验、击沉、击落飞机、成就、存活舰艇 | 全体 `playersPublicInfo` 的 `raw_exp`、`ships_killed`、`planes_killed_*`、`achievements`、`is_alive`/`remained_hp`；`commonList[3][8]` | 齐全；队伍合计要自己求和 |
| 详细报告 `IDS_BATTLE_STATS_DETAILED_REPORT` | 你遭遇的每个敌人和你的表现（伤害、击毁、点亮、命中构成） | `playersPublicInfo[自己].interactions`（238 项/敌人）+ `killer_*` + `scouting_damage` | 只对录制者存在；别人的 per-enemy 矩阵没有 |
| 银币与经验 `IDS_BATTLE_STATS_CREDITS_AND_EXP` | 有无高账时的收益和支出明细 | `privateDataList[7]`（基础）+ `[8]`（支出/系数）+ `[9]`（经验小计）+ `[4]`（高账） | 原料齐全；最终数值、四舍五入、显示顺序由客户端计算 |

**为什么说四个标签不是四个数据块**：同一个 `playersPublicInfo` 数组同时喂给个人成绩（自己的行）和队伍成绩（所有人的行）；`privateDataList[7]` 同时出现在个人成绩的收益摘要和银币与经验页；`interactions` 只在详细报告里用。数据是按“公共/私有/交互”切的，不是按标签切的。

## 5. 除了这四个标签，demo 里还有什么

| 数据 | 位置 | 说明 |
| --- | --- | --- |
| 战斗录像本体 | 包流 `0x07`/`0x08`/`0x0a`/`0x2c` 等 | 位置、朝向、实体属性/方法、伤害/击杀事件、消耗品、聊天、相机 |
| 回放元数据 | 文件头 meta JSON | 28 个键：版本、地图、模式、编队、天气、上限时长等 |
| 预编队 | `preBattlesInfo` | 组队/预编队信息 |
| PvE 建筑 | `buildings` | 据点/建筑对象 |
| 剧情任务 | `commonList[14]` | `drop` + `tasks`（id、目标、进度、状态、起止时间） |
| 活动/叙事进度 | `privateDataList[54][55]` | `task_rewards`、`narrative_campaign_progress`（章节、里程碑、奖励） |
| 活动货币 | `privateDataList[46]` | `bonus_currency`（primary/secondary） |
| 排位 | `privateDataList[20]–[33]` | 星数、段位、胜利奖励、资格赛奖励 |
| 军团赛季 | `commonList[6][7]` | 赛季类型/id |
| 行为标记 | `privateDataList[34]–[42]` | AFK、退赛、恶意、投诉、无效局等 |
| 成就 | `playersPublicInfo[10]` | `[成就 id, 次数]` |
| 胜利点 | `playersPublicInfo[443]–[477]` | 35 项目标点/击杀/占领/护送贡献 |
| 新武器数据 | `playersPublicInfo[65]–[67]`、`[101]–[103]`、`[198]–` 等 | 导弹、激光、护盾（15.10 活动） |
| 船员 | `privateDataList[43]` | `crew_dump` |
| 问卷 | `privateDataList[19]` | `survey_info`（本批为 null） |
| 事件掉落 | `playersPublicInfo[289]–[291]` | 掉落点拾取/队伍掉落 |
| bot 名单 | `playersPublicInfo` | 负账号 id + `IDS_*_BOT_*` 名字 |

结算 JSON 在整局数据里的占比：原始约 143 KB，解压后的包流 7.9 MB，约 **1.8%**；但它承载了四个结算标签的全部原料。

## 6. 对 NeoRadar 的接入现状（15.10）

`crates/infrastructure/src/replay_results.rs` 现在负责四页结算的原料，经济公式拆到 `crates/infrastructure/src/replay_results/economy.rs`：

- **公共结果**：胜方（`commonList[3]`）、时长（`[8]`）、开始时间（`[2]`）、胜负原因（`[4]`）、模式（`[12]`）；地图/模式从 demo 文件头 meta 取。
- **公共字段**：身份、队伍、船 id、血量/存活、存活时间、距离（km）、击杀、exp/raw_exp、侦察伤害、占领/打断（**426/427**，不是恒 0 的 24/25）、潜在伤害、队伍占领/防御、对飞机伤害、总伤害、56 个 RIBBON、飞机击落/损失、模块、`achievements`。
- **详细报告**：解析自己（`accountDBID`）的 `interactions`（按父字段求和）、`killer_*`、受击伤害、模块瘫痪、侦察/潜在伤害、`distance`、`life_time_sec`。
- **银币与经验**：解析 `privateDataList[4]`（高账）、`[7]`（基础经济）、`[8]`（系数/支出）、`[9]`（加成明细），按两列逐行取整还原；截图局 36/36 项、30 局 750/750 项显示值校验通过。公式、UI 行映射和未观测分支见 [结算四页与“银币与经验”公式](settlement-economy-formulas.md)。

注意：`playersPublicInfo[24]`/`[25]` 在 15.10 恒 0，实际数据在 `[426]`/`[427]`；旧代码若还读 24/25，占领/防御分永远为 0。字段下标会随客户端大版本变化：14.8 → 15.10 就在 415 前净增 14 个字段（插入 17、删除 3，导弹/激光/护盾相关），末尾追加 38 个字段（35 个胜利点 + 3 个勋带/拦截），总长度从 498 变 550。常量仍集中维护，大版本更新后需要用真实 replay 重新校准。

## 7. 怎么自己复现

仓库里新增了两个诊断示例：

```powershell
# 把目录下所有 demo 的结算 JSON / meta 导出到临时目录
cargo run -p neoradar-infrastructure --example dump_results_json -- `
  "D:\Games\World_of_Warships_CN360\replays" "$env:TEMP\neoradar-replay-dump"

# 看单个 demo 的包流统计和结算包位置
cargo run -p neoradar-infrastructure --example replay_stream_stats -- `
  "D:\Games\World_of_Warships_CN360\replays\20261115_162718_PBSB110-Conqueror_50_Gold_harbor.wowsreplay"
```

字段名/下标可对照 wows-constants 的 15.10 数据（社区仓库 `landaire/wows-constants` 的 `push-uwwnnsrunktp` 分支，build 13533378）；本仓库的 `replay_results.rs` 常量就是同一套索引。

## 附录 A：`playersPublicInfo` 的 550 项

见 3.3 的分组表：13 个区段，逐字段列出下标、名称和本批非默认值条数。

## 附录 B：`interactions` 的 238 项

| 索引 | 字段 | 有值对数（共 5353） |
| ---: | --- | ---: |
| 0 | `is_primary_spotted_by_ship` | 1245 |
| 1 | `is_primary_spotted_by_plane` | 92 |
| 2 | `is_killed` | 956 |
| 3 | `hits_main_ap` | 837 |
| 4 | `hits_main_cs` | 719 |
| 5 | `hits_main_he` | 512 |
| 6 | `hits_atba_ap` | 0 |
| 7 | `hits_atba_cs` | 571 |
| 8 | `hits_atba_he` | 719 |
| 9 | `hits_atba_ap_manual` | 0 |
| 10 | `hits_atba_cs_manual` | 16 |
| 11 | `hits_atba_he_manual` | 6 |
| 12 | `hits_tpd` | 201 |
| 13 | `hits_bomb` | 69 |
| 14 | `hits_bomb_avia` | 32 |
| 15 | `hits_bomb_alt` | 14 |
| 16 | `hits_bomb_airsupport` | 23 |
| 17 | `hits_tbomb` | 39 |
| 18 | `hits_tbomb_avia` | 39 |
| 19 | `hits_tbomb_alt` | 0 |
| 20 | `hits_tbomb_airsupport` | 0 |
| 21 | `hits_fire` | 988 |
| 22 | `hits_ram` | 4 |
| 23 | `hits_flood` | 441 |
| 24 | `hits_dbomb` | 1 |
| 25 | `hits_rocket` | 72 |
| 26 | `hits_rocket_avia` | 54 |
| 27 | `hits_rocket_alt` | 21 |
| 28 | `hits_rocket_airsupport` | 0 |
| 29 | `hits_skip` | 15 |
| 30 | `hits_skip_avia` | 15 |
| 31 | `hits_skip_alt` | 0 |
| 32 | `hits_skip_airsupport` | 0 |
| 33 | `hits_dbomb_airsupport` | 25 |
| 34 | `hits_adbomb` | 25 |
| 35 | `hits_sea_mine` | 0 |
| 36 | `hits_missile` | 405 |
| 37 | `hits_phaser_laser` | 627 |
| 38 | `hits_phaser_laser_splash` | 343 |
| 39 | `he_hits_main_ap` | 0 |
| 40 | `he_hits_main_cs` | 0 |
| 41 | `he_hits_main_he` | 351 |
| 42 | `he_hits_atba_ap` | 0 |
| 43 | `he_hits_atba_cs` | 0 |
| 44 | `he_hits_atba_he` | 97 |
| 45 | `he_hits_atba_ap_manual` | 0 |
| 46 | `he_hits_atba_cs_manual` | 0 |
| 47 | `he_hits_atba_he_manual` | 0 |
| 48 | `he_hits_bomb` | 58 |
| 49 | `damage_main_ap` | 799 |
| 50 | `damage_main_cs` | 711 |
| 51 | `damage_main_he` | 495 |
| 52 | `damage_atba_ap` | 0 |
| 53 | `damage_atba_cs` | 561 |
| 54 | `damage_atba_he` | 699 |
| 55 | `damage_atba_ap_manual` | 0 |
| 56 | `damage_atba_cs_manual` | 14 |
| 57 | `damage_atba_he_manual` | 6 |
| 58 | `damage_tpd_normal` | 186 |
| 59 | `damage_tpd_deep` | 11 |
| 60 | `damage_tpd_alter` | 4 |
| 61 | `damage_bomb` | 66 |
| 62 | `damage_bomb_avia` | 32 |
| 63 | `damage_bomb_alt` | 14 |
| 64 | `damage_bomb_airsupport` | 20 |
| 65 | `damage_dbomb_airsupport` | 25 |
| 66 | `damage_tbomb` | 39 |
| 67 | `damage_tbomb_avia` | 39 |
| 68 | `damage_tbomb_alt` | 0 |
| 69 | `damage_tbomb_airsupport` | 0 |
| 70 | `damage_fire` | 797 |
| 71 | `damage_ram` | 4 |
| 72 | `damage_flood` | 259 |
| 73 | `damage_dbomb_direct` | 0 |
| 74 | `damage_dbomb_splash` | 1 |
| 75 | `damage_sea_mine` | 0 |
| 76 | `damage_rocket` | 71 |
| 77 | `damage_rocket_avia` | 53 |
| 78 | `damage_rocket_alt` | 21 |
| 79 | `damage_rocket_airsupport` | 0 |
| 80 | `damage_skip` | 14 |
| 81 | `damage_skip_avia` | 14 |
| 82 | `damage_skip_alt` | 0 |
| 83 | `damage_skip_airsupport` | 0 |
| 84 | `damage_wave` | 0 |
| 85 | `damage_charge_laser` | 0 |
| 86 | `damage_pulse_laser` | 0 |
| 87 | `damage_axis_laser` | 0 |
| 88 | `damage_phaser_laser` | 627 |
| 89 | `damage_phaser_laser_splash` | 343 |
| 90 | `damage_event_1` | 0 |
| 91 | `damage_event_2` | 3 |
| 92 | `damage_event_3` | 0 |
| 93 | `damage_adbomb` | 25 |
| 94 | `damage_missile` | 405 |
| 95 | `damage_shields` | 2075 |
| 96 | `fires` | 988 |
| 97 | `floods` | 441 |
| 98 | `crits` | 214 |
| 99 | `citadels` | 126 |
| 100 | `module_crits_artillery` | 70 |
| 101 | `module_crits_torpedo_tube` | 80 |
| 102 | `module_crits_atba` | 0 |
| 103 | `module_crits_air_defense` | 0 |
| 104 | `module_crits_engine` | 61 |
| 105 | `module_crits_steering_gear` | 42 |
| 106 | `module_crits_pinger` | 14 |
| 107 | `module_breaks_artillery` | 0 |
| 108 | `module_breaks_torpedo_tube` | 6 |
| 109 | `module_breaks_atba` | 80 |
| 110 | `module_breaks_air_defense` | 323 |
| 111 | `module_breaks_depth_charge` | 0 |
| 112 | `scouts_total_killed` | 4 |
| 113 | `sfighters_total_killed` | 29 |
| 114 | `fighters_total_killed` | 78 |
| 115 | `fighters_total_killed_avia` | 57 |
| 116 | `fighters_total_killed_alt` | 26 |
| 117 | `fighters_total_killed_airsupport` | 0 |
| 118 | `bombers_total_killed` | 115 |
| 119 | `bombers_total_killed_avia` | 56 |
| 120 | `bombers_total_killed_alt` | 17 |
| 121 | `bombers_total_killed_airsupport` | 42 |
| 122 | `tbombers_total_killed` | 60 |
| 123 | `tbombers_total_killed_avia` | 60 |
| 124 | `tbombers_total_killed_alt` | 0 |
| 125 | `tbombers_total_killed_airsupport` | 0 |
| 126 | `skipbombers_total_killed` | 20 |
| 127 | `skipbombers_total_killed_avia` | 20 |
| 128 | `skipbombers_total_killed_alt` | 0 |
| 129 | `skipbombers_total_killed_airsupport` | 0 |
| 130 | `planes_killed_by_ship` | 229 |
| 131 | `planes_killed_by_scouts` | 0 |
| 132 | `planes_killed_by_fighters` | 0 |
| 133 | `planes_killed_by_bombers` | 0 |
| 134 | `planes_killed_by_tbombers` | 0 |
| 135 | `planes_killed_by_sfighters` | 12 |
| 136 | `planes_killed_by_skipbombers` | 0 |
| 137 | `sfighters_killed_by_ship` | 28 |
| 138 | `sfighters_killed_by_fighters` | 0 |
| 139 | `sfighters_killed_by_bombers` | 0 |
| 140 | `sfighters_killed_by_tbombers` | 0 |
| 141 | `sfighters_killed_by_sfighters` | 2 |
| 142 | `sfighters_killed_by_scouts` | 0 |
| 143 | `sfighters_killed_by_skipbombers` | 0 |
| 144 | `scouts_killed_by_ship` | 4 |
| 145 | `scouts_killed_by_fighters` | 0 |
| 146 | `scouts_killed_by_bombers` | 0 |
| 147 | `scouts_killed_by_tbombers` | 0 |
| 148 | `scouts_killed_by_sfighters` | 0 |
| 149 | `scouts_killed_by_scouts` | 0 |
| 150 | `scouts_killed_by_skipbombers` | 0 |
| 151 | `fighters_killed_by_ship` | 78 |
| 152 | `fighters_killed_by_ship_avia` | 57 |
| 153 | `fighters_killed_by_ship_alt` | 26 |
| 154 | `fighters_killed_by_ship_airsupport` | 0 |
| 155 | `fighters_killed_by_fighters` | 0 |
| 156 | `fighters_killed_by_fighters_avia` | 0 |
| 157 | `fighters_killed_by_fighters_alt` | 0 |
| 158 | `fighters_killed_by_fighters_airsupport` | 0 |
| 159 | `fighters_killed_by_bombers` | 0 |
| 160 | `fighters_killed_by_tbombers` | 0 |
| 161 | `fighters_killed_by_sfighters` | 1 |
| 162 | `fighters_killed_by_sfighters_avia` | 1 |
| 163 | `fighters_killed_by_sfighters_alt` | 0 |
| 164 | `fighters_killed_by_sfighters_airsupport` | 0 |
| 165 | `fighters_killed_by_scouts` | 0 |
| 166 | `fighters_killed_by_skipbombers` | 0 |
| 167 | `bombers_killed_by_ship` | 111 |
| 168 | `bombers_killed_by_ship_avia` | 54 |
| 169 | `bombers_killed_by_ship_alt` | 17 |
| 170 | `bombers_killed_by_ship_airsupport` | 40 |
| 171 | `bombers_killed_by_fighters` | 0 |
| 172 | `bombers_killed_by_fighters_avia` | 0 |
| 173 | `bombers_killed_by_fighters_alt` | 0 |
| 174 | `bombers_killed_by_fighters_airsupport` | 0 |
| 175 | `bombers_killed_by_bombers` | 0 |
| 176 | `bombers_killed_by_tbombers` | 0 |
| 177 | `bombers_killed_by_sfighters` | 7 |
| 178 | `bombers_killed_by_sfighters_avia` | 3 |
| 179 | `bombers_killed_by_sfighters_alt` | 0 |
| 180 | `bombers_killed_by_sfighters_airsupport` | 4 |
| 181 | `bombers_killed_by_scouts` | 0 |
| 182 | `bombers_killed_by_skipbombers` | 0 |
| 183 | `tbombers_killed_by_ship` | 59 |
| 184 | `tbombers_killed_by_ship_avia` | 59 |
| 185 | `tbombers_killed_by_ship_alt` | 0 |
| 186 | `tbombers_killed_by_ship_airsupport` | 0 |
| 187 | `tbombers_killed_by_fighters` | 0 |
| 188 | `tbombers_killed_by_fighters_avia` | 0 |
| 189 | `tbombers_killed_by_fighters_alt` | 0 |
| 190 | `tbombers_killed_by_fighters_airsupport` | 0 |
| 191 | `tbombers_killed_by_bombers` | 0 |
| 192 | `tbombers_killed_by_tbombers` | 0 |
| 193 | `tbombers_killed_by_sfighters` | 5 |
| 194 | `tbombers_killed_by_sfighters_avia` | 5 |
| 195 | `tbombers_killed_by_sfighters_alt` | 0 |
| 196 | `tbombers_killed_by_sfighters_airsupport` | 0 |
| 197 | `tbombers_killed_by_scouts` | 0 |
| 198 | `tbombers_killed_by_skipbombers` | 0 |
| 199 | `skipbombers_killed_by_ship` | 20 |
| 200 | `skipbombers_killed_by_ship_avia` | 20 |
| 201 | `skipbombers_killed_by_ship_alt` | 0 |
| 202 | `skipbombers_killed_by_ship_airsupport` | 0 |
| 203 | `skipbombers_killed_by_fighters` | 0 |
| 204 | `skipbombers_killed_by_fighters_avia` | 0 |
| 205 | `skipbombers_killed_by_fighters_alt` | 0 |
| 206 | `skipbombers_killed_by_fighters_airsupport` | 0 |
| 207 | `skipbombers_killed_by_bombers` | 0 |
| 208 | `skipbombers_killed_by_tbombers` | 0 |
| 209 | `skipbombers_killed_by_sfighters` | 1 |
| 210 | `skipbombers_killed_by_sfighters_avia` | 1 |
| 211 | `skipbombers_killed_by_sfighters_alt` | 0 |
| 212 | `skipbombers_killed_by_sfighters_airsupport` | 0 |
| 213 | `skipbombers_killed_by_scouts` | 0 |
| 214 | `skipbombers_killed_by_skipbombers` | 0 |
| 215 | `planes_killed` | 228 |
| 216 | `ship_killed` | 956 |
| 217 | `damage_fighters_const` | 120 |
| 218 | `damage_bombers_const` | 255 |
| 219 | `damage_tbombers_const` | 73 |
| 220 | `damage_skipbombers_const` | 27 |
| 221 | `damage_abilityplanes_const` | 0 |
| 222 | `damage_fighters_bubble` | 27 |
| 223 | `damage_bombers_bubble` | 77 |
| 224 | `damage_tbombers_bubble` | 47 |
| 225 | `damage_skipbombers_bubble` | 12 |
| 226 | `damage_abilityplanes_bubble` | 0 |
| 227 | `damage_fighters_alt_const` | 32 |
| 228 | `damage_bombers_alt_const` | 25 |
| 229 | `damage_tbombers_alt_const` | 0 |
| 230 | `damage_skipbombers_alt_const` | 0 |
| 231 | `damage_fighters_alt_bubble` | 9 |
| 232 | `damage_bombers_alt_bubble` | 15 |
| 233 | `damage_tbombers_alt_bubble` | 0 |
| 234 | `damage_skipbombers_alt_bubble` | 0 |
| 235 | `damage_airdefense` | 404 |
| 236 | `damage_planes_by_plane` | 17 |
| 237 | `scouting_damage` | 1446 |

## 附录 C：15.10 相对 14.8 的字段变化

`playersPublicInfo`（498 → 550，净增 52）：

- 净增 52 = 插入 55 - 删除 3。
- 在 415 之前插入 17 项、删除 3 项旧活动字段（净 +14）：
  - 插入：`shots_missile`、`shots_phaser_laser`、`shots_phaser_laser_splash`、`hits_missile`、`hits_phaser_laser_splash`、`received_hits_phaser_laser`、`received_hits_phaser_laser_splash`、`received_hits_missile`、`damage_phaser_laser_splash`、`damage_event_3`、`damage_missile`、`received_damage_event_3`、`received_damage_phaser_laser`、`received_damage_phaser_laser_splash`、`received_damage_missile`、`damage_shields`、`received_damage_shield`。
  - 删除：`hits_tpd_photon`、`damage_tpd_photon`、`received_damage_tpd_photon`。
- 末尾追加 38 项：35 个 `victory_points_*`（占领/击杀/护送/保护等），加 `RIBBON_ASSIST`、`RIBBON_MISSILE`、`SHOT_DOWN_MISSILE`。
- 因为插入/删除区在 415 之前，`raw_exp`/`exp`/`damage` 等下标整体后移 14：498 版的 401/402/424 变成 415/416/438。

`privateDataList`（53 → 56）：追加 `statist_achievements`、`task_rewards`、`narrative_campaign_progress`，前 53 项下标不变。

`commonList` 仍为 18 项，未变。
