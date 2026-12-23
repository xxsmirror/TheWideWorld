# docs/spec.md — 派工单（Slice 1）

> **需求规格、核心数据协议、切片任务清单与验收标准**

## Slice 1：单郡宏观闭环最小试验场

### 目标

1. 实现单个郡县的季度推演函数：
   `step(state: &CountyState, weather_bp: i64, tax_grain_bp: i64) -> CountyState`
2. 实现 100 年（400 季度）周期旱灾风洞 CLI（`crates/sim_cli`）。

### 状态结构 `CountyState`（9 个 `i64` 字段）

| 字段 | 含义 |
|------|------|
| `peasants` | 百姓人口 |
| `garrison` | 官府驻军 |
| `bandits` | 山贼人口 |
| `grain_civil` | 百姓存粮 |
| `grain_gov` | 官府存粮 |
| `silver_civil` | 百姓白银 |
| `silver_gov` | 官府白银 |
| `silver_bandit` | 山贼白银 |
| `unrest_bp` | 不满度（万分比，`10_000` = `100%`） |

### 固定常数

| 常数 | 值 | 含义 |
|------|----|------|
| `K_LAND` | `10_000` | 土地承载上限（人口） |
| `BASE_YIELD` | `150` | 单农夫基准粮产 |
| `RATION_CIVIL` | `100` | 单百姓季度口粮 |
| `RATION_SOLDIER` | `150` | 单官兵季度口粮 |
| `PAY_SOLDIER` | `40` | 单官兵季度军饷（白银） |
| `GRAIN_SPOIL_BP` | `800` | 存粮季度自然损耗（8%） |
| `TAX_SILVER_BP` | `500` | 白银税率（5%） |
| `GOV_SPEND_BP` | `500` | 官府采买回流比例（5%） |

### 单季度结算（7 步，严格顺序，全程 `i64`，先乘后除，向下取整）

记 `p = peasants`, `g = garrison`, `b = bandits`，
`gc = grain_civil`, `gg = grain_gov`，
`sc = silver_civil`, `sg = silver_gov`, `sb = silver_bandit`,
`u = unrest_bp`。

#### (1) 粮食生产

```
eff_farmers   = min(p, K_LAND)
sec_loss_bp   = 6000 * b / (b + 1000)           // b=0 时为 0
sec_factor_bp = 10_000 - sec_loss_bp
gross_yield   = (eff_farmers * BASE_YIELD * weather_bp / 10_000) * sec_factor_bp / 10_000
```

#### (2) 征税与财政回流

- **粮税**：`tax_grain = gross_yield * tax_grain_bp / 10_000`；
  `gc += gross_yield - tax_grain`；`gg += tax_grain`。
- **银税**：`tax_silver = sc * TAX_SILVER_BP / 10_000`；
  `sc -= tax_silver`；`sg += tax_silver`。
- **官府采买回流**：`gov_spend = sg * GOV_SPEND_BP / 10_000`；
  `sg -= gov_spend`；`sc += gov_spend`。
- **军饷**：`pay_due = g * PAY_SOLDIER`；`pay_actual = min(sg, pay_due)`；
  `sg -= pay_actual`；`sc += pay_actual`。
  若 `pay_due > 0 && pay_actual < pay_due`：
  `unpaid_bp = (pay_due - pay_actual) * 10_000 / pay_due`，
  `desert_g = g * unpaid_bp * 1000 / (10_000 * 10_000)`，
  `g -= desert_g`；`b += desert_g`。

#### (3) 山贼劫掠与官府剿匪

- **劫掠**（`b > 0 && p > 0`，否则全部为 0）：
  `raid_bp = min(1500, b * 10_000 / (p + g * 8 + 1000))`，
  `stolen_grain = gc * raid_bp / 10_000`，
  `stolen_silver = sc * raid_bp / 10_000`，
  `gc -= stolen_grain`；`sc -= stolen_silver`；`sb += stolen_silver`。
- **剿匪**（`g > 0 && b > 0`）：
  `bandit_loss = min(b * 2500 / 10_000, g * 4000 / 10_000)`，
  若 `bandit_loss == 0 && g >= b`，则 `bandit_loss = 1`（正规军占优时清尾保底剿灭 1 人，防止整数截断导致 1~3 个山贼永远杀不死），
  `garrison_loss = min(g * 1000 / 10_000, b * 400 / 10_000)`，
  `recovered_silver = sb * bandit_loss / b`，
  `b -= bandit_loss`；`g -= garrison_loss`；
  `sb -= recovered_silver`；`sg += recovered_silver`。

#### (4) 粮食消耗与饥荒斜坡泄压

- **官兵吃粮**：`gov_need = g * RATION_SOLDIER`。
  若 `gg >= gov_need`：`gg -= gov_need`。
  否则（`gov_need > 0`）：`shortfall_bp = (gov_need - gg) * 10_000 / gov_need`，
  `gg = 0`，
  `starve_desert = g * shortfall_bp * 2000 / (10_000 * 10_000)`，
  `g -= starve_desert`；`b += starve_desert`。
- **百姓吃粮**：`civil_need = p * RATION_CIVIL`。
  若 `gc >= civil_need`：`gc -= civil_need`，`shortage_bp = 0`。
  否则（`civil_need > 0`）：`shortage_bp = (civil_need - gc) * 10_000 / civil_need`，
  `gc = 0`。
- **温饱分支**（`shortage_bp == 0`）：
  若 `p < K_LAND`：`births = p * 150 * (K_LAND - p) / (10_000 * K_LAND)`；
  若 `births == 0 && p >= 20` 则 `births = 1`（保底）；否则 `births = 0`。
  `reformed = b * 800 / 10_000`，`b -= reformed`，
  `p += reformed + births`，
  `u = max(0, u - 400)`。
- **缺粮分支**（`shortage_bp > 0`）：
  `turn_bandit = p * shortage_bp * 1200 / (10_000 * 10_000)`；
  若 `shortage_bp > 2500`：`deaths = p * (shortage_bp - 2500) * 600 / (10_000 * 10_000)`，
  否则 `deaths = 0`；
  `p = p - turn_bandit - deaths`，`b += turn_bandit`，
  `u = min(10_000, u + shortage_bp / 3)`。

#### (5) 山贼断粮消散

`bandit_need = b * RATION_CIVIL`。
若 `b > 0 && stolen_grain < bandit_need`：
`b_short_bp = (bandit_need - stolen_grain) * 10_000 / bandit_need`，
`b_starve = b * b_short_bp * 2000 / (10_000 * 10_000)`，
`b -= b_starve`。

#### (6) 官府补兵

`target_g = min(500, p * 500 / 10_000)`。
若 `g < target_g && gg > target_g * RATION_SOLDIER * 2 && sg > target_g * PAY_SOLDIER * 2`：
`recruit = min(target_g - g, 25, p / 20)`，
`p -= recruit`；`g += recruit`。

#### (7) 存粮自然损耗

`gc -= gc * GRAIN_SPOIL_BP / 10_000`，
`gg -= gg * GRAIN_SPOIL_BP / 10_000`。

### 黄金基准测试（Golden Benchmarks）

#### 用例 1：太平丰年（`weather_bp = 10_000`, `tax_grain_bp = 2_000`）

输入：`P=8000, G=400, B=100, GC=500_000, GG=200_000, SC=1_000_000, SG=500_000, SB=50_000, U=500`

精确输出：`P=8025, G=401, B=69, GC=548_576, GG=338_119, SC=985_453, SG=521_011, SB=43_536, U=100`

#### 用例 2：大旱重税危机（`weather_bp = 4_000`, `tax_grain_bp = 3_500`）

输入：`P=8000, G=400, B=200, GC=50_000, GG=200_000, SC=1_000_000, SG=500_000, SB=50_000, U=2000`

精确输出：`P=7267, G=392, B=586, GC=0, GG=269_008, SC=977_306, SG=523_048, SB=49_646, U=3977`

## 切片任务清单

| 切片 | 任务描述 | 涉及目录 | 验收标准 | 状态 |
|------|----------|----------|----------|------|
| S1 | 单郡宏观闭环最小试验场（`step` 推演 + 旱灾风洞 CLI） | `crates/sim_core`, `crates/sim_cli` | 黄金基准逐字段精确通过；不变量检查通过；clippy/test 全绿 | 未开始 |
| S2 | Agent Core v0.1 最小活人引擎 + 6 种大脑对照实验 + 3 项拔线测试 | `crates/sim_core`, `crates/sim_cli` | 确定性测试通过；3 项拔线测试全 PASS；clippy 零警告；`cargo run -p sim_cli -- lab` 完整输出 | 已完成 |
| S3 | chronicle 五十年随机社会压力测试 + 史官小传 + 种子控制（`chronicle.rs` + `chronicle [--seed]` 子命令） | `crates/sim_core`, `crates/sim_cli` | 确定性/发散/50 年不变量 3 测试全绿；白银守恒；clippy 零警告；`chronicle --seed 1/2` 完整输出 | 已完成 |

## 验收标准

- [x] 功能验收：`step` 季度推演函数按 7 步顺序结算（实现待落地）
- [x] 测试验收：`cargo clippy --all-targets -- -D warnings` 与 `cargo test` 全部通过
- [x] 文档验收：`docs/spec.md`、`docs/rules/10-architecture.md`、`docs/rules/30-testing.md` 定稿
- [ ] 安全验收：<!-- TODO -->

## Slice 2：Agent Core v0.1 最小活人引擎

### 目标

在不破坏 Slice 1 宏观单郡代码的前提下，落地一套干净、通用、数据驱动的最小人物大脑引擎 `agent_v01`，并用命令行运行"同一危机、6 种大脑"对照实验以及 3 项自动拔线测试。

### 核心数据协议

#### 观察与解释分离（InfoCard）

每个人物维护有限的 `info_space: Vec<InfoCard>`。每张 InfoCard 把客观观察 `ObservationKind` 和主观解释 `InterpretationKind` 彻底拆开：

| ObservationKind | 含义 | 正确解释 | 错误解释 |
|---|---|---|---|
| NightGrainTransfer | 深夜运粮 | SecretDefensePrep（秘密备战） | GovStealingGrain（官府盗粮） |
| TaxHikeInDrought | 灾年加税 | StateHardship（朝廷难处） | Tyranny（暴政失德） |
| AllyDetained | 同袍被押 | StateHardship（朝廷难处） | Tyranny（暴政失德） |
| CostlySincerity | 高代价护民 | GenuineAlly（真诚可托） | ExploitableChaos（混乱可乘） |
| PublicRebelSignal | 公开抗税呼声 | GenuineAlly（真诚可托） | ExploitableChaos（混乱可乘） |

InfoCard 字段：`observation`、`interpretation: Option<InterpretationKind>`、`source_id`、`confidence_bp`、`freshness`、`is_correct`。

#### 纯数据驱动观念（IdeaDef）

观念通过 3 个数据接口接入引擎：

- `normative_barrier_mods: BTreeMap<ActionKind, i64>`：修改某类行动的规范心理门槛（负值=降低门槛=增加收益）
- `interp_prior_mods: BTreeMap<(ObservationKind, InterpretationKind), i64>`：调整同一观察下不同解释的先验倾向权重
- `collective_signal_weight: i64`：决定人物从公开信号中推导出主观集体支持预期的敏感度

观念状态分 `Heard`（听过，仅 30% 权重）和 `Internalized`（内化，100% 权重）。

#### 通用机制封装

- **两项正交脑力**：`insight: i64`（洞察 0..=100，决定解释准度）、`acumen: i64`（谋略 0..=100，决定能否匹配多步招式及做 1 步对手预演）
- **三根绳**：动态目的 `Goal`、稀疏核心承诺 `commitments: Vec<Commitment>`（非补偿性锁）、有向关系 `hope/grievance/warmth/fear`
- **退路**：`exit_alternative: i64`（0..=100）
- **防御心态**：`defense_level: i64`（带滞后性，高防御增加信任类动作社交成本）

#### 统一算账公式

```
net_score = goal_gain - physical_risk - social_cost - identity_cost
```

- `goal_gain = 100 * goal_alignment / 100 + collective_support_bonus + idea_normative_mods`
- `physical_risk`：基础风险，洞察力降低查证风险，低谋略者执行复杂招式额外 +30，高谋略者做对手预演调整风险
- `social_cost`：基础社交成本 + 关系修正 + 防御修正
- `identity_cost`：基础身份成本，违反承诺 = i64::MAX（非补偿性锁）

### 6 种大脑对照实验

6 名底色完全不同的纯参数角色，全部用通用结构体初始化，零专属逻辑：

| 角色 | 洞察 | 谋略 | 目标 | 承诺 | 退路 | 防御 | 关键行为 |
|---|---|---|---|---|---|---|---|
| 甲 | 88 | 25 | 护亲 | 护家 | 10 | 30 | 看穿真相但无退路，首要护亲 |
| 乙 | 30 | 88 | 夺权 | 无 | 70 | 20 | 未必看准真相，擅长招式借乱套利 |
| 丙 | 90 | 85 | 持正 | 无 | 80 | 10 | 看清全局，用最小杠杆投石 |
| 丁 | 55 | 50 | 持正 | 不害无辜+不背同袍 | 40 | 30 | 承诺锁拦截违背底线选项 |
| 戊 | 60 | 40 | 求存 | 无 | 30 | 85 | 高防御，信任缓慢撬动 |
| 己 | 50 | 30 | 破序 | 无 | 20 | 40 | 内化"王侯将相"，撬动门槛+滤镜+集体预期 |

### 3 项拔线测试

1. **拔线 1**：甲洞察力 88→20，验证同一观察产生不同解释导致行动分叉
2. **拔线 2**：己观念内化开/关 + 公开信号开/关，验证三种状态下行动差异
3. **拔线 3**：乙谋略 88→20，验证高谋略者靠招式库与对手预演避开反噬

### 验收标准

- [x] 确定性：`test_agent_v01_deterministic` 跑两遍逐字段完全一致
- [x] 拔线测试：3 项全部 PASS
- [x] clippy 零警告
- [x] cargo test 全绿（9 个测试）
- [x] `cargo run -p sim_cli -- lab` 完整输出
- [x] Slice 1 原有测试不破坏

## Slice 2B：world 十年郡县纪事（活人大脑接进青云郡）

### 目标

在不破坏 Slice 1（`cargo run -p sim_cli` 百年风洞及两个手算黄金基准测试）与 Slice 2（`lab` 子命令）的前提下，新增 `crates/sim_core/src/world_drama.rs`（纯整数、零浮点、零 `HashMap`、零角色名/ID 硬编码）与命令行子命令 `cargo run -p sim_cli -- world`，输出普通人一眼能读懂的大白话《青云郡十年纪事》。

### 核心数据协议

- `InfoCard` 存放在 `BTreeMap<(ObsKind, u64), InfoCard>`，天然按 `(观察类型, 对象ID)` 去重，软上限 16 张，超限删最旧 `tick`。
- 每季 `prune_stale(tick)`：删除 `tick - card.tick > 1` 的宏观过期卡片（`DroughtShortage`/`BanditSurge`/`CityDefenseLow`/`TaxHikeInDrought`/`PublicRebelSignal`），并把 `rumor_cooldown` 各项减 1。
- `Rel { hope, grievance, warmth, fear }`，缺失默认 `{20, 0, 0, 10}`。
- 连续解释打分 `interpret(actor, obs, true_like, bias, crisis_plausibility)`：
  - `true_score = 20 + insight*7/10`，`bias_score = 25 + (100-insight)*6/10`；
  - `CostlySincerity`: `bias += defense*5/10`；`RumorPlotting`: `bias += power*3/10 + crisis_plausibility`, `true += insight*2/10`；
  - `TaxHikeInDrought`: `role==Governor` 则 `true += 20`，`famine_trauma` 则 `bias += 35`；
  - 遍历观念 `mult = Internalized?2:1`，`true += mods[(obs,true_like)]*mult/2`，`bias += mods[(obs,bias)]*mult/2`；
  - `bias>truth` 返回 `(bias,false,clamp(5000+(bias-truth)*80,4500,9500))`，否则 `(true_like,true,clamp(5000+(truth-bias)*80,4500,9800))`。
- 集体预期 `update_collective_support`：从 1000 起，`PublicRebelSignal` RisingRevolt +2000 否则 +800，`BanditSurge` RisingRevolt +2500 否则 +1000，`DroughtShortage && SevereFamine` +1000，`base>=3000` 累加所有 `Internalized` 观念 `signal_w`，最后 `clamp(0,10_000)`。
- 1 步主观对手预演 `preview_target`：仅 `acumen>=70` 启用，读 `perceived_insight` 与 `get_rel`。

### 纯数据驱动观念（3 接口）

| 观念 | barrier | interp | signal_w |
|------|---------|--------|----------|
| `PeopleFirst`（民为贵） | `OpenGranary:-30, TaxAndHoard:+25, AdviseRelief:-25, HelpCivilians:-20, FleeWithSilver:+30, SurrenderCity:+20` | `(TaxHikeInDrought,Tyranny):+35, (DroughtShortage,SevereFamine):+25` | 1000 |
| `KingSeed`（王侯将相宁有种乎） | `LeadUprising:-55, TaxAndHoard:+15, SurrenderCity:+20` | `(TaxHikeInDrought,Tyranny):+40, (PublicRebelSignal,RisingRevolt):+45` | 2500 |

`idea_barrier_mod(actor, action)`：`Internalized` 全额，`Heard` 取 `mod/3`（向零截断）。

### 统一动作评估 `evaluate`

`net = gain - risk - social - identity`，按 `(net, gain, kind_str)` 降序取第 1 名主选、第 2 名次选；带 `blocked_by` 的候选只记录日志供展示，不参与主选。快捷条件：`has_drought`、`has_bandit_surge`、`civil_low = grain_civil < peasants*120`。动作覆盖：掌权者（`NormalTax`/`TaxAndHoard`/`OpenGranary`/`DetainSuspect`/`ReleaseForDeal`/`FleeWithSilver`/`SurrenderCity`）、朝堂军伍（`AdviseRelief`/`HelpCivilians`/`FrameRival`/`SellOutComrade`/`RescueAlly`/`DesperateCharge`/`Retreat`）、入狱复仇（`VengefulEscapeStrike`）、起义首领（`LeadUprising`），以及人人可选的 `Wait`。

### 两阶段结算与一致护栏

第 90~99 年共 40 季，前 12 季 `weather_bp=5500`、后 28 季 `10_000`。阶段 1 按 ID `1..=6` 只读评估存活且非 `Exile`/`Fled` 者；阶段 2 按 ID 顺序执行（被下狱者跳过非 `VengefulEscapeStrike` 动作，`FrameRival` 跳过已入狱目标，`SellOutComrade` 跳过已掌权/已出狱目标）。末尾调用 Slice 1 `step`，再检查围城掉城防（`bandits >= max(160, garrison*2) && unrest_bp>=5500 && rebel_rally` 时掉 `min(45,(bandits-garrison)*22/max(1,garrison))`，归零破城易主、大赦天牢、开仓半数、收编流民），最后断言白银守恒 `silver_civil+silver_gov+silver_bandit+escaped_silver_total == 1_550_000`。

### 初始数据

沿用 Slice 1 第 89 年末状态：`P=2738, G=136, B=0, GC=553_269, GG=627_196, SC=843_833, SG=706_167, SB=0, U=0`，`city_def=100`。6 名纯参数角色（陆严/陆沉/沈默/谢铮/秦霜/韩烈）与初始关系、主观认知均按规格硬编码为纯参数，零剧情专属逻辑。

### 黄金验收测试

`test_world_drama_golden_and_silver_conserved`：连跑两遍逐字段一致；每季白银严格等于 `1_550_000`；第 99 年末 `peasants=2961, garrison=148, bandits=0, grain_civil=533_897, grain_gov=659_353, silver_civil=831_590, silver_gov=718_410, silver_bandit=0, unrest_bp=0, city_def=100`；`陆严.alive==false`、`陆沉.role==Exile` 且带疤 `"弑父/弑主之疤"`、`沈默.role==Governor` 且 `rep_people==-28`、`谢铮.defense==0`、`秦霜.defense==0` 且 `rep_people==100`。

### 验收标准

- [x] `cargo clippy --workspace --all-targets -- -D warnings` 零警告
- [x] `cargo test --workspace` 全绿（含 Slice 1 + Slice 2 + 新黄金测试）
- [x] `cargo run -p sim_cli -- world` 完整输出《青云郡十年纪事》
- [x] Slice 1 / Slice 2 原有代码与测试不破坏

## Slice 3：chronicle 五十年随机社会压力测试 + 史官小传 + 种子控制

### 目标

在不破坏 Slice 1（`cargo run -p sim_cli`）、`lab` 与 `world` 的前提下，新增 `crates/sim_core/src/chronicle.rs`（纯整数、零浮点、零 `HashMap`、零角色名/ID 硬编码、零第三方新依赖）与命令行子命令 `cargo run -p sim_cli -- chronicle --seed <N>`（省略 `--seed` 默认 `1`），模拟 26~30 名随机活跃人物在青云郡 50 年（200 季度）的生老病死、代际传承、思潮传播与王朝兴衰，输出普通人一眼能看懂的《五十年压力体检单》《青云郡五十年大事年表》《三位风云人物小传》。

### 确定性随机数 SplitMix64（内联，不引入 rand）

- `Rng { state: u64 }`，`state` 初始为 `seed`；`next_u64`：
  `state = state.wrapping_add(0x9E37_79B9_7F4A_7C15)`；
  `z = state; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9)`；
  `z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB)`；返回 `z ^ (z >> 31)`。
- `range_i64(lo, hi_inclusive)`：`lo + (next_u64() % (hi - lo + 1))`。
- `chance_bp(bp)`：`(next_u64() % 10_000) < bp as u64`。

### 纯数据驱动观念（含互斥规则）

| 观念 | barrier | signal_w | 互斥 |
|------|---------|----------|------|
| `PeopleFirst`（民为贵） | `OpenGranary:-35, TaxAndHoard:+25, FleeWithSilver:+30, GentryRelief:-30, GentryHoard:+30` | 1000 | 无 |
| `KingSeed`（王侯将相宁有种乎） | `LeadUprising:-50, TaxAndHoard:+15, StrikeTyrant:-25` | 2500 | `OrderFirst` |
| `OrderFirst`（纲常为重） | `LeadUprising:+40, StrikeTyrant:+30, TaxAndHoard:-15` | 0 | `KingSeed` |

- 互斥约束：已持有对立观念者不得接受新观念；内化某观念自动清除互斥的 `Heard` 观念。
- 思潮沿温情边传播：每年第 2 季，持有观念者对 `warmth>=35` 的存活熟人有 `1200bp` 概率传播；`无 -> Heard`，旱灾或民怨 `>=2500` 时 `Heard -> Internalized` 并记入生平。

### 随机人物生成与代际新陈代谢

- 姓氏池 18 个、名字池 30 个（生成时尽量避免与已有全名重复，最多重试 12 次）。
- 身份 `Role`：`Governor`(rank5)/`Advisor`(rank3)/`Officer`(rank3)/`Gentry`(rank3)/`Clerk`(rank1)/`Wanderer`(rank1)/`Rebel`(rank2)/`Exile`/`Fled`。
- 初始第 1 年生成 27 人：1 郡守 + 3 幕僚 + 3 书吏 + 5 军将 + 5 乡绅 + 10 游侠/寒士；年龄 20~50 岁（以季度 `age_q` 计，岁数始终 `age_q/4`）；每人随机连结 3~5 条稀疏关系 `Rel{hope,grievance,warmth,fear}`。
- 身份微调（统计倾向）：`Officer` 武勇 +18（钳制 45..=95）、军望 +20；`Advisor`/`Clerk` 谋略 +12、洞察 +10（35..=95）；`Gentry`/`Governor` 权贵声望 +25。约 30% 带 1 条核心承诺，约 42% 初始带 1 条观念。
- 衰老病逝：每季 `age_q+=1`；`>=78` 必逝，`>=55` 每季病逝概率 `min(2000,(age_y-54)*90)` bp。郡守病逝按合法性公式 `rank*25+rep_elites/2+rep_army/2+power/3+acumen/4` 降序（同分按 ID 升序）继任。
- 新人补位与跨代血仇：活跃在世 `<26` 时按缺口补生 18~25 岁新人，连结 2~3 条稀疏关系；45% 作为年长者（`>=38` 岁）后人/门生登场（继承姓氏、`warmth=75`、继承其对存活大仇人 `grievance>=70` 80% 的仇恨）。

### 50 年动态天时周期（宏观初始 `P=5500,G=260,B=40,GC=350000,GG=350000,SC=950000,SG=580000,SB=20000,U=300`，总白银 `1_550_000`）

- 前 12 季平稳；之后非旱非恢复、每年第 1 季 40% 概率爆发持续 10~14 季大旱（`weather_bp=4800`）；大旱结束强制进入 28~48 季恢复期（平年 10000，20% 丰年 10500）。大旱开始/结束各记年表并重置 `acted_in_drought` 与 `hoard_logged_in_drought`。

### 核心互动要点

- 郡守施政：高确信密报下狱候审（`hope=0,grievance+45`，出狱 12 季保护）；城防危急（`city_def<=40` 且有义军）按 `survival+acumen/2-dignity>40` 且无 `ProtectCommoners` 则 55% 卷官库 1/4 白银潜逃（守恒）否则开城献降（义军登基 `"X氏新政"`、开仓半数、`honeymoon_q=8`）；旱年按"收益减阻力"比 `加税保仓(28%)` 与 `减税开仓(12%+放粮 min(GG/4,130000))`，蜜月期优先轻税。
- 狱中劫狱/越狱复仇：羁押 `>=2` 季，重情非独狼同伴可劫狱获救；否则 `hope<=10 && grievance>=80` 且谋略武勇达标则越狱刺杀（成则流亡带疤 `"越狱弑上"`，败则伏诛）；满 5 季获释并 12 季保护。
- 朝堂构陷：高谋略高权欲无 `NeverBetray` 的书吏/幕僚动乱时 1 步预演构陷政敌，被识破则反遭下狱。
- 乡绅灾年抉择：散私粮施粥（降民怨涨民望、`defense>=45` 熟人 `-18`/`warmth+25`）或囤粮居奇（每轮年表最多精选 2 条）。
- 游侠刺恶/寒士起义：高武勇游侠民怨 `>=2500` 时刺恶官/仇敌（成震动全郡，败入狱 12 季冷静期）；无义军且 `bandits>=150 && unrest>=3800` 时按 `charisma/2+support/120+power/3-(45+LeadUprising修正)>=52` 涌现新义军首领；平年 `bandits<35 && unrest<1500` 自动蛰伏。
- 围城/绝境冲阵/破城易主：义军 `bandits>=max(180,garrison*16/10) && unrest>=5000` 围城掉城防 `min(40,(bandits-garrison)*22/max(1,garrison))`；城防 `<=35%` 高武勇军将冲阵（武勇高出 `>=5` 阵斩首领保城，否则殉城）；城防归零破城易主、大赦、开仓半数、`honeymoon_q=8`。
- 每季末尾调用 Slice 1 `step`，严格校验白银守恒。

### 大白话史官输出（3 块）

1. 《五十年压力体检单》（Seed N）：旱灾轮数、围城、绝境冲阵、逃官卷银次数与金额、改朝换代次数与最终政权、人口最低/最高/最终、山贼峰值、累计登场/逝去、白银守恒 `PASS`。
2. 《青云郡五十年大事年表》：按年份顺序列出核心转折点。
3. 《三位风云人物小传》：按 `drama_score` 取前 3，逐位打印 `姓名|生死与岁数|洞察/谋略/武勇|内化观念|民望|疤痕` 并按年份列出完整人生节点。

### 自动化单元测试

- `test_chronicle_deterministic_same_seed`：同 seed=1 连跑两遍，宏观/年表/文本/前三小传逐字一致。
- `test_chronicle_different_seeds_diverge`：seed=1 与 seed=2 年表或最终状态不同。
- `test_chronicle_50y_stress_invariants`：seed=1..=5 共 5 个 50 年宇宙（1000 季度），每季白银绝对守恒 `==1_550_000`、无互斥观念并存、最终人口 `>500`、至少 3 位小传。

### 验收标准

- [x] `cargo clippy --workspace --all-targets -- -D warnings` 零警告
- [x] `cargo test --workspace` 全绿（Slice 1 + Slice 2 + Slice 2B + 3 个新 chronicle 测试）
- [x] `cargo run -p sim_cli -- chronicle --seed 1` / `--seed 2` 完整输出三块大白话史官报告
- [x] Slice 1 / Slice 2 / world 原有代码与测试不破坏


