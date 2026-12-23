path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 决策引擎：候选动作生成 + 打分
// ============================================================================

pub fn generate_candidates(
    char: &Character,
    characters: &[Character],
    public_signals: &[ObservationKind],
) -> Vec<CandidateAction> {
    let mut candidates = Vec::new();
    let perceived_support_bp = calculate_perceived_support(char, public_signals);
    let mut interp_map: BTreeMap<ObservationKind, InterpretationKind> = BTreeMap::new();
    for card in &char.info_space {
        let obs = card.observation;
        let interp = determine_interpretation(char, obs);
        interp_map.insert(obs, interp);
    }
    let mut suggested: Vec<ActionKind> = Vec::new();
    if let Some(&InterpretationKind::SecretDefensePrep) = interp_map.get(&ObservationKind::NightGrainTransfer) {
        suggested.push(ActionKind::VerifyInPerson);
        suggested.push(ActionKind::SilentEndurance);
    }
    if let Some(&InterpretationKind::GovStealingGrain) = interp_map.get(&ObservationKind::NightGrainTransfer) {
        suggested.push(ActionKind::InciteRevolt);
        suggested.push(ActionKind::ProtectAndEvacuateKin);
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
    }
    if let Some(&InterpretationKind::StateHardship) = interp_map.get(&ObservationKind::TaxHikeInDrought) {
        suggested.push(ActionKind::SilentEndurance);
        suggested.push(ActionKind::VerifyInPerson);
    }
    if let Some(&InterpretationKind::Tyranny) = interp_map.get(&ObservationKind::TaxHikeInDrought) {
        suggested.push(ActionKind::InciteRevolt);
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
    }
    if let Some(&InterpretationKind::PoliticalPurge) = interp_map.get(&ObservationKind::AllyDetained) {
        suggested.push(ActionKind::RescueAlly);
        suggested.push(ActionKind::InciteRevolt);
    }
    if let Some(&InterpretationKind::LawfulArrest) = interp_map.get(&ObservationKind::AllyDetained) {
        suggested.push(ActionKind::SellOutComrade);
        suggested.push(ActionKind::SilentEndurance);
        suggested.push(ActionKind::VerifyInPerson);
    }
    if let Some(&InterpretationKind::GenuineAlly) = interp_map.get(&ObservationKind::CostlySincerity) {
        suggested.push(ActionKind::VerifyInPerson);
        suggested.push(ActionKind::RescueAlly);
    }
    if let Some(&InterpretationKind::StagedShow) = interp_map.get(&ObservationKind::CostlySincerity) {
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
        suggested.push(ActionKind::SilentEndurance);
    }
    if let Some(&InterpretationKind::RisingRevolt) = interp_map.get(&ObservationKind::PublicRebelSignal) {
        suggested.push(ActionKind::InciteRevolt);
        suggested.push(ActionKind::PlaybookBridgeFactions);
    }
    if let Some(&InterpretationKind::ExploitableChaos) = interp_map.get(&ObservationKind::PublicRebelSignal) {
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
        suggested.push(ActionKind::SilentEndurance);
    }
    if let Some(&InterpretationKind::IsolatedNoise) = interp_map.get(&ObservationKind::PublicRebelSignal) {
        suggested.push(ActionKind::SilentEndurance);
    }
    suggested.push(ActionKind::SilentEndurance);
    suggested.push(ActionKind::CompromiseOrFlee);
    suggested.sort_by_key(|a| *a as u8);
    suggested.dedup();
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
