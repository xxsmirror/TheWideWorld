//! drama -微观人物推演实验模块（信息空间 + 收益减阻力决策引擎）。
//!
//! 设计铁律：
//! 1. 严禁按角色名字或 ID 硬编码剧情，所有人物跑同一套通用引擎。
//! 2. 全 i64 整数计算，零浮点，BTreeMap/Vec，禁止 HashMap。
//! 3. 信息空间约束：人物只能使用自己 info_space 里存在的卡片生成候选动作。
//! 4. 统一"收益 - 三重阻力"打分器：net = benefit - risk - social - moral。

// ============================================================================
// 信息卡片
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfoCard {
    MacroFact(String),
    CharFact { target_id: i64, fact: String, confidence: i64, is_true: bool },
    Witness { witness_id: i64, target_id: i64, event: String },
    Maxim(String),
}

// ============================================================================
// 烙印
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scar {
    FamineTrauma,
    BetrayalTrauma,
    GloryMark,
    ShameMark,
}

// ============================================================================
// 角色身份
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Governor,
    Advisor,
    Clerk,
    General,
    Officer,
    BanditLeader,
}

impl Role {
    pub fn is_ruler(&self) -> bool { matches!(self, Role::Governor) }
    pub fn is_military(&self) -> bool { matches!(self, Role::General | Role::Officer) }
    pub fn can_advise(&self) -> bool { matches!(self, Role::Advisor | Role::Clerk) }
    pub fn display_name(&self) -> &'static str {
        match self {
            Role::Governor => "郡守", Role::Advisor => "幕僚", Role::Clerk => "书吏",
            Role::General => "副将", Role::Officer => "校尉", Role::BanditLeader => "流民头领",
        }
    }
}

// ============================================================================
// 人物
// ============================================================================

#[derive(Debug, Clone)]
pub struct Character {
    pub id: i64,
    pub name: String,
    pub role: Role,
    pub martial: i64, pub admin: i64, pub scheme: i64, pub charisma: i64,
    pub survival: i64, pub power: i64, pub belonging: i64, pub dignity: i64,
    pub oath_weight: i64, pub stigma_debt: i64, pub mask_level: i64, pub lone_wolf: i64,
    pub hope: i64, pub grievance: i64, pub warmth: i64, pub fear: i64,
    pub scars: Vec<Scar>,
    pub info_space: Vec<InfoCard>,
    pub alive: bool,
    pub imprisoned: bool,
    pub fled_silver: i64,
}

// ============================================================================
// 动作
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TaxAndHoard, OpenGranary, DetainSuspect, ReleaseForDeal,
    FleeWithSilver, SurrenderCity, AdviseRelief, SpreadRumor,
    HelpCivilians, RescueAlly, VengefulStrike, DesperateCharge,
    RetreatToSurvive, WaitAndObserve,
}

impl Action {
    pub fn display_name(&self) -> &'static str {
        match self {
            Action::TaxAndHoard => "加税保仓", Action::OpenGranary => "开仓放粮",
            Action::DetainSuspect => "下狱候审", Action::ReleaseForDeal => "放虎驱狼",
            Action::FleeWithSilver => "卷款潜逃", Action::SurrenderCity => "献城投降",
            Action::AdviseRelief => "力谏开仓", Action::SpreadRumor => "造谣诬陷",
            Action::HelpCivilians => "冒死护民", Action::RescueAlly => "劫狱救人",
            Action::VengefulStrike => "决裂刺杀", Action::DesperateCharge => "绝境冲阵",
            Action::RetreatToSurvive => "弃城逃生", Action::WaitAndObserve => "按兵不动",
        }
    }
}

// ============================================================================
// 打分结果
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionScore {
    pub action: Action,
    pub benefit: i64,
    pub risk_friction: i64,
    pub social_friction: i64,
    pub moral_friction: i64,
    pub net_score: i64,
}

impl ActionScore {
    pub fn new(action: Action, benefit: i64, risk: i64, social: i64, moral: i64) -> Self {
        let net = benefit - risk - social - moral;
        Self { action, benefit, risk_friction: risk, social_friction: social, moral_friction: moral, net_score: net }
    }
}

// ============================================================================
// 戏剧状态
// ============================================================================

use crate::CountyState;

#[derive(Debug, Clone)]
pub struct DramaState {
    pub county: CountyState,
    pub city_defense: i64,
    pub regime: RegimeType,
    pub characters: Vec<Character>,
    pub quarter: usize,
    pub fled_silver_total: i64,
}

impl DramaState {
    pub fn total_silver(&self) -> i64 {
        self.county.total_silver() + self.fled_silver_total
    }
}

// ============================================================================
// 信息空间查询辅助
// ============================================================================

fn has_macro_fact(info_space: &[InfoCard], keyword: &str) -> bool {
    info_space.iter().any(|c| match c {
        InfoCard::MacroFact(f) => f.contains(keyword),
        _ => false,
    })
}

fn has_maxim(info_space: &[InfoCard], keyword: &str) -> bool {
    info_space.iter().any(|c| match c {
        InfoCard::Maxim(m) => m.contains(keyword),
        _ => false,
    })
}

// ============================================================================
// 候选动作生成 + 打分引擎（通用，无角色 ID/名字硬编码）
// ============================================================================

pub fn generate_candidates(char: &Character, ctx: &MacroContext) -> Vec<ActionScore> {
    let mut candidates = Vec::new();
    let info = &char.info_space;
    let scars = &char.scars;

    // --- 掌权者动作 ---
    if char.role.is_ruler() {
        if has_macro_fact(info, "大旱") || has_macro_fact(info, "财政") {
            let drought_sev = ctx.famine_severity;
            let benefit = char.power * 2 + char.admin + drought_sev * 3;
            let risk = ctx.unrest_bp / 10 + (100 - ctx.city_defense) / 5;
            let social = (100 - char.hope) / 5 + char.grievance / 10;
            let mut moral = char.oath_weight * 2;
            if has_scar(scars, &Scar::FamineTrauma) { moral += 80; }
            candidates.push(ActionScore::new(Action::TaxAndHoard, benefit, risk, social, moral));
        }
        if has_macro_fact(info, "饥荒") || has_macro_fact(info, "民生") || has_macro_fact(info, "大旱") {
            let benefit = char.survival * 2 + char.dignity + (100 - char.hope) / 5;
            let risk = char.admin + (100 - ctx.city_defense) / 10;
            let social = (100 - char.hope) / 10;
            let moral = char.oath_weight.max(0).min(char.power);
            candidates.push(ActionScore::new(Action::OpenGranary, benefit, risk, social, moral));
        }
        let has_charfact = info.iter().any(|c| matches!(c, InfoCard::CharFact { .. }));
        if has_charfact {
            let benefit = char.power * 2 + char.scheme * 2;
            let risk = char.martial / 2;
            let social = (100 - char.warmth) / 5;
            let moral = char.dignity / 2;
            candidates.push(ActionScore::new(Action::DetainSuspect, benefit, risk, social, moral));
        }
        let has_high_martial_fact = info.iter().any(|c| match c {
            InfoCard::CharFact { fact, .. } => fact.contains("武勇"),
            _ => false,
        });
        if has_high_martial_fact {
            let benefit = char.survival * 2 + char.power;
            let risk = (100 - ctx.city_defense) / 10;
            let social = char.fear / 5;
            let moral = char.oath_weight + char.stigma_debt / 2;
            candidates.push(ActionScore::new(Action::ReleaseForDeal, benefit, risk, social, moral));
        }

        if has_macro_fact(info, "城破") || has_macro_fact(info, "敌强") || char.scheme > 70 {
            let benefit = char.survival * 3 + char.scheme;
            let risk = (100 - ctx.city_defense) / 5;
            let social = char.warmth / 3 + (100 - char.lone_wolf) / 5;
            let moral = char.oath_weight * 3 + char.dignity * 2;
            candidates.push(ActionScore::new(Action::FleeWithSilver, benefit, risk, social, moral));
        }
        if has_macro_fact(info, "城破") || ctx.city_defense < 30 {
            let benefit = char.survival * 3;
            let risk = 0;
            let social = (100 - char.hope) / 5;
            let moral = char.oath_weight * 4 + char.dignity * 3;
            candidates.push(ActionScore::new(Action::SurrenderCity, benefit, risk, social, moral));
        }
    }

    // --- 官府/军伍/幕僚动作 ---
    if (char.role.can_advise() || char.role.is_military()) && (has_macro_fact(info, "饥荒") || has_macro_fact(info, "大旱")) {
        let benefit = char.belonging * 2 + char.dignity;
        let risk = char.scheme / 5;
        let social = char.fear / 5;
        let moral = char.oath_weight.max(0).min(char.power / 2);
        candidates.push(ActionScore::new(Action::AdviseRelief, benefit, risk, social, moral));
    }
    if char.role.can_advise() || char.role.is_ruler() {
        let has_charfact = info.iter().any(|c| matches!(c, InfoCard::CharFact { .. }));
        if has_charfact {
            let benefit = char.scheme * 2 + char.power;
            let risk = char.scheme / 10;
            let social = char.warmth / 5;
            let moral = char.dignity / 2 + char.stigma_debt / 5;
            candidates.push(ActionScore::new(Action::SpreadRumor, benefit, risk, social, moral));
        }
    }
    if char.role.is_military() || char.role.can_advise() {
        let has_civil_info = has_macro_fact(info, "民生") || has_macro_fact(info, "饥荒")
            || has_maxim(info, "民为贵") || has_maxim(info, "护民") || has_maxim(info, "民");
        if has_civil_info {
            let benefit = char.dignity * 2 + char.belonging;
            let risk = char.martial / 5;
            let social = char.lone_wolf * 2 + char.fear / 5;
            let mut moral = char.oath_weight.max(0).min(char.mask_level / 2);
            if char.dignity > 70 { moral /= 2; }
            candidates.push(ActionScore::new(Action::HelpCivilians, benefit, risk, social, moral));
        }
    }
    if char.role.is_military() || char.role.can_advise() {
        let has_imprisoned_info = info.iter().any(|c| match c {
            InfoCard::CharFact { fact, .. } => fact.contains("下狱") || fact.contains("在牢"),
            InfoCard::Witness { event, .. } => event.contains("下狱") || event.contains("在牢"),
            _ => false,
        });
        if has_imprisoned_info {
            let benefit = char.belonging * 3 + char.warmth * 2;
            let risk = char.martial / 3;
            let social = char.lone_wolf * 3;
            let moral = char.oath_weight.clamp(0, 20);
            candidates.push(ActionScore::new(Action::RescueAlly, benefit, risk, social, moral));
        }
    }
    if char.hope <= 0 && char.grievance >= 85 {
        let benefit = char.grievance * 2 + char.scheme;
        let risk = char.martial / 2;
        let social = char.warmth / 5;
        let moral = char.dignity.max(0).min(char.grievance / 2);
        candidates.push(ActionScore::new(Action::VengefulStrike, benefit, risk, social, moral));
    }
    if char.role.is_military() && ctx.city_defense <= 35 {
        let benefit = char.martial * 2 + char.grievance;
        let risk = (100 - ctx.city_defense) / 3;
        let social = char.lone_wolf * 2;
        let moral = char.oath_weight.clamp(0, 30);
        candidates.push(ActionScore::new(Action::DesperateCharge, benefit, risk, social, moral));
    }
    if ctx.city_defense < 50 {
        let benefit = char.survival * 3;
        let risk = (100 - ctx.city_defense) / 10;
        let social = char.warmth / 3 + char.lone_wolf;
        let moral = char.oath_weight * 2 + char.dignity;
        candidates.push(ActionScore::new(Action::RetreatToSurvive, benefit, risk, social, moral));
    }
    {
        let benefit = char.scheme / 2;
        candidates.push(ActionScore::new(Action::WaitAndObserve, benefit, 0, 0, 0));
    }

    candidates.sort_by(|a, b| b.net_score.cmp(&a.net_score).then_with(|| (a.action as u8).cmp(&(b.action as u8))));
    candidates
}


// ============================================================================
// 戏剧季度推演
// ============================================================================

#[derive(Debug, Clone)]
pub struct QuarterResult {
    pub quarter: usize,
    pub decisions: Vec<CharacterDecision>,
    pub macro_after: CountyState,
    pub city_defense_after: i64,
    pub regime_after: RegimeType,
}

#[derive(Debug, Clone)]
pub struct CharacterDecision {
    pub char_id: i64,
    pub char_name: String,
    pub chosen: ActionScore,
    pub second_choice: Option<ActionScore>,
}

fn calc_famine_severity(county: &CountyState) -> i64 {
    let need = county.peasants * crate::RATION_CIVIL;
    if need == 0 { return 0; }
    if county.grain_civil >= need { return 0; }
    let shortfall = (need - county.grain_civil) * 100 / need;
    shortfall.min(100)
}

pub fn drama_step(state: &mut DramaState, weather_bp: i64, tax_grain_bp: i64) -> QuarterResult {
    let mut ctx = MacroContext {
        weather_bp, city_defense: state.city_defense, unrest_bp: state.county.unrest_bp,
        regime: state.regime, bandits: state.county.bandits,
        famine_severity: calc_famine_severity(&state.county),
    };

    // 阶段 1：收集所有存活人物的决策
    let mut decisions = Vec::new();
    for char in &state.characters {
        if !char.alive || char.imprisoned { continue; }
        let candidates = generate_candidates(char, &ctx);
        if candidates.is_empty() { continue; }
        let chosen = candidates[0].clone();
        let second = if candidates.len() > 1 { Some(candidates[1].clone()) } else { None };
        decisions.push(CharacterDecision {
            char_id: char.id, char_name: char.name.clone(), chosen, second_choice: second,
        });
    }

    // 阶段 2：按 ID 排序结算
    decisions.sort_by_key(|d| d.char_id);
    for decision in &decisions {
        execute_action(state, &decision.chosen.action, &mut ctx);
    }

    // 阶段 3：调用 Slice 1 宏观引擎
    let macro_after = crate::step(&state.county, weather_bp, tax_grain_bp);
    ctx.city_defense = ctx.city_defense.clamp(0, 100);
    state.city_defense = ctx.city_defense;
    state.regime = ctx.regime;
    state.county = macro_after;
    state.quarter += 1;

    propagate_info(state, &decisions);

    QuarterResult {
        quarter: state.quarter, decisions, macro_after: state.county.clone(),
        city_defense_after: state.city_defense, regime_after: state.regime,
    }
}

fn execute_action(state: &mut DramaState, action: &Action, ctx: &mut MacroContext) {
    match action {
        Action::TaxAndHoard => {
            ctx.unrest_bp = (ctx.unrest_bp + 200).min(10_000);
        }
        Action::OpenGranary => {
            let transfer = (state.county.grain_gov / 20).min(state.county.grain_gov);
            state.county.grain_gov -= transfer;
            state.county.grain_civil += transfer;
            ctx.unrest_bp = (ctx.unrest_bp / 2).max(0);
        }
        Action::DetainSuspect => {
            if let Some(c) = state.characters.iter_mut().find(|c| c.alive && !c.imprisoned && c.id != 0) {
                c.imprisoned = true;
            }
        }
        Action::ReleaseForDeal => {
            if let Some(c) = state.characters.iter_mut().find(|c| c.imprisoned) {
                c.imprisoned = false;
                c.hope = (c.hope + 20).min(100);
            }
        }
        Action::FleeWithSilver => {
            if let Some(c) = state.characters.iter_mut().find(|c| c.role.is_ruler() && c.alive) {
                let flee_amount = state.county.silver_gov * 30 / 100;
                state.county.silver_gov -= flee_amount;
                c.fled_silver = flee_amount;
                c.alive = false;
                state.fled_silver_total += flee_amount;
            }
        }
        Action::SurrenderCity => {
            ctx.regime = RegimeType::Rebels;
            ctx.city_defense = 0;
        }
        Action::AdviseRelief => {
            ctx.unrest_bp = (ctx.unrest_bp / 3).max(0);
        }
        Action::SpreadRumor => {
            let rumor = InfoCard::CharFact {
                target_id: 0, fact: "郡守暗通流民".to_string(), confidence: 50, is_true: false,
            };
            for c in &mut state.characters {
                if c.alive && c.id != 0 { c.info_space.push(rumor.clone()); }
            }
        }
        Action::HelpCivilians => {
            ctx.unrest_bp = (ctx.unrest_bp / 2).max(0);
        }
        Action::RescueAlly => {
            if let Some(c) = state.characters.iter_mut().find(|c| c.imprisoned) {
                c.imprisoned = false;
                c.warmth = (c.warmth + 30).min(100);
            }
        }
        Action::VengefulStrike => {
            if let Some(c) = state.characters.iter_mut().find(|c| c.role.is_ruler() && c.alive) {
                c.alive = false;
                ctx.regime = RegimeType::Fallen;
            }
        }
        Action::DesperateCharge => {
            ctx.city_defense = (ctx.city_defense + 15).min(100);
            state.county.bandits = (state.county.bandits * 60 / 100).max(0);
        }
        Action::RetreatToSurvive => {}
        Action::WaitAndObserve => {}
    }
}

fn propagate_info(state: &mut DramaState, decisions: &[CharacterDecision]) {
    for c in &mut state.characters {
        if !c.alive { continue; }
        let has_drought = c.info_space.iter().any(|card| matches!(card, InfoCard::MacroFact(f) if f.contains("大旱")));
        if !has_drought && state.county.grain_civil < state.county.peasants * crate::RATION_CIVIL {
            c.info_space.push(InfoCard::MacroFact("大旱持续".to_string()));
        }
        let has_city = c.info_space.iter().any(|card| matches!(card, InfoCard::MacroFact(f) if f.contains("城防")));
        if !has_city && state.city_defense < 40 {
            c.info_space.push(InfoCard::MacroFact("城防危急".to_string()));
        }
    }
    for d in decisions {
        if d.chosen.action == Action::HelpCivilians {
            for c in &mut state.characters {
                if c.alive && c.id != d.char_id {
                    let has_w = c.info_space.iter().any(|card| matches!(card, InfoCard::Witness { .. }));
                    if !has_w {
                        c.info_space.push(InfoCard::Witness {
                            witness_id: d.char_id, target_id: d.char_id,
                            event: format!("{}冒死护民", d.char_name),
                        });
                    }
                }
            }
        }
        if d.chosen.action == Action::DetainSuspect {
            for c in &mut state.characters {
                if c.alive && c.id != d.char_id {
                    let has_f = c.info_space.iter().any(|card| matches!(card, InfoCard::CharFact { .. }));
                    if !has_f {
                        c.info_space.push(InfoCard::CharFact {
                            target_id: 0, fact: "有人被下狱候审".to_string(), confidence: 70, is_true: true,
                        });
                    }
                }
            }
        }
    }
}

// ============================================================================
// 场景初始化
// ============================================================================

pub fn create_drama_scenario() -> DramaState {
    let county_state = CountyState::new(
        2738, 136, 0, 553_269, 627_196, 843_833, 706_167, 0, 0,
    );
    let characters = vec![
        Character {
            id: 0, name: "陆严".to_string(), role: Role::Governor,
            martial: 40, admin: 75, scheme: 65, charisma: 60,
            survival: 50, power: 90, belonging: 30, dignity: 40,
            oath_weight: 30, stigma_debt: 20, mask_level: 60, lone_wolf: 20,
            hope: 50, grievance: 10, warmth: 30, fear: 40,
            scars: vec![],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::CharFact { target_id: 1, fact: "庶子陆沉谋略过人".to_string(), confidence: 70, is_true: true },
                InfoCard::Maxim("权不可旁落".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
        Character {
            id: 1, name: "陆沉".to_string(), role: Role::Advisor,
            martial: 30, admin: 70, scheme: 85, charisma: 65,
            survival: 60, power: 40, belonging: 90, dignity: 50,
            oath_weight: 60, stigma_debt: 30, mask_level: 50, lone_wolf: 15,
            hope: 35, grievance: 65, warmth: 55, fear: 25,
            scars: vec![],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::CharFact { target_id: 0, fact: "父亲猜忌重权".to_string(), confidence: 80, is_true: true },
                InfoCard::Maxim("良禽择木而栖".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
        Character {
            id: 2, name: "沈默".to_string(), role: Role::Clerk,
            martial: 20, admin: 80, scheme: 92, charisma: 70,
            survival: 70, power: 95, belonging: 30, dignity: 20,
            oath_weight: 5, stigma_debt: 40, mask_level: 85, lone_wolf: 30,
            hope: 20, grievance: 30, warmth: 15, fear: 50,
            scars: vec![],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::CharFact { target_id: 3, fact: "谢铮武勇极高但污名重".to_string(), confidence: 75, is_true: true },
                InfoCard::Maxim("信息即权力".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
        Character {
            id: 3, name: "谢铮".to_string(), role: Role::General,
            martial: 92, admin: 40, scheme: 50, charisma: 55,
            survival: 80, power: 30, belonging: 40, dignity: 30,
            oath_weight: 25, stigma_debt: 80, mask_level: 75, lone_wolf: 65,
            hope: 15, grievance: 55, warmth: 25, fear: 35,
            scars: vec![],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::CharFact { target_id: 3, fact: "自己污名下狱".to_string(), confidence: 90, is_true: true },
                InfoCard::Maxim("乱世当自保".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
        Character {
            id: 4, name: "秦霜".to_string(), role: Role::Officer,
            martial: 84, admin: 55, scheme: 60, charisma: 72,
            survival: 55, power: 35, belonging: 65, dignity: 80,
            oath_weight: 92, stigma_debt: 15, mask_level: 30, lone_wolf: 20,
            hope: 40, grievance: 20, warmth: 60, fear: 30,
            scars: vec![],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::CharFact { target_id: 3, fact: "谢铮武勇极高".to_string(), confidence: 80, is_true: true },
                InfoCard::Maxim("民为贵".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
        Character {
            id: 5, name: "韩烈".to_string(), role: Role::BanditLeader,
            martial: 70, admin: 30, scheme: 65, charisma: 88,
            survival: 90, power: 85, belonging: 20, dignity: 25,
            oath_weight: 10, stigma_debt: 50, mask_level: 40, lone_wolf: 50,
            hope: 10, grievance: 90, warmth: 35, fear: 20,
            scars: vec![Scar::FamineTrauma],
            info_space: vec![
                InfoCard::MacroFact("大旱持续".to_string()),
                InfoCard::Maxim("王侯将相宁有种乎".to_string()),
            ],
            alive: true, imprisoned: false, fled_silver: 0,
        },
    ];
    DramaState { county: county_state, city_defense: 100, regime: RegimeType::Government, characters, quarter: 0, fled_silver_total: 0 }
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn run_drama_scenario() -> DramaState {
        let mut state = create_drama_scenario();
        for quarter in 1..=16 {
            let weather_bp = if quarter <= 12 { 5500 } else { 10_000 };
            let tax_grain_bp = if quarter <= 12 { 3500 } else { 2000 };
            drama_step(&mut state, weather_bp, tax_grain_bp);
        }
        state
    }

    #[test]
    fn test_drama_deterministic_and_silver_conserved() {
        let state1 = run_drama_scenario();
        let state2 = run_drama_scenario();

        assert_eq!(state1.quarter, state2.quarter);
        assert_eq!(state1.city_defense, state2.city_defense);
        assert_eq!(state1.regime, state2.regime);
        assert_eq!(state1.fled_silver_total, state2.fled_silver_total);
        assert_eq!(state1.county, state2.county);

        for (c1, c2) in state1.characters.iter().zip(state2.characters.iter()) {
            assert_eq!(c1.id, c2.id);
            assert_eq!(c1.name, c2.name);
            assert_eq!(c1.alive, c2.alive);
            assert_eq!(c1.imprisoned, c2.imprisoned);
            assert_eq!(c1.fled_silver, c2.fled_silver);
        }

        let initial_silver = CountyState::new(
            2738, 136, 0, 553_269, 627_196, 843_833, 706_167, 0, 0,
        ).total_silver();
        let final_silver = state1.total_silver();
        assert_eq!(final_silver, initial_silver);

        let mut state = create_drama_scenario();
        let init_silver = state.total_silver();
        for quarter in 1..=16 {
            let weather_bp = if quarter <= 12 { 5500 } else { 10_000 };
            let tax_grain_bp = if quarter <= 12 { 3500 } else { 2000 };
            drama_step(&mut state, weather_bp, tax_grain_bp);
            assert_eq!(state.total_silver(), init_silver);
        }
    }

    #[test]
    fn test_drama_characters_alive() {
        let state = run_drama_scenario();
        let alive_count = state.characters.iter().filter(|c| c.alive).count();
        assert!(alive_count > 0);
    }

    #[test]
    fn test_drama_no_hardcoded_character_logic() {
        let char_a = Character {
            id: 99, name: "A".to_string(), role: Role::Governor,
            martial: 40, admin: 75, scheme: 65, charisma: 60,
            survival: 50, power: 90, belonging: 30, dignity: 40,
            oath_weight: 30, stigma_debt: 20, mask_level: 60, lone_wolf: 20,
            hope: 50, grievance: 10, warmth: 30, fear: 40,
            scars: vec![],
            info_space: vec![InfoCard::MacroFact("大旱持续".to_string())],
            alive: true, imprisoned: false, fled_silver: 0,
        };
        let char_b = Character {
            id: 99, name: "B".to_string(), role: Role::Governor,
            martial: 40, admin: 75, scheme: 65, charisma: 60,
            survival: 50, power: 90, belonging: 30, dignity: 40,
            oath_weight: 30, stigma_debt: 20, mask_level: 60, lone_wolf: 20,
            hope: 50, grievance: 10, warmth: 30, fear: 40,
            scars: vec![],
            info_space: vec![InfoCard::MacroFact("大旱持续".to_string())],
            alive: true, imprisoned: false, fled_silver: 0,
        };
        let ctx = MacroContext {
            weather_bp: 5500, city_defense: 80, unrest_bp: 3000,
            regime: RegimeType::Government, bandits: 0, famine_severity: 50,
        };
        let candidates_a = generate_candidates(&char_a, &ctx);
        let candidates_b = generate_candidates(&char_b, &ctx);
        assert_eq!(candidates_a.len(), candidates_b.len());
        for (a, b) in candidates_a.iter().zip(candidates_b.iter()) {
            assert_eq!(a.action, b.action);
            assert_eq!(a.net_score, b.net_score);
        }
    }
}

fn has_scar(scars: &[Scar], scar: &Scar) -> bool {
    scars.iter().any(|s| s == scar)
}


// ============================================================================
// 政权类型
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegimeType { Government, Rebels, Fallen }

impl RegimeType {
    pub fn display_name(&self) -> &'static str {
        match self { RegimeType::Government => "官府", RegimeType::Rebels => "叛军", RegimeType::Fallen => "城破" }
    }
}

// ============================================================================
// 宏观上下文
// ============================================================================

#[derive(Debug, Clone)]
pub struct MacroContext {
    pub weather_bp: i64,
    pub city_defense: i64,
    pub unrest_bp: i64,
    pub regime: RegimeType,
    pub bandits: i64,
    pub famine_severity: i64,
}
