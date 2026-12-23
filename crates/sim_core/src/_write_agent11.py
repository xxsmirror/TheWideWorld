path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 辅助函数
// ============================================================================

pub fn is_correct_interp(obs: ObservationKind, interp: InterpretationKind) -> bool {
    match obs {
        ObservationKind::NightGrainTransfer => interp == InterpretationKind::SecretDefensePrep,
        ObservationKind::TaxHikeInDrought => interp == InterpretationKind::StateHardship,
        ObservationKind::AllyDetained => interp == InterpretationKind::PoliticalPurge,
        ObservationKind::CostlySincerity => interp == InterpretationKind::GenuineAlly,
        ObservationKind::PublicRebelSignal => interp == InterpretationKind::RisingRevolt,
    }
}

pub fn create_idea_wang_hou() -> IdeaDef {
    let mut normative_barrier_mods = BTreeMap::new();
    normative_barrier_mods.insert(ActionKind::InciteRevolt, -15);
    let mut interp_prior_mods = BTreeMap::new();
    interp_prior_mods.insert((ObservationKind::NightGrainTransfer, InterpretationKind::GovStealingGrain), 20);
    interp_prior_mods.insert((ObservationKind::TaxHikeInDrought, InterpretationKind::Tyranny), 20);
    interp_prior_mods.insert((ObservationKind::AllyDetained, InterpretationKind::LawfulArrest), 15);
    interp_prior_mods.insert((ObservationKind::PublicRebelSignal, InterpretationKind::ExploitableChaos), 10);
    IdeaDef {
        name: "\\u738b\\u4faf\\u5c06\\u76f8\\u5b81\\u6709\\u79cd\\u4e4e".to_string(),
        status: IdeaStatus::Internalized,
        normative_barrier_mods,
        interp_prior_mods,
        collective_signal_weight: 150,
    }
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_v01_deterministic() {
        let result1 = run_crisis_scenario();
        let result2 = run_crisis_scenario();
        assert_eq!(result1.decisions.len(), result2.decisions.len());
        for (d1, d2) in result1.decisions.iter().zip(result2.decisions.iter()) {
            assert_eq!(d1.char_id, d2.char_id);
            assert_eq!(d1.chosen.action, d2.chosen.action);
            assert_eq!(d1.chosen.net_score, d2.chosen.net_score);
            assert_eq!(d1.interpretation_trace.len(), d2.interpretation_trace.len());
            for (t1, t2) in d1.interpretation_trace.iter().zip(d2.interpretation_trace.iter()) {
                assert_eq!(t1.0, t2.0);
                assert_eq!(t1.1, t2.1);
                assert_eq!(t1.2, t2.2);
            }
        }
        assert_eq!(result1.new_facts, result2.new_facts);
    }

    #[test]
    fn test_ablation_1_insight() {
        let result = run_ablation_test_1();
        assert!(result.passed, "\\u62d4\\u7ebf1\\u5931\\u8d25: \\u57fa\\u51c6={}, \\u62d4\\u7ebf\\u540e={}", result.baseline_action, result.ablated_action);
    }

    #[test]
    fn test_ablation_2_idea_signal() {
        let results = run_ablation_test_2();
        for r in &results {
            assert!(r.passed, "\\u62d4\\u7ebf2\\u5931\\u8d25: {} \\u57fa\\u51c6={}, \\u62d4\\u7ebf\\u540e={}", r.name, r.baseline_action, r.ablated_action);
        }
    }

    #[test]
    fn test_ablation_3_acumen() {
        let result = run_ablation_test_3();
        assert!(result.passed, "\\u62d4\\u7ebf3\\u5931\\u8d25: \\u57fa\\u51c6={}, \\u62d4\\u7ebf\\u540e={}", result.baseline_action, result.ablated_action);
    }

    #[test]
    fn test_no_hardcoded_character_logic() {
        let chars = create_six_characters();
        let public_signals = vec![ObservationKind::PublicRebelSignal];
        let c1 = generate_candidates(&chars[0], &chars, &public_signals);
        let c2 = generate_candidates(&chars[1], &chars, &public_signals);
        assert_ne!(c1[0].action, c2[0].action, "\\u4e0d\\u540c\\u53c2\\u6570\\u89d2\\u8272\\u5e94\\u4ea7\\u751f\\u4e0d\\u540c\\u9009\\u62e9");
    }
}
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
