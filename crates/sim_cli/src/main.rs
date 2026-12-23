//! sim_cli — 命令行风洞测试与报表工具。
//!
//! Slice 1 实现：100 年（400 季度）旱灾风洞 CLI。
//! 戏剧模式：16 季度大旱微观人物碰撞实录。

use sim_core::{step, CountyState, drama};

/// 关键时间点（季度）
const KEY_QUARTERS: [usize; 13] = [1, 20, 40, 48, 52, 60, 80, 120, 132, 160, 240, 320, 400];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "drama" {
        run_drama();
    } else {
        run_wind_tunnel();
    }
}

fn run_wind_tunnel() {
    println!("=== 100 年（400 季度）旱灾风洞测试 ===\n");

    let mut state = CountyState::new(
        8000, 400, 100, 500_000, 200_000, 1_000_000, 500_000, 50_000, 500,
    );
    let initial_silver = state.total_silver();

    let mut snapshots: std::collections::BTreeMap<usize, CountyState> = std::collections::BTreeMap::new();
    snapshots.insert(0, state.clone());

    let mut max_pop = state.peasants;
    let mut min_pop = state.peasants;
    let mut max_bandits = state.bandits;
    let mut max_unrest = state.unrest_bp;

    println!("季度 | 天时(bp) | 百姓 | 郡兵 | 山贼 | 民粮 | 官粮 | 民银 | 官银 | 贼银 | 民怨(bp)");
    println!("------|----------|------|------|------|------|------|------|------|------|--------|");

    for quarter in 1..=400 {
        // 每 80 季度中第 40~51 季度（20 年周期的第 10~13 年）为大旱
        let is_drought = quarter % 80 >= 40 && quarter % 80 < 52;

        let weather_bp = if is_drought { 5500 } else { 10_000 };
        let tax_grain_bp = if is_drought { 3_500 } else { 2_000 };

        state = step(&state, weather_bp, tax_grain_bp);

        // 记录关键时间点
        if KEY_QUARTERS.contains(&quarter) {
            snapshots.insert(quarter, state.clone());
        }

        // 更新统计
        max_pop = max_pop.max(state.peasants);
        min_pop = min_pop.min(state.peasants);
        max_bandits = max_bandits.max(state.bandits);
        max_unrest = max_unrest.max(state.unrest_bp);

        // 每年摘要（每 4 季度）
        if quarter % 4 == 0 {
            let year = quarter / 4;
            println!("{:>4}年| {:>8} | {:>5} | {:>4} | {:>4} | {:>6} | {:>6} | {:>7} | {:>7} | {:>6} | {:>6}",
                year,
                if is_drought { 5500 } else { 10_000 },
                state.peasants,
                state.garrison,
                state.bandits,
                state.grain_civil,
                state.grain_gov,
                state.silver_civil,
                state.silver_gov,
                state.silver_bandit,
                state.unrest_bp,
            );
        }
    }

    println!("\n=== 关键时间点快照 ===");
    println!("季度 | 天时(bp) | 百姓 | 郡兵 | 山贼 | 民粮 | 官粮 | 民银 | 官银 | 贼银 | 民怨(bp)");
    println!("------|----------|------|------|------|------|------|------|------|------|--------|");

    for &q in &KEY_QUARTERS {
        if let Some(s) = snapshots.get(&q) {
            let is_drought = q % 80 >= 40 && q % 80 < 52;
            println!("{:>4} | {:>8} | {:>5} | {:>4} | {:>4} | {:>6} | {:>6} | {:>7} | {:>7} | {:>6} | {:>6}",
                q,
                if is_drought { 5500 } else { 10_000 },
                s.peasants,
                s.garrison,
                s.bandits,
                s.grain_civil,
                s.grain_gov,
                s.silver_civil,
                s.silver_gov,
                s.silver_bandit,
                s.unrest_bp,
            );
        }
    }

    println!("\n=== 100 年统计汇总 ===");
    println!("最高人口: {}", max_pop);
    println!("最低人口: {}", min_pop);
    println!("山贼峰值: {}", max_bandits);
    println!("民怨峰值: {} bp ({:.1}%)", max_unrest, max_unrest as f64 / 100.0);

    let final_silver = state.total_silver();
    let conservation_pass = final_silver == initial_silver;
    println!("\n白银守恒检查: {} (初始: {}, 最终: {})",
        if conservation_pass { "PASS" } else { "FAIL" },
        initial_silver,
        final_silver,
    );

    if !conservation_pass {
        std::process::exit(1);
    }
}

fn run_drama() {
    println!("=== 青云郡第 90~93 年大旱碰撞实录（16 季度）===\n");

    let mut state = drama::create_drama_scenario();
    let initial_silver = state.total_silver();

    for quarter in 1..=16 {
        let weather_bp = if quarter <= 12 { 5500 } else { 10_000 };
        let tax_grain_bp = if quarter <= 12 { 3500 } else { 2000 };
        let year = 90 + (quarter - 1) / 4;
        let season = ["春", "夏", "秋", "冬"][(quarter - 1) % 4];

        let result = drama::drama_step(&mut state, weather_bp, tax_grain_bp);

        // 1. 宏观与城防状态摘要
        println!("── 第 {} 年{}季 (季度 {}) ──", year, season, quarter);
        println!("  宏观: P={} G={} B={} | GC={} GG={} | SC={} SG={} SB={} | U={}bp | 城防={}% | 政权={}",
            result.macro_after.peasants, result.macro_after.garrison, result.macro_after.bandits,
            result.macro_after.grain_civil, result.macro_after.grain_gov,
            result.macro_after.silver_civil, result.macro_after.silver_gov, result.macro_after.silver_bandit,
            result.macro_after.unrest_bp, result.city_defense_after, result.regime_after.display_name());

        // 2. 每个产生关键行动的人物决策
        for d in &result.decisions {
            let chosen_name = d.chosen.action.display_name();
            println!("  [{}] 选: {}(净分 {:+}) | 收益{} 风险{} 社交{} 心理{}",
                d.char_name, chosen_name, d.chosen.net_score,
                d.chosen.benefit, d.chosen.risk_friction,
                d.chosen.social_friction, d.chosen.moral_friction);
            if let Some(ref second) = d.second_choice {
                let second_name = second.action.display_name();
                println!("         弃次选: {}(净分 {:+}) | 收益{} 风险{} 社交{} 心理{}",
                    second_name, second.net_score,
                    second.benefit, second.risk_friction,
                    second.social_friction, second.moral_friction);
            }
        }
        println!();
    }

    // 3. 4 年结局汇总
    println!("=== 4 年结局汇总 ===");
    for c in &state.characters {
        let status = if !c.alive { "死亡".to_string() } else if c.imprisoned { "狱中".to_string() }
            else if c.fled_silver > 0 {
            format!("潜逃(私银={})", c.fled_silver)
        } else { "存活".to_string() };
        println!("  {} ({}): {}", c.name, c.role.display_name(), status);
    }
    println!("\n政权归属: {}", state.regime.display_name());
    println!("城防: {}%", state.city_defense);

    let final_silver = state.total_silver();
    let conservation_pass = final_silver == initial_silver;
    println!("\n白银守恒检查: {} (初始: {}, 最终: {})",
        if conservation_pass { "PASS" } else { "FAIL" },
        initial_silver, final_silver);

    if !conservation_pass {
        std::process::exit(1);
    }
}


