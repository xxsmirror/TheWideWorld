path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 决策引擎：解释器
// ============================================================================

fn interpretation_candidates(obs: ObservationKind) -> Vec<InterpretationKind> {
    match obs {
        ObservationKind::NightGrainTransfer => {
            vec![InterpretationKind::SecretDefensePrep, InterpretationKind::GovStealingGrain]
        }
        ObservationKind::TaxHikeInDrought => {
            vec![InterpretationKind::StateHardship, InterpretationKind::Tyranny]
        }
        ObservationKind::AllyDetained => {
            vec![InterpretationKind::PoliticalPurge, InterpretationKind::LawfulArrest]
        }
        ObservationKind::CostlySincerity => {
            vec![InterpretationKind::GenuineAlly, InterpretationKind::StagedShow]
        }
        ObservationKind::PublicRebelSignal => {
            vec![
                InterpretationKind::RisingRevolt,
                InterpretationKind::ExploitableChaos,
                InterpretationKind::IsolatedNoise,
            ]
        }
    }
}

fn correct_interpretation(obs: ObservationKind) -> InterpretationKind {
    match obs {
        ObservationKind::NightGrainTransfer => InterpretationKind::SecretDefensePrep,
        ObservationKind::TaxHikeInDrought => InterpretationKind::StateHardship,
        ObservationKind::AllyDetained => InterpretationKind::PoliticalPurge,
        ObservationKind::CostlySincerity => InterpretationKind::GenuineAlly,
        ObservationKind::PublicRebelSignal => InterpretationKind::RisingRevolt,
    }
}

fn goal_interp_bias(goal: Goal, _obs: ObservationKind, interp: InterpretationKind) -> i64 {
    match goal {
        Goal::SeekPower => {
            if interp == InterpretationKind::GovStealingGrain
                || interp == InterpretationKind::Tyranny
            {
                15
            } else if interp == InterpretationKind::ExploitableChaos {
                20
            } else {
                0
            }
        }
        Goal::OverthrowOrder => {
            if interp == InterpretationKind::Tyranny {
                15
            } else if interp == InterpretationKind::GovStealingGrain {
                10
            } else if interp == InterpretationKind::ExploitableChaos {
                10
            } else {
                0
            }
        }
        Goal::ProtectKin => {
            if interp == InterpretationKind::LawfulArrest { 10 } else { 0 }
        }
        Goal::UpholdJustice => {
            if interp == InterpretationKind::LawfulArrest {
                10
            } else if interp == InterpretationKind::StagedShow {
                5
            } else {
                0
            }
        }
        Goal::Survive => {
            if interp == InterpretationKind::StagedShow {
                10
            } else if interp == InterpretationKind::LawfulArrest {
                5
            } else {
                0
            }
        }
        Goal::MaintainOrder => {
            if interp == InterpretationKind::IsolatedNoise { 10 } else { 0 }
        }
    }
}

pub fn determine_interpretation(char: &Character, obs: ObservationKind) -> InterpretationKind {
    let candidates = interpretation_candidates(obs);
    let correct = correct_interpretation(obs);
    let mut best_interp = correct;
    let mut best_score = i64::MIN;
    for &interp in &candidates {
        let mut score = 0i64;
        if interp == correct {
            score += char.insight;
        } else {
            score += 100 - char.insight;
        }
        for idea in &char.ideas {
            let w = if idea.status == IdeaStatus::Internalized { 100 } else { 30 };
            if let Some(mod_val) = idea.interp_prior_mods.get(&(obs, interp)) {
                score += mod_val * w / 100;
            }
        }
        if char.defense_level > 50 && interp != correct {
            score += (char.defense_level - 50) / 2;
        }
        score += goal_interp_bias(char.goal, obs, interp);
        if score > best_score {
            best_score = score;
            best_interp = interp;
        }
    }
    best_interp
}
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
