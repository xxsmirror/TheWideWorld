path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
// ============================================================================
// 决策引擎：目标-行动对齐
// ============================================================================

pub fn goal_alignment(goal: Goal, action: ActionKind) -> i64 {
    match (goal, action) {
        (Goal::ProtectKin, ActionKind::VerifyInPerson) => 50,
        (Goal::ProtectKin, ActionKind::InciteRevolt) => 20,
        (Goal::ProtectKin, ActionKind::SilentEndurance) => 30,
        (Goal::ProtectKin, ActionKind::ProtectAndEvacuateKin) => 90,
        (Goal::ProtectKin, ActionKind::PlaybookFrameAndLeverage) => 10,
        (Goal::ProtectKin, ActionKind::PlaybookReleaseTiger) => 10,
        (Goal::ProtectKin, ActionKind::PlaybookBridgeFactions) => 20,
        (Goal::ProtectKin, ActionKind::RescueAlly) => 40,
        (Goal::ProtectKin, ActionKind::CompromiseOrFlee) => 30,
        (Goal::ProtectKin, ActionKind::SellOutComrade) => 5,
        (Goal::SeekPower, ActionKind::VerifyInPerson) => 40,
        (Goal::SeekPower, ActionKind::InciteRevolt) => 70,
        (Goal::SeekPower, ActionKind::SilentEndurance) => 10,
        (Goal::SeekPower, ActionKind::ProtectAndEvacuateKin) => 20,
        (Goal::SeekPower, ActionKind::PlaybookFrameAndLeverage) => 85,
        (Goal::SeekPower, ActionKind::PlaybookReleaseTiger) => 75,
        (Goal::SeekPower, ActionKind::PlaybookBridgeFactions) => 50,
        (Goal::SeekPower, ActionKind::RescueAlly) => 20,
        (Goal::SeekPower, ActionKind::CompromiseOrFlee) => 20,
        (Goal::SeekPower, ActionKind::SellOutComrade) => 60,
        (Goal::UpholdJustice, ActionKind::VerifyInPerson) => 60,
        (Goal::UpholdJustice, ActionKind::InciteRevolt) => 50,
        (Goal::UpholdJustice, ActionKind::SilentEndurance) => 20,
        (Goal::UpholdJustice, ActionKind::ProtectAndEvacuateKin) => 30,
        (Goal::UpholdJustice, ActionKind::PlaybookFrameAndLeverage) => 10,
        (Goal::UpholdJustice, ActionKind::PlaybookReleaseTiger) => 15,
        (Goal::UpholdJustice, ActionKind::PlaybookBridgeFactions) => 80,
        (Goal::UpholdJustice, ActionKind::RescueAlly) => 85,
        (Goal::UpholdJustice, ActionKind::CompromiseOrFlee) => 15,
        (Goal::UpholdJustice, ActionKind::SellOutComrade) => 5,
        (Goal::Survive, ActionKind::VerifyInPerson) => 50,
        (Goal::Survive, ActionKind::InciteRevolt) => 10,
        (Goal::Survive, ActionKind::SilentEndurance) => 80,
        (Goal::Survive, ActionKind::ProtectAndEvacuateKin) => 60,
        (Goal::Survive, ActionKind::PlaybookFrameAndLeverage) => 30,
        (Goal::Survive, ActionKind::PlaybookReleaseTiger) => 25,
        (Goal::Survive, ActionKind::PlaybookBridgeFactions) => 30,
        (Goal::Survive, ActionKind::RescueAlly) => 30,
        (Goal::Survive, ActionKind::CompromiseOrFlee) => 75,
        (Goal::Survive, ActionKind::SellOutComrade) => 40,
        (Goal::OverthrowOrder, ActionKind::VerifyInPerson) => 30,
        (Goal::OverthrowOrder, ActionKind::InciteRevolt) => 90,
        (Goal::OverthrowOrder, ActionKind::SilentEndurance) => 5,
        (Goal::OverthrowOrder, ActionKind::ProtectAndEvacuateKin) => 10,
        (Goal::OverthrowOrder, ActionKind::PlaybookFrameAndLeverage) => 50,
        (Goal::OverthrowOrder, ActionKind::PlaybookReleaseTiger) => 55,
        (Goal::OverthrowOrder, ActionKind::PlaybookBridgeFactions) => 40,
        (Goal::OverthrowOrder, ActionKind::RescueAlly) => 20,
        (Goal::OverthrowOrder, ActionKind::CompromiseOrFlee) => 10,
        (Goal::OverthrowOrder, ActionKind::SellOutComrade) => 30,
        (Goal::MaintainOrder, ActionKind::VerifyInPerson) => 60,
        (Goal::MaintainOrder, ActionKind::InciteRevolt) => 10,
        (Goal::MaintainOrder, ActionKind::SilentEndurance) => 70,
        (Goal::MaintainOrder, ActionKind::ProtectAndEvacuateKin) => 20,
        (Goal::MaintainOrder, ActionKind::PlaybookFrameAndLeverage) => 5,
        (Goal::MaintainOrder, ActionKind::PlaybookReleaseTiger) => 5,
        (Goal::MaintainOrder, ActionKind::PlaybookBridgeFactions) => 30,
        (Goal::MaintainOrder, ActionKind::RescueAlly) => 40,
        (Goal::MaintainOrder, ActionKind::CompromiseOrFlee) => 20,
        (Goal::MaintainOrder, ActionKind::SellOutComrade) => 10,
    }
}

pub fn violates_commitment(action: ActionKind, commitment: Commitment) -> bool {
    matches!(
        (action, commitment),
        (ActionKind::PlaybookFrameAndLeverage, Commitment::NeverHarmInnocent)
            | (ActionKind::PlaybookFrameAndLeverage, Commitment::NeverBetrayComrade)
            | (ActionKind::PlaybookFrameAndLeverage, Commitment::ProtectFamily)
            | (ActionKind::PlaybookFrameAndLeverage, Commitment::ObeyAuthority)
            | (ActionKind::PlaybookReleaseTiger, Commitment::NeverHarmInnocent)
            | (ActionKind::PlaybookReleaseTiger, Commitment::NeverBetrayComrade)
            | (ActionKind::PlaybookReleaseTiger, Commitment::ObeyAuthority)
            | (ActionKind::InciteRevolt, Commitment::ProtectFamily)
            | (ActionKind::InciteRevolt, Commitment::ObeyAuthority)
            | (ActionKind::CompromiseOrFlee, Commitment::NeverBetrayComrade)
            | (ActionKind::SellOutComrade, Commitment::NeverBetrayComrade)
            | (ActionKind::SellOutComrade, Commitment::NeverHarmInnocent)
    )
}

fn has_broken_commitment(char: &Character, commitment: Commitment) -> bool {
    char.broken_history.iter().any(|r| r.commitment == commitment)
}
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
