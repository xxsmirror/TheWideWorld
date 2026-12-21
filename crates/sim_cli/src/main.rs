//! sim_cli — 命令行风洞测试与报表工具。
//!
//! Slice 1 实现：100 年（400 季度）旱灾风洞 CLI。

use sim_core::{step, CountyState};

/// 关键时间点（季度）
const KEY_QUARTERS: [usize; 13] = [1, 20, 40, 48, 52, 60, 80, 120, 132, 160, 240, 320, 400];

fn main() {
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

