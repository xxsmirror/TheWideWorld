path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 对手预演辅助 + 集体预期 + 防御滞后
// ============================================================================

fn calculate_perceived_support(char: &Character, _public_signals: &[ObservationKind]) -> i64 {
    let signal_count = char
        .info_space
        .iter()
        .filter(|c| c.observation == ObservationKind::PublicRebelSignal)
        .count() as i64;
    let mut support = 1000i64 + signal_count * 2000;
    let mut idea_weight = 100i64;
    for idea in &char.ideas {
        let w = if idea.status == IdeaStatus::Internalized {
            idea.collective_signal_weight
        } else {
            idea.collective_signal_weight * 30 / 100
        };
        idea_weight = idea_weight.max(w);
    }
    support = support * idea_weight / 100;
    support
}

pub fn update_defense(char: &mut Character) {
    let sincerity_count = char
        .info_space
        .iter()
        .filter(|c| c.observation == ObservationKind::CostlySincerity)
        .count() as i64;
    if sincerity_count > char.sincerity_evidence_count {
        let drop = if char.sincerity_evidence_count == 0 { 7 } else { 16 };
        char.defense_level = (char.defense_level - drop).max(10);
        char.sincerity_evidence_count = sincerity_count;
    }
}

fn preview_adjusts_risk(
    char: &Character,
    characters: &[Character],
    base_risk: i64,
) -> (i64, String) {
    if char.acumen < 70 {
        return (base_risk, String::new());
    }
    let target = characters.iter().find(|c| c.id == char.target_id);
    if let Some(target) = target {
        let backlash_chance = target.insight * 60 / 100;
        let fool_chance = (100 - target.insight) * 40 / 100;
        let rel_backlash = (100 - target.warmth) / 10 + (100 - target.hope) / 10;
        let total_backlash = backlash_chance + rel_backlash;
        if total_backlash > 40 {
            let penalty = total_backlash / 2;
            (
                base_risk + penalty,
                format!("[预演目标{}: 识破反噬风险+{}]", target.name, penalty),
            )
        } else if fool_chance > 30 {
            (base_risk - 5, format!("[预演目标{}: 上当概率高, 风险-5]", target.name))
        } else {
            (
                base_risk,
                format!("[预演目标{}: 反应不确定, 风险不变]", target.name),
            )
        }
    } else {
        (base_risk, String::new())
    }
}
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
