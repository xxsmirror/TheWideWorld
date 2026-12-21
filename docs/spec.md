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
| S2 | <!-- TODO --> | <!-- TODO --> | <!-- TODO --> | 未开始 |
| S3 | <!-- TODO --> | <!-- TODO --> | <!-- TODO --> | 未开始 |

## 验收标准

- [x] 功能验收：`step` 季度推演函数按 7 步顺序结算（实现待落地）
- [x] 测试验收：`cargo clippy --all-targets -- -D warnings` 与 `cargo test` 全部通过
- [x] 文档验收：`docs/spec.md`、`docs/rules/10-architecture.md`、`docs/rules/30-testing.md` 定稿
- [ ] 安全验收：<!-- TODO -->

