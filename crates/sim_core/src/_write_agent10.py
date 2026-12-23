path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
    let mut phase2_decisions = Vec::new();
    for char in &characters {
        let candidates = generate_candidates(char, &characters, &public_signals);
        if candidates.is_empty() { continue; }
        let mut interp_trace = Vec::new();
        for card in &char.info_space {
            let interp = determine_interpretation(char, card.observation);
            let correct = is_correct_interp(card.observation, interp);
            interp_trace.push((card.observation, interp, correct));
        }
        let chosen = &candidates[0];
        let second = if candidates.len() > 1 { Some(candidates[1].clone()) } else { None };
        let mut notes = String::new();
        if chosen.commitment_blocked { notes.push_str("\\u627f\\u8bfa\\u9501\\u62e6\\u622a; "); }
        if !chosen.preview_notes.is_empty() { notes.push_str(&chosen.preview_notes); notes.push(' '); }
        let psup = calculate_perceived_support(char, &public_signals);
        notes.push_str(&format!("\\u96c6\\u4f53\\u9884\\u671f={}bp ", psup));
        notes.push_str(&format!("\\u9632\\u5fa1={}", char.defense_level));
        phase2_decisions.push(CharacterDecision {
            char_id: char.id, char_name: char.name.clone(),
            chosen: chosen.clone(), second_choice: second,
            interpretation_trace: interp_trace, notes,
        });
    }
    let mut changed_notes = Vec::new();
    for (d1, d2) in phase1_decisions.iter().zip(phase2_decisions.iter()) {
        if d1.chosen.action != d2.chosen.action {
            changed_notes.push(format!("{} \\u9636\\u6bb5\\u4e00\\u300c{}\\u300d\\u2192 \\u9636\\u6bb5\\u4e8c\\u300c{}\\u300d (\\u5fc3\\u6001/\\u9632\\u5fa1/\\u96c6\\u4f53\\u9884\\u671f\\u53d8\\u5316)",
                d2.char_name, d1.chosen.action.display_name(), d2.chosen.action.display_name()));
        }
    }
    CrisisResult { decisions: phase2_decisions, phase1_decisions, new_facts, changed_notes }
}

// ============================================================================
// \\u62d4\\u7ebf\\u6d4b\\u8bd5
// ============================================================================

pub fn run_ablation_test_1() -> AblationResult {
    let chars = create_six_characters();
    let public_signals = vec![ObservationKind::PublicRebelSignal];
    let baseline_candidates = generate_candidates(&chars[0], &chars, &public_signals);
    let baseline_action = baseline_candidates[0].action.display_name().to_string();
    let mut ablated_char = chars[0].clone();
    ablated_char.insight = 20;
    let ablated_candidates = generate_candidates(&ablated_char, &chars, &public_signals);
    let ablated_action = ablated_candidates[0].action.display_name().to_string();
    let passed = baseline_action != ablated_action;
    AblationResult {
        name: "\\u7532 \\u6d1e\\u5bdf\\u529b 88\\u219220".to_string(),
        baseline_action,
        ablated_action,
        passed,
    }
}

pub fn run_ablation_test_2() -> Vec<AblationResult> {
    let chars = create_six_characters();
    let public_signals = vec![ObservationKind::PublicRebelSignal];
    let baseline_candidates = generate_candidates(&chars[5], &chars, &public_signals);
    let baseline_action = baseline_candidates[0].action.display_name().to_string();
    let empty_signals: Vec<ObservationKind> = vec![];
    let ablated_candidates_a = generate_candidates(&chars[5], &chars, &empty_signals);
    let ablated_action_a = ablated_candidates_a[0].action.display_name().to_string();
    let mut no_idea_char = chars[5].clone();
    no_idea_char.ideas = vec![];
    let ablated_candidates_b = generate_candidates(&no_idea_char, &chars, &public_signals);
    let ablated_action_b = ablated_candidates_b[0].action.display_name().to_string();
    let passed_a = baseline_action != ablated_action_a;
    let passed_b = baseline_action != ablated_action_b;
    vec![
        AblationResult {
            name: "\\u5df1 \\u516c\\u5f00\\u4fe1\\u53f7 \\u5f00/\\u5173".to_string(),
            baseline_action: baseline_action.clone(),
            ablated_action: ablated_action_a,
            passed: passed_a,
        },
        AblationResult {
            name: "\\u5df1 \\u89c2\\u5ff5\\u5185\\u5316 \\u5f00/\\u5173".to_string(),
            baseline_action,
            ablated_action: ablated_action_b,
            passed: passed_b,
        },
    ]
}

pub fn run_ablation_test_3() -> AblationResult {
    let chars = create_six_characters();
    let public_signals = vec![ObservationKind::PublicRebelSignal];
    let baseline_candidates = generate_candidates(&chars[1], &chars, &public_signals);
    let baseline_action = baseline_candidates[0].action.display_name().to_string();
    let mut ablated_char = chars[1].clone();
    ablated_char.acumen = 20;
    let ablated_candidates = generate_candidates(&ablated_char, &chars, &public_signals);
    let ablated_action = ablated_candidates[0].action.display_name().to_string();
    let passed = baseline_action != ablated_action;
    AblationResult {
        name: "\\u4e59 \\u8c0b\\u7565 88\\u219220".to_string(),
        baseline_action,
        ablated_action,
        passed,
    }
}
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
