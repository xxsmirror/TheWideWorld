//! sim_core — 纯无头推演库（零 IO、零 UI、零数据库）。
//!
//! Slice 1 实现：单郡宏观闭环最小试验场。
//! 核心推演逻辑严格按 `docs/spec.md` 的 7 步整数公式实现。

// ============================================================================
// 固定常数
// ============================================================================

/// 土地承载上限（人口）
pub const K_LAND: i64 = 10_000;
/// 单农夫基准粮产
pub const BASE_YIELD: i64 = 150;
/// 单百姓季度口粮
pub const RATION_CIVIL: i64 = 100;
/// 单官兵季度口粮
pub const RATION_SOLDIER: i64 = 150;
/// 单官兵季度军饷（白银）
pub const PAY_SOLDIER: i64 = 40;
/// 存粮季度自然损耗（8%）
pub const GRAIN_SPOIL_BP: i64 = 800;
/// 白银税率（5%）
pub const TAX_SILVER_BP: i64 = 500;
/// 官府采买回流比例（5%）
pub const GOV_SPEND_BP: i64 = 500;

// ============================================================================
// 状态结构
// ============================================================================

/// 单郡宏观状态（9 个 i64 字段）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountyState {
    /// 百姓人口
    pub peasants: i64,
    /// 官府驻军
    pub garrison: i64,
    /// 山贼人口
    pub bandits: i64,
    /// 百姓存粮
    pub grain_civil: i64,
    /// 官府存粮
    pub grain_gov: i64,
    /// 百姓白银
    pub silver_civil: i64,
    /// 官府白银
    pub silver_gov: i64,
    /// 山贼白银
    pub silver_bandit: i64,
    /// 不满度（万分比，10_000 = 100%）
    pub unrest_bp: i64,
}

impl CountyState {
    /// 创建新的郡状态
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        peasants: i64,
        garrison: i64,
        bandits: i64,
        grain_civil: i64,
        grain_gov: i64,
        silver_civil: i64,
        silver_gov: i64,
        silver_bandit: i64,
        unrest_bp: i64,
    ) -> Self {
        Self {
            peasants,
            garrison,
            bandits,
            grain_civil,
            grain_gov,
            silver_civil,
            silver_gov,
            silver_bandit,
            unrest_bp,
        }
    }

    /// 计算白银总量
    pub fn total_silver(&self) -> i64 {
        self.silver_civil + self.silver_gov + self.silver_bandit
    }
}

// ============================================================================
// 不变量校验
// ============================================================================

/// 校验结算前后不变量是否保持
/// 
/// # 不变量
/// - 白银总量绝对守恒
/// - 所有数值非负
/// - unrest_bp 始终在 0..=10_000 区间
pub fn assert_invariants(before: &CountyState, after: &CountyState) -> bool {
    // 白银守恒
    if before.total_silver() != after.total_silver() {
        return false;
    }

    // 所有数值非负
    if after.peasants < 0 || after.garrison < 0 || after.bandits < 0
        || after.grain_civil < 0 || after.grain_gov < 0
        || after.silver_civil < 0 || after.silver_gov < 0
        || after.silver_bandit < 0 {
        return false;
    }

    // unrest_bp 区间
    if after.unrest_bp < 0 || after.unrest_bp > 10_000 {
        return false;
    }

    true
}


// ============================================================================
// 季度推演（7 步严格顺序）
// ============================================================================

/// 单季度推演函数
/// 
/// # 参数
/// - `state`: 当前郡状态
/// - `weather_bp`: 天时（万分比，10_000 = 100%）
/// - `tax_grain_bp`: 粮税率（万分比）
/// 
/// # 返回
/// 结算后的新状态
pub fn step(state: &CountyState, weather_bp: i64, tax_grain_bp: i64) -> CountyState {
    // 复制状态作为工作副本
    let mut s = state.clone();
    let p = s.peasants;
    let g = s.garrison;
    let b = s.bandits;
    let gc = s.grain_civil;
    let gg = s.grain_gov;
    let sc = s.silver_civil;
    let sg = s.silver_gov;
    let _sb = s.silver_bandit;
    let mut u = s.unrest_bp;

    // ========================================================================
    // (1) 粮食生产
    // ========================================================================
    let eff_farmers = std::cmp::min(p, K_LAND);
    let sec_loss_bp = if b > 0 { 6000 * b / (b + 1000) } else { 0 };
    let sec_factor_bp = 10_000 - sec_loss_bp;
    let gross_yield = (eff_farmers * BASE_YIELD * weather_bp / 10_000) * sec_factor_bp / 10_000;

    // ========================================================================
    // (2) 征税与财政回流
    // ========================================================================
    // 粮税
    let tax_grain = gross_yield * tax_grain_bp / 10_000;
    s.grain_civil = gc + gross_yield - tax_grain;
    s.grain_gov = gg + tax_grain;

    // 银税
    let tax_silver = sc * TAX_SILVER_BP / 10_000;
    s.silver_civil = sc - tax_silver;
    s.silver_gov = sg + tax_silver;

    // 官府采买回流
    let gov_spend = s.silver_gov * GOV_SPEND_BP / 10_000;
    s.silver_gov -= gov_spend;
    s.silver_civil += gov_spend;

    // 军饷
    let pay_due = g * PAY_SOLDIER;
    let pay_actual = std::cmp::min(s.silver_gov, pay_due);
    s.silver_gov -= pay_actual;
    s.silver_civil += pay_actual;

    // 欠饷逃兵
    if pay_due > 0 && pay_actual < pay_due {
        let unpaid_bp = (pay_due - pay_actual) * 10_000 / pay_due;
        let desert_g = g * unpaid_bp * 1000 / (10_000 * 10_000);
        s.garrison -= desert_g;
        s.bandits += desert_g;
    }

    // ========================================================================
    // (3) 山贼劫掠与官府剿匪
    // ========================================================================
    // 劫掠
    let (stolen_grain, _stolen_silver) = if b > 0 && p > 0 {
        let raid_bp = std::cmp::min(1500, b * 10_000 / (p + g * 8 + 1000));
        let stolen_grain = s.grain_civil * raid_bp / 10_000;
        let stolen_silver = s.silver_civil * raid_bp / 10_000;
        s.grain_civil -= stolen_grain;
        s.silver_civil -= stolen_silver;
        s.silver_bandit += stolen_silver;
        (stolen_grain, stolen_silver)
    } else {
        (0, 0)
    };

    // 剿匪
    if s.garrison > 0 && s.bandits > 0 {
        let mut bandit_loss = std::cmp::min(s.bandits * 2500 / 10_000, s.garrison * 4000 / 10_000);
        // 正规军占优时清尾保底：防止整数截断导致 1~3 个山贼永远杀不死
        if bandit_loss == 0 && s.garrison >= s.bandits {
            bandit_loss = 1;
        }
        let garrison_loss = std::cmp::min(s.garrison * 1000 / 10_000, s.bandits * 400 / 10_000);
        let recovered_silver = s.silver_bandit * bandit_loss / s.bandits;
        s.bandits -= bandit_loss;
        s.garrison -= garrison_loss;
        s.silver_bandit -= recovered_silver;
        s.silver_gov += recovered_silver;
    }

    // ========================================================================
    // (4) 粮食消耗与饥荒斜坡泄压
    // ========================================================================
    // 官兵吃粮
    let gov_need = s.garrison * RATION_SOLDIER;
    if s.grain_gov >= gov_need {
        s.grain_gov -= gov_need;
    } else if gov_need > 0 {
        let shortfall_bp = (gov_need - s.grain_gov) * 10_000 / gov_need;
        s.grain_gov = 0;
        let starve_desert = s.garrison * shortfall_bp * 2000 / (10_000 * 10_000);
        s.garrison -= starve_desert;
        s.bandits += starve_desert;
    }

    // 百姓吃粮
    let civil_need = s.peasants * RATION_CIVIL;
    let shortage_bp = if s.grain_civil >= civil_need {
        s.grain_civil -= civil_need;
        0
    } else if civil_need > 0 {
        let shortage_bp = (civil_need - s.grain_civil) * 10_000 / civil_need;
        s.grain_civil = 0;
        shortage_bp
    } else {
        0
    };

    // 温饱/缺粮分支
    if shortage_bp == 0 {
        // 温饱分支
        let births = if s.peasants < K_LAND {
            let births = s.peasants * 150 * (K_LAND - s.peasants) / (10_000 * K_LAND);
            if births == 0 && s.peasants >= 20 { 1 } else { births }
        } else {
            0
        };
        let reformed = s.bandits * 800 / 10_000;
        s.bandits -= reformed;
        s.peasants += reformed + births;
        u = std::cmp::max(0, u - 400);
    } else {
        // 缺粮分支
        let turn_bandit = s.peasants * shortage_bp * 1200 / (10_000 * 10_000);
        let deaths = if shortage_bp > 2500 {
            s.peasants * (shortage_bp - 2500) * 600 / (10_000 * 10_000)
        } else {
            0
        };
        s.peasants = s.peasants - turn_bandit - deaths;
        s.bandits += turn_bandit;
        u = std::cmp::min(10_000, u + shortage_bp / 3);
    }

    // ========================================================================
    // (5) 山贼断粮消散
    // ========================================================================
    let bandit_need = s.bandits * RATION_CIVIL;
    if s.bandits > 0 && stolen_grain < bandit_need {
        let b_short_bp = (bandit_need - stolen_grain) * 10_000 / bandit_need;
        let b_starve = s.bandits * b_short_bp * 2000 / (10_000 * 10_000);
        s.bandits -= b_starve;
    }

    // ========================================================================
    // (6) 官府补兵
    // ========================================================================
    let target_g = std::cmp::min(500, s.peasants * 500 / 10_000);
    if s.garrison < target_g
        && s.grain_gov > target_g * RATION_SOLDIER * 2
        && s.silver_gov > target_g * PAY_SOLDIER * 2
    {
        let recruit = std::cmp::min(
            std::cmp::min(target_g - s.garrison, 25),
            s.peasants / 20,
        );
        s.peasants -= recruit;
        s.garrison += recruit;
    }

    // ========================================================================
    // (7) 存粮自然损耗
    // ========================================================================
    s.grain_civil -= s.grain_civil * GRAIN_SPOIL_BP / 10_000;
    s.grain_gov -= s.grain_gov * GRAIN_SPOIL_BP / 10_000;

    s.unrest_bp = u;
    s
}





// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// 用例 1：太平丰年
    #[test]
    fn test_golden_peaceful_quarter() {
        let state = CountyState::new(
            8000, 400, 100, 500_000, 200_000, 1_000_000, 500_000, 50_000, 500,
        );
        let result = step(&state, 10_000, 2_000);

        assert_eq!(result.peasants, 8025, "百姓人口不符");
        assert_eq!(result.garrison, 401, "官府驻军不符");
        assert_eq!(result.bandits, 69, "山贼人口不符");
        assert_eq!(result.grain_civil, 548_576, "百姓存粮不符");
        assert_eq!(result.grain_gov, 338_119, "官府存粮不符");
        assert_eq!(result.silver_civil, 985_453, "百姓白银不符");
        assert_eq!(result.silver_gov, 521_011, "官府白银不符");
        assert_eq!(result.silver_bandit, 43_536, "山贼白银不符");
        assert_eq!(result.unrest_bp, 100, "不满度不符");
    }

    /// 用例 2：大旱重税危机
    #[test]
    fn test_golden_drought_crisis() {
        let state = CountyState::new(
            8000, 400, 200, 50_000, 200_000, 1_000_000, 500_000, 50_000, 2000,
        );
        let result = step(&state, 4_000, 3_500);

        assert_eq!(result.peasants, 7267, "百姓人口不符");
        assert_eq!(result.garrison, 392, "官府驻军不符");
        assert_eq!(result.bandits, 586, "山贼人口不符");
        assert_eq!(result.grain_civil, 0, "百姓存粮不符");
        assert_eq!(result.grain_gov, 269_008, "官府存粮不符");
        assert_eq!(result.silver_civil, 977_306, "百姓白银不符");
        assert_eq!(result.silver_gov, 523_048, "官府白银不符");
        assert_eq!(result.silver_bandit, 49_646, "山贼白银不符");
        assert_eq!(result.unrest_bp, 3977, "不满度不符");
    }

    /// 100 年风洞测试：连续 400 季度，每 80 季度穿插 12 季度大旱
    #[test]
    fn test_100_year_wind_tunnel_invariants() {
        let mut state = CountyState::new(
            8000, 400, 100, 500_000, 200_000, 1_000_000, 500_000, 50_000, 500,
        );
        let initial_silver = state.total_silver();

        for quarter in 1..=400 {
            // 每 80 季度中第 40~51 季度为大旱
            let is_drought = quarter % 80 >= 40 && quarter % 80 < 52;

            let weather_bp = if is_drought { 5500 } else { 10_000 };
            let tax_grain_bp = if is_drought { 3_500 } else { 2_000 };

            let before = state.clone();
            state = step(&before, weather_bp, tax_grain_bp);

            // 验证不变量
            assert!(
                assert_invariants(&before, &state),
                "季度 {} 不变量失败: 白银守恒={}, 非负={}, unrest 区间={}",
                quarter,
                before.total_silver() == state.total_silver(),
                state.peasants >= 0 && state.garrison >= 0 && state.bandits >= 0
                    && state.grain_civil >= 0 && state.grain_gov >= 0
                    && state.silver_civil >= 0 && state.silver_gov >= 0
                    && state.silver_bandit >= 0,
                state.unrest_bp >= 0 && state.unrest_bp <= 10_000
            );

            // 白银绝对守恒
            assert_eq!(
                state.total_silver(),
                initial_silver,
                "季度 {} 白银不守恒: 期望 {}, 实际 {}",
                quarter,
                initial_silver,
                state.total_silver()
            );

            // 人口未归零崩溃
            assert!(state.peasants > 0, "季度 {} 百姓归零", quarter);
            assert!(state.grain_civil >= 0, "季度 {} 百姓存粮为负", quarter);
        }
    }

    /// 验证剿匪清尾保底：B=3, G=400 时 bandit_loss 不应为 0
    #[test]
    fn test_bandit_cleanup_no_immortal_remnants() {
        // 构造一个 B=3, G=400 的状态，其余字段给足资源
        let state = CountyState::new(
            8000, 400, 3, 500_000, 200_000, 1_000_000, 500_000, 50_000, 500,
        );
        let result = step(&state, 10_000, 2_000);

        // 剿匪后山贼应被清零（B=3, G=400 时 bandit_loss 公式算出 0，但保底为 1）
        // 经过多步结算后山贼应逐步消散
        assert!(result.bandits < state.bandits,
            "剿匪后山贼未减少: before={}, after={}", state.bandits, result.bandits);

        // 连续跑几轮，确保山贼不会永远剩 1~3 个
        let mut s = result;
        for _ in 0..10 {
            s = step(&s, 10_000, 2_000);
        }
        assert!(s.bandits == 0,
            "连续 10 季度后山贼仍未清零: {}", s.bandits);
    }

}
