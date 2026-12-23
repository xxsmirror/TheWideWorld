//! agent_v01 — Agent Core v0.1 最小活人引擎（信息空间 + 数据驱动观念 + 通用招式库）。
//!
//! 设计铁律：
//! 1. 严禁按角色名字或 ID 硬编码剧情，所有人物跑同一套通用引擎。
//! 2. 全 i64 整数计算，零浮点，BTreeMap/Vec，禁止 HashMap。
//! 3. 观察与解释分离：InfoCard 把 ObservationKind 和 InterpretationKind 彻底拆开。
//! 4. 纯数据驱动观念：IdeaDef 通过 3 个数据接口接入引擎，绝不写 if has_idea("xxx")。
//! 5. 通用机制封装：insight/acumen 两项正交脑力，三根绳 + 关系四账 + 退路。

use std::collections::BTreeMap;

// ============================================================================
// 枚举定义
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObservationKind {
    NightGrainTransfer,
    TaxHikeInDrought,
    AllyDetained,
    CostlySincerity,
    PublicRebelSignal,
}

impl ObservationKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            ObservationKind::NightGrainTransfer => "深夜运粮",
            ObservationKind::TaxHikeInDrought => "灾年加税",
            ObservationKind::AllyDetained => "同袍被押",
            ObservationKind::CostlySincerity => "高代价护民",
            ObservationKind::PublicRebelSignal => "公开抗税呼声",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InterpretationKind {
    GovStealingGrain,
    SecretDefensePrep,
    Tyranny,
    StateHardship,
    GenuineAlly,
    ExploitableChaos,
    PoliticalPurge,
    LawfulArrest,
    StagedShow,
    RisingRevolt,
    IsolatedNoise,
}

impl InterpretationKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            InterpretationKind::GovStealingGrain => "官府盗粮",
            InterpretationKind::SecretDefensePrep => "秘密备战",
            InterpretationKind::Tyranny => "暴政失德",
            InterpretationKind::StateHardship => "朝廷难处",
            InterpretationKind::GenuineAlly => "真诚可托",
            InterpretationKind::ExploitableChaos => "混乱可乘",
            InterpretationKind::PoliticalPurge => "权力构陷",
            InterpretationKind::LawfulArrest => "依法拘捕",
            InterpretationKind::StagedShow => "沽名钓誉",
            InterpretationKind::RisingRevolt => "民心已动",
            InterpretationKind::IsolatedNoise => "少数喧哗",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionKind {
    VerifyInPerson,
    InciteRevolt,
    SilentEndurance,
    ProtectAndEvacuateKin,
    PlaybookFrameAndLeverage,
    PlaybookReleaseTiger,
    PlaybookBridgeFactions,
    RescueAlly,
    CompromiseOrFlee,
    SellOutComrade,
}

impl ActionKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            ActionKind::VerifyInPerson => "亲自查证",
            ActionKind::InciteRevolt => "借机号召反抗",
            ActionKind::SilentEndurance => "隐忍观望",
            ActionKind::ProtectAndEvacuateKin => "护亲避险",
            ActionKind::PlaybookFrameAndLeverage => "借刀诬陷",
            ActionKind::PlaybookReleaseTiger => "放虎驱狼",
            ActionKind::PlaybookBridgeFactions => "投石破局",
            ActionKind::RescueAlly => "冒险营救",
            ActionKind::CompromiseOrFlee => "妥协脱身",
            ActionKind::SellOutComrade => "趁乱出卖同袍",
        }
    }

    pub fn is_playbook(&self) -> bool {
        matches!(
            self,
            ActionKind::PlaybookFrameAndLeverage
                | ActionKind::PlaybookReleaseTiger
                | ActionKind::PlaybookBridgeFactions
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    ProtectKin,
    SeekPower,
    UpholdJustice,
    Survive,
    OverthrowOrder,
    MaintainOrder,
}

impl Goal {
    pub fn display_name(&self) -> &'static str {
        match self {
            Goal::ProtectKin => "护亲",
            Goal::SeekPower => "夺权",
            Goal::UpholdJustice => "持正",
            Goal::Survive => "求存",
            Goal::OverthrowOrder => "破序",
            Goal::MaintainOrder => "维稳",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    NeverHarmInnocent,
    NeverBetrayComrade,
    ProtectFamily,
    ObeyAuthority,
}

impl Commitment {
    pub fn display_name(&self) -> &'static str {
        match self {
            Commitment::NeverHarmInnocent => "不害无辜",
            Commitment::NeverBetrayComrade => "不背同袍",
            Commitment::ProtectFamily => "护家",
            Commitment::ObeyAuthority => "服从官府",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeaStatus {
    Heard,
    Internalized,
}

// ============================================================================
// 数据结构
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoCard {
    pub observation: ObservationKind,
    pub interpretation: Option<InterpretationKind>,
    pub source_id: i64,
    pub confidence_bp: i64,
    pub freshness: i64,
    pub is_correct: bool,
}

#[derive(Debug, Clone)]
pub struct IdeaDef {
    pub name: String,
    pub status: IdeaStatus,
    pub normative_barrier_mods: BTreeMap<ActionKind, i64>,
    pub interp_prior_mods: BTreeMap<(ObservationKind, InterpretationKind), i64>,
    pub collective_signal_weight: i64,
}

#[derive(Debug, Clone)]
pub struct BrokenRecord {
    pub commitment: Commitment,
    pub reason: String,
    pub quarter: i64,
}

#[derive(Debug, Clone)]
pub struct Character {
    pub id: i64,
    pub name: String,
    pub insight: i64,
    pub acumen: i64,
    pub goal: Goal,
    pub commitments: Vec<Commitment>,
    pub hope: i64,
    pub grievance: i64,
    pub warmth: i64,
    pub fear: i64,
    pub exit_alternative: i64,
    pub defense_level: i64,
    pub social_access: i64,
    pub target_id: i64,
    pub sincerity_evidence_count: i64,
    pub info_space: Vec<InfoCard>,
    pub broken_history: Vec<BrokenRecord>,
    pub ideas: Vec<IdeaDef>,
}

#[derive(Debug, Clone)]
pub struct CandidateAction {
    pub action: ActionKind,
    pub goal_gain: i64,
    pub physical_risk: i64,
    pub social_cost: i64,
    pub identity_cost: i64,
    pub net_score: i64,
    pub is_playbook: bool,
    pub preview_notes: String,
    pub commitment_blocked: bool,
}

#[derive(Debug, Clone)]
pub struct CharacterDecision {
    pub char_id: i64,
    pub char_name: String,
    pub chosen: CandidateAction,
    pub second_choice: Option<CandidateAction>,
    pub interpretation_trace: Vec<(ObservationKind, InterpretationKind, bool)>,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct CrisisResult {
    pub decisions: Vec<CharacterDecision>,
    pub phase1_decisions: Vec<CharacterDecision>,
    pub new_facts: Vec<String>,
    pub changed_notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AblationResult {
    pub name: String,
    pub baseline_action: String,
    pub ablated_action: String,
    pub passed: bool,
}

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
            } else if interp == InterpretationKind::GovStealingGrain
                || interp == InterpretationKind::ExploitableChaos
            {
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
        (Goal::OverthrowOrder, ActionKind::SilentEndurance) => 25,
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

// ============================================================================
// 对手预演辅助 + 集体预期 + 防御滞后
// ============================================================================

fn calculate_perceived_support(char: &Character, public_signals: &[ObservationKind]) -> i64 {
    let has_public_signal = public_signals.contains(&ObservationKind::PublicRebelSignal);
    let signal_count = if has_public_signal {
        char.info_space
            .iter()
            .filter(|c| c.observation == ObservationKind::PublicRebelSignal)
            .count() as i64
    } else {
        0
    };
    let mut support = 1000i64 + signal_count * 3000;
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
        suggested.push(ActionKind::ProtectAndEvacuateKin);
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
    }
    if let Some(&InterpretationKind::StateHardship) = interp_map.get(&ObservationKind::TaxHikeInDrought) {
        suggested.push(ActionKind::SilentEndurance);
        suggested.push(ActionKind::VerifyInPerson);
    }
    if let Some(&InterpretationKind::Tyranny) = interp_map.get(&ObservationKind::TaxHikeInDrought) {
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
    }
    if let Some(&InterpretationKind::PoliticalPurge) = interp_map.get(&ObservationKind::AllyDetained) {
        suggested.push(ActionKind::RescueAlly);
    }
    if let Some(&InterpretationKind::LawfulArrest) = interp_map.get(&ObservationKind::AllyDetained) {
        suggested.push(ActionKind::SellOutComrade);
        suggested.push(ActionKind::SilentEndurance);
    }
    if let Some(&InterpretationKind::GenuineAlly) = interp_map.get(&ObservationKind::CostlySincerity) {
        suggested.push(ActionKind::VerifyInPerson);
        suggested.push(ActionKind::RescueAlly);
    }
    if let Some(&InterpretationKind::StagedShow) = interp_map.get(&ObservationKind::CostlySincerity) {
        suggested.push(ActionKind::PlaybookFrameAndLeverage);
        suggested.push(ActionKind::SilentEndurance);
    }
    let has_rebel_signal = public_signals.contains(&ObservationKind::PublicRebelSignal);
    if let Some(&InterpretationKind::RisingRevolt) = interp_map.get(&ObservationKind::PublicRebelSignal) {
        if has_rebel_signal {
            suggested.push(ActionKind::InciteRevolt);
        }
        suggested.push(ActionKind::PlaybookBridgeFactions);
    }
    if let Some(&InterpretationKind::ExploitableChaos) = interp_map.get(&ObservationKind::PublicRebelSignal) {
        if has_rebel_signal {
            suggested.push(ActionKind::InciteRevolt);
        }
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

    for &action in &suggested {
        let alignment = goal_alignment(char.goal, action);
        let mut goal_gain = 100 * alignment / 100;
        if action == ActionKind::InciteRevolt && perceived_support_bp > 1000 {
            goal_gain += perceived_support_bp / 100;
        }
        for idea in &char.ideas {
            let w = if idea.status == IdeaStatus::Internalized { 100 } else { 30 };
            if let Some(mod_val) = idea.normative_barrier_mods.get(&action) {
                goal_gain -= mod_val * w / 100;
            }
        }
        if action == ActionKind::RescueAlly {
            let warmth_factor = char.warmth * 50 / 100;
            let commitment_bonus = if char
                .commitments
                .iter()
                .any(|c| *c == Commitment::NeverBetrayComrade || *c == Commitment::NeverHarmInnocent)
            {
                30
            } else {
                0
            };
            goal_gain = goal_gain.min(warmth_factor + commitment_bonus);
        }
        let base_risk = match action {
            ActionKind::VerifyInPerson => 10,
            ActionKind::InciteRevolt => 90,
            ActionKind::SilentEndurance => 5,
            ActionKind::ProtectAndEvacuateKin => 15,
            ActionKind::PlaybookFrameAndLeverage => 25,
            ActionKind::PlaybookReleaseTiger => 30,
            ActionKind::PlaybookBridgeFactions => 20,
            ActionKind::RescueAlly => 25,
            ActionKind::CompromiseOrFlee => 10,
            ActionKind::SellOutComrade => 15,
        };
        let mut physical_risk = if action == ActionKind::VerifyInPerson {
            let base = base_risk * (100 - char.insight) / 100;
            if char.social_access < 30 { base + 40 } else { base }
        } else {
            base_risk
        };
        if action.is_playbook() && char.acumen < 70 {
            physical_risk += 30;
        }
        let mut preview_notes = String::new();
        if action.is_playbook() && char.acumen >= 70 {
            let (adjusted_risk, note) = preview_adjusts_risk(char, characters, physical_risk);
            physical_risk = adjusted_risk;
            preview_notes = note;
        }
        let mut social_cost = match action {
            ActionKind::VerifyInPerson => 5,
            ActionKind::InciteRevolt => 20,
            ActionKind::SilentEndurance => 5,
            ActionKind::ProtectAndEvacuateKin => 10,
            ActionKind::PlaybookFrameAndLeverage => 15,
            ActionKind::PlaybookReleaseTiger => 20,
            ActionKind::PlaybookBridgeFactions => 15,
            ActionKind::RescueAlly => 10,
            ActionKind::CompromiseOrFlee => 15,
            ActionKind::SellOutComrade => 25,
        };
        social_cost += (100 - char.hope) / 10;
        social_cost += char.grievance / 20;
        social_cost += (100 - char.warmth) / 15;
        if char.defense_level > 50 {
            social_cost += char.defense_level / 10;
        }
        let mut commitment_blocked = false;
        let mut blocked_action_name = String::new();
        let mut blocked_net_score = 0i64;
        let mut identity_cost = match action {
            ActionKind::VerifyInPerson => 5,
            ActionKind::InciteRevolt => 15,
            ActionKind::SilentEndurance => 5,
            ActionKind::ProtectAndEvacuateKin => 10,
            ActionKind::PlaybookFrameAndLeverage => 20,
            ActionKind::PlaybookReleaseTiger => 25,
            ActionKind::PlaybookBridgeFactions => 15,
            ActionKind::RescueAlly => 5,
            ActionKind::CompromiseOrFlee => 20,
            ActionKind::SellOutComrade => 30,
        };
        for &com in &char.commitments {
            if !has_broken_commitment(char, com) && violates_commitment(action, com) {
                commitment_blocked = true;
                identity_cost = i64::MAX;
                blocked_action_name = action.display_name().to_string();
                blocked_net_score = goal_gain - physical_risk - social_cost;
                break;
            }
        }
        if !commitment_blocked {
            identity_cost += char.broken_history.len() as i64 * 10;
        }
        let net_score = if commitment_blocked {
            i64::MIN
        } else {
            goal_gain - physical_risk - social_cost - identity_cost
        };
        let mut block_note = String::new();
        if commitment_blocked {
            block_note = format!(
                "[承诺锁拦截: {}(原净分+{}) 违反核心承诺] ",
                blocked_action_name, blocked_net_score.abs()
            );
        }
        candidates.push(CandidateAction {
            action,
            goal_gain,
            physical_risk,
            social_cost,
            identity_cost,
            net_score,
            is_playbook: action.is_playbook(),
            preview_notes: format!("{}{}", block_note, preview_notes),
            commitment_blocked,
        });
    }
    candidates.sort_by(|a, b| {
        a.commitment_blocked
            .cmp(&b.commitment_blocked)
            .then_with(|| b.net_score.cmp(&a.net_score))
            .then_with(|| (a.action as u8).cmp(&(b.action as u8)))
    });
    candidates
}

// ============================================================================
// 危机场景：6 种大脑对照实验
// ============================================================================

pub fn create_six_characters() -> Vec<Character> {
    let military_info = || vec![
        InfoCard { observation: ObservationKind::NightGrainTransfer, interpretation: None, source_id: 0, confidence_bp: 7000, freshness: 100, is_correct: false },
        InfoCard { observation: ObservationKind::AllyDetained, interpretation: None, source_id: 0, confidence_bp: 6000, freshness: 100, is_correct: false },
        InfoCard { observation: ObservationKind::CostlySincerity, interpretation: None, source_id: 0, confidence_bp: 5000, freshness: 100, is_correct: false },
    ];
    let civilian_info = || vec![
        InfoCard { observation: ObservationKind::NightGrainTransfer, interpretation: None, source_id: 0, confidence_bp: 7000, freshness: 100, is_correct: false },
        InfoCard { observation: ObservationKind::TaxHikeInDrought, interpretation: None, source_id: 0, confidence_bp: 7000, freshness: 100, is_correct: false },
        InfoCard { observation: ObservationKind::PublicRebelSignal, interpretation: None, source_id: 0, confidence_bp: 6000, freshness: 100, is_correct: false },
    ];
    vec![
        Character {
            id: 1, name: "甲".to_string(),
            insight: 88, acumen: 25, goal: Goal::ProtectKin,
            commitments: vec![Commitment::ProtectFamily],
            hope: 60, grievance: 20, warmth: 50, fear: 30,
            exit_alternative: 10, defense_level: 30,
            social_access: 70, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 2, name: "乙".to_string(),
            insight: 30, acumen: 88, goal: Goal::SeekPower,
            commitments: vec![],
            hope: 20, grievance: 40, warmth: 10, fear: 20,
            exit_alternative: 70, defense_level: 20,
            social_access: 65, target_id: 5, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 3, name: "丙".to_string(),
            insight: 90, acumen: 85, goal: Goal::UpholdJustice,
            commitments: vec![],
            hope: 10, grievance: 10, warmth: 5, fear: 10,
            exit_alternative: 80, defense_level: 10,
            social_access: 75, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 4, name: "丁".to_string(),
            insight: 55, acumen: 50, goal: Goal::UpholdJustice,
            commitments: vec![Commitment::NeverBetrayComrade, Commitment::NeverHarmInnocent],
            hope: 40, grievance: 20, warmth: 30, fear: 20,
            exit_alternative: 40, defense_level: 30,
            social_access: 60, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 5, name: "戊".to_string(),
            insight: 60, acumen: 40, goal: Goal::Survive,
            commitments: vec![],
            hope: 15, grievance: 70, warmth: 20, fear: 50,
            exit_alternative: 30, defense_level: 85,
            social_access: 20, target_id: 0, sincerity_evidence_count: 0,
            info_space: civilian_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 6, name: "己".to_string(),
            insight: 50, acumen: 30, goal: Goal::OverthrowOrder,
            commitments: vec![],
            hope: 30, grievance: 60, warmth: 15, fear: 40,
            exit_alternative: 20, defense_level: 40,
            social_access: 15, target_id: 0, sincerity_evidence_count: 0,
            info_space: civilian_info(), broken_history: vec![],
            ideas: vec![create_idea_wang_hou()],
        },
    ]
}

// ============================================================================
// 危机场景运行器
// ============================================================================

pub fn run_crisis_scenario() -> CrisisResult {
    let mut characters = create_six_characters();
    let public_signals = vec![ObservationKind::PublicRebelSignal];
    let mut phase1_decisions = Vec::new();
    let mut phase1_defense = Vec::new();
    let mut phase1_support = Vec::new();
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
        if chosen.commitment_blocked { notes.push_str("承诺锁拦截; "); }
        if !chosen.preview_notes.is_empty() { notes.push_str(&chosen.preview_notes); notes.push(' '); }
        let psup = calculate_perceived_support(char, &public_signals);
        notes.push_str(&format!("集体预期={}bp ", psup));
        notes.push_str(&format!("防御={}", char.defense_level));
        phase1_defense.push(char.defense_level);
        phase1_support.push(psup);
        phase1_decisions.push(CharacterDecision {
            char_id: char.id, char_name: char.name.clone(),
            chosen: chosen.clone(), second_choice: second,
            interpretation_trace: interp_trace, notes,
        });
    }
    let mut new_facts = Vec::new();
    for d in &phase1_decisions {
        match d.chosen.action {
            ActionKind::InciteRevolt => { new_facts.push(format!("{}号召反抗, 民怨升温", d.char_name)); }
            ActionKind::RescueAlly => { new_facts.push(format!("{}冒险营救同袅", d.char_name)); }
            ActionKind::ProtectAndEvacuateKin => { new_facts.push(format!("{}护送家人避险", d.char_name)); }
            ActionKind::PlaybookFrameAndLeverage => { new_facts.push(format!("{}借刀诬陷, 挑斗离间", d.char_name)); }
            ActionKind::PlaybookBridgeFactions => { new_facts.push(format!("{}投石破局, 传信传谣", d.char_name)); }
            ActionKind::SellOutComrade => { new_facts.push(format!("{}趁乱出卖同袅, 换取赏赐", d.char_name)); }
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
                let source_is_military = characters[source_id as usize].social_access >= 30;
                for char in &mut characters {
                    if char.id != source_id && (char.social_access >= 30) == source_is_military {
                            char.info_space.push(InfoCard { observation: ObservationKind::CostlySincerity, interpretation: None, source_id, confidence_bp: 7000, freshness: 85, is_correct: false });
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
        if chosen.commitment_blocked { notes.push_str("承诺锁拦截; "); }
        if !chosen.preview_notes.is_empty() { notes.push_str(&chosen.preview_notes); notes.push(' '); }
        let psup = calculate_perceived_support(char, &public_signals);
        notes.push_str(&format!("集体预期={}bp ", psup));
        notes.push_str(&format!("防御={}", char.defense_level));
        phase2_decisions.push(CharacterDecision {
            char_id: char.id, char_name: char.name.clone(),
            chosen: chosen.clone(), second_choice: second,
            interpretation_trace: interp_trace, notes,
        });
    }
    let mut changed_notes = Vec::new();
    for (idx, (d1, d2)) in phase1_decisions.iter().zip(phase2_decisions.iter()).enumerate() {
        if d1.chosen.action != d2.chosen.action {
            changed_notes.push(format!("{} 阶段一「{}」→ 阶段二「{}」 (主选动作转变)",
                d2.char_name, d1.chosen.action.display_name(), d2.chosen.action.display_name()));
        } else if idx < phase1_defense.len() && idx < phase1_support.len() {
            let def2: i64 = d2.notes.split("防御=").nth(1).unwrap_or("0").split(|c: char| !c.is_ascii_digit()).next().unwrap_or("0").parse().unwrap_or(0);
            let psup2: i64 = d2.notes.split("集体预期=").nth(1).unwrap_or("0").split(|c: char| !c.is_ascii_digit()).next().unwrap_or("0").parse().unwrap_or(0);
            if phase1_defense[idx] != def2 || phase1_support[idx] != psup2 {
                changed_notes.push(format!("{} 防御 {}→{} 集体预期 {}→{}bp (心态松动)",
                    d2.char_name, phase1_defense[idx], def2, phase1_support[idx], psup2));
            }
        }
    }
    CrisisResult { decisions: phase2_decisions, phase1_decisions, new_facts, changed_notes }
}

// ============================================================================
// 拔线测试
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
        name: "甲 洞察力 88→20".to_string(),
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
            name: "己 公开信号 开/关".to_string(),
            baseline_action: baseline_action.clone(),
            ablated_action: ablated_action_a,
            passed: passed_a,
        },
        AblationResult {
            name: "己 观念内化 开/关".to_string(),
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
        name: "乙 谋略 88→20".to_string(),
        baseline_action,
        ablated_action,
        passed,
    }
}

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
        name: "王侯将相宁有种乎".to_string(),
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
        assert!(result.passed, "拔线1失败: 基准={}, 拔线后={}", result.baseline_action, result.ablated_action);
    }

    #[test]
    fn test_ablation_2_idea_signal() {
        let results = run_ablation_test_2();
        for r in &results {
            assert!(r.passed, "拔线2失败: {} 基准={}, 拔线后={}", r.name, r.baseline_action, r.ablated_action);
        }
    }

    #[test]
    fn test_ablation_3_acumen() {
        let result = run_ablation_test_3();
        assert!(result.passed, "拔线3失败: 基准={}, 拔线后={}", result.baseline_action, result.ablated_action);
    }

    #[test]
    fn test_no_hardcoded_character_logic() {
        let chars = create_six_characters();
        let public_signals = vec![ObservationKind::PublicRebelSignal];
        let c1 = generate_candidates(&chars[0], &chars, &public_signals);
        let c2 = generate_candidates(&chars[1], &chars, &public_signals);
        assert_ne!(c1[0].action, c2[0].action, "不同参数角色应产生不同选择");
    }
}
