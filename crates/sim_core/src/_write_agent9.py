path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 危机场景运行器
// ============================================================================

pub fn run_crisis_scenario() -> CrisisResult {
    let mut characters = create_six_characters();
    let public_signals = vec![ObservationKind::PublicRebelSignal];
    let mut phase1_decisions = Vec::new();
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
        phase1_decisions.push(CharacterDecision {
            char_id: char.id, char_name: char.name.clone(),
            chosen: chosen.clone(), second_choice: second,
            interpretation_trace: interp_trace, notes,
        });
    }
    let mut new_facts = Vec::new();
    for d in &phase1_decisions {
        match d.chosen.action {
            ActionKind::InciteRevolt => { new_facts.push(format!("{}\\u53f7\\u53ec\\u53cd\\u6297, \\u6c11\\u6028\\u5347\\u6e29", d.char_name)); }
            ActionKind::RescueAlly => { new_facts.push(format!("{}\\u5192\\u9669\\u8425\\u6551\\u540c\\u8885", d.char_name)); }
            ActionKind::ProtectAndEvacuateKin => { new_facts.push(format!("{}\\u62a4\\u9001\\u5bb6\\u4eba\\u907f\\u9669", d.char_name)); }
            ActionKind::PlaybookFrameAndLeverage => { new_facts.push(format!("{}\\u501f\\u5200\\u8bec\\u9677, \\u6311\\u6597\\u79bb\\u95f4", d.char_name)); }
            ActionKind::PlaybookBridgeFactions => { new_facts.push(format!("{}\\u6295\\u77f3\\u7834\\u5c40, \\u4f20\\u4fe1\\u4f20\\u8c23", d.char_name)); }
            ActionKind::SellOutComrade => { new_facts.push(format!("{}\\u8d81\\u4e71\\u51fa\\u5356\\u540c\\u8885, \\u6362\\u53d6\\u8d4f\\u8d50", d.char_name)); }
            _ => {}
        }
    }
    for d in &phase1_decisions {
        let source_id = d.char_id;
        match d.chosen.action {
            ActionKind::InciteRevolt => {
                for char in &mut characters {
                    if char.social_access < 30 {
                        char.info_space.push(InfoCard { observation: ObservationKind::PublicRebelSignal, interpretation: None, source_id, confidence_bp: 8000, freshness: 90, is_correct: false });
                    }
                }
            }
            ActionKind::PlaybookFrameAndLeverage => {
                for char in &mut characters {
                    if char.social_access >= 30 && char.id != source_id {
                        char.info_space.push(InfoCard { observation: ObservationKind::AllyDetained, interpretation: None, source_id, confidence_bp: 4000, freshness: 80, is_correct: false });
                    }
                }
            }
            ActionKind::PlaybookBridgeFactions => {
                for char in &mut characters {
                    if char.social_access >= 30 && char.id != source_id {
                        char.info_space.push(InfoCard { observation: ObservationKind::NightGrainTransfer, interpretation: None, source_id, confidence_bp: 8000, freshness: 85, is_correct: false });
                    }
                }
            }
            ActionKind::VerifyInPerson => {
                for char in &mut characters {
                    if char.id != source_id {
                        let source_is_military = characters[source_id as usize].social_access >= 30;
                        if char.social_access >= 30 == source_is_military {
                            char.info_space.push(InfoCard { observation: ObservationKind::CostlySincerity, interpretation: None, source_id, confidence_bp: 7000, freshness: 85, is_correct: false });
                        }
                    }
                }
            }
            ActionKind::RescueAlly => {
                for char in &mut characters {
                    if char.social_access >= 30 && char.id != source_id {
                        char.info_space.push(InfoCard { observation: ObservationKind::AllyDetained, interpretation: None, source_id, confidence_bp: 7000, freshness: 85, is_correct: false });
                    }
                }
            }
            _ => {}
        }
    }
    for char in &mut characters { update_defense(char); }
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
