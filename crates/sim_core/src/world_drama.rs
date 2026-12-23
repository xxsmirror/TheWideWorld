//! world_drama — 青云郡十年纪事（Slice 2B）。
//!
//! 把活人大脑正式接进 Slice 1 青云郡宏观引擎，产出普通人能读懂的大白话剧情。
//!
//! 铁律：
//! 1. 全 i64 整数，零浮点，BTreeMap/Vec，禁 HashMap。
//! 2. 纯数据驱动观念（IdeaDef 3 接口），禁 `if idea == ...` 写死逻辑。
//! 3. 零角色名/ID 硬编码剧情，所有人物跑同一套通用引擎。
//! 4. 复用 Slice 1 `step` 宏观结算，白银绝对守恒。

use std::collections::BTreeMap;

use crate::CountyState;

// ============================================================================
// 枚举定义
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObsKind {
    DroughtShortage,
    BanditSurge,
    CityDefenseLow,
    TaxHikeInDrought,
    PublicRebelSignal,
    CostlySincerity,
    RumorPlotting,
    AllyDetained,
}

impl ObsKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            ObsKind::DroughtShortage => "旱灾",
            ObsKind::BanditSurge => "山贼蜂起",
            ObsKind::CityDefenseLow => "城防空虚",
            ObsKind::TaxHikeInDrought => "灾年加税",
            ObsKind::PublicRebelSignal => "公开抗税",
            ObsKind::CostlySincerity => "高代价护民",
            ObsKind::RumorPlotting => "密谋造反",
            ObsKind::AllyDetained => "同袍被押",
        }
    }

    /// 是否为宏观过期卡片（prune_stale 时按 tick 清理）
    pub fn is_macro(&self) -> bool {
        matches!(
            self,
            ObsKind::DroughtShortage
                | ObsKind::BanditSurge
                | ObsKind::CityDefenseLow
                | ObsKind::TaxHikeInDrought
                | ObsKind::PublicRebelSignal
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InterpKind {
    StateHardship,
    Tyranny,
    GenuineAlly,
    StagedShow,
    BaselessSlander,
    PlottingCoup,
    LawfulArrest,
    PoliticalPurge,
    RisingRevolt,
    ExploitableChaos,
    IsolatedNoise,
    SevereFamine,
}

impl InterpKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            InterpKind::StateHardship => "朝廷难处",
            InterpKind::Tyranny => "暴政失德",
            InterpKind::GenuineAlly => "真诚可托",
            InterpKind::StagedShow => "沽名钓誉",
            InterpKind::BaselessSlander => "无中生有",
            InterpKind::PlottingCoup => "密谋造反",
            InterpKind::LawfulArrest => "依法拘捕",
            InterpKind::PoliticalPurge => "政治清洗",
            InterpKind::RisingRevolt => "民心已动",
            InterpKind::ExploitableChaos => "混乱可乘",
            InterpKind::IsolatedNoise => "少数喧哗",
            InterpKind::SevereFamine => "重灾饥荒",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionKind {
    Wait,
    NormalTax,
    TaxAndHoard,
    OpenGranary,
    DetainSuspect,
    ReleaseForDeal,
    FleeWithSilver,
    SurrenderCity,
    AdviseRelief,
    HelpCivilians,
    FrameRival,
    SellOutComrade,
    RescueAlly,
    DesperateCharge,
    Retreat,
    VengefulEscapeStrike,
    LeadUprising,
}

impl ActionKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            ActionKind::Wait => "按兵观望",
            ActionKind::NormalTax => "照章轻税",
            ActionKind::TaxAndHoard => "加税保仓",
            ActionKind::OpenGranary => "减税开仓",
            ActionKind::DetainSuspect => "下狱候审",
            ActionKind::ReleaseForDeal => "放虎驱狼",
            ActionKind::FleeWithSilver => "卷银潜逃",
            ActionKind::SurrenderCity => "开城投降",
            ActionKind::AdviseRelief => "力谏开仓",
            ActionKind::HelpCivilians => "冒死护民",
            ActionKind::FrameRival => "借刀诬陷",
            ActionKind::SellOutComrade => "出卖同袍",
            ActionKind::RescueAlly => "劫狱救人",
            ActionKind::DesperateCharge => "单骑冲阵",
            ActionKind::Retreat => "弃城逃生",
            ActionKind::VengefulEscapeStrike => "狱中复仇",
            ActionKind::LeadUprising => "揭竿起义",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Governor,
    Advisor,
    Clerk,
    Deputy,
    Captain,
    Rebel,
    Exile,
    Fled,
}

impl Role {
    pub fn display_name(&self) -> &'static str {
        match self {
            Role::Governor => "郡守",
            Role::Advisor => "谋士",
            Role::Clerk => "主簿",
            Role::Deputy => "副将",
            Role::Captain => "校尉",
            Role::Rebel => "义军首领",
            Role::Exile => "流亡者",
            Role::Fled => "逃走者",
        }
    }

    pub fn is_active(&self) -> bool {
        !matches!(self, Role::Exile | Role::Fled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    ProtectCommoners,
    NeverBetrayComrade,
    FamineVow,
}

impl Commitment {
    pub fn display_name(&self) -> &'static str {
        match self {
            Commitment::ProtectCommoners => "护民",
            Commitment::NeverBetrayComrade => "不背同袍",
            Commitment::FamineVow => "血仇誓言",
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
    pub obs: ObsKind,
    pub tick: i64,
    pub source_id: u64,
    pub confidence_bp: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdeaDef {
    pub status: IdeaStatus,
    pub barrier_mods: BTreeMap<ActionKind, i64>,
    pub interp_mods: BTreeMap<(ObsKind, InterpKind), i64>,
    pub signal_w: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rel {
    pub hope: i64,
    pub grievance: i64,
    pub warmth: i64,
    pub fear: i64,
}

impl Default for Rel {
    fn default() -> Self {
        Rel { hope: 20, grievance: 0, warmth: 0, fear: 10 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Actor {
    pub id: u64,
    pub name: String,
    pub role: Role,
    pub rank: i64,
    pub martial: i64,
    pub insight: i64,
    pub acumen: i64,
    pub charisma: i64,
    pub survival: i64,
    pub power: i64,
    pub belonging: i64,
    pub dignity: i64,
    pub defense: i64,
    pub mask: i64,
    pub stigma_debt: i64,
    pub exit_alt: i64,
    pub lone_wolf: i64,
    pub rep_people: i64,
    pub rep_elites: i64,
    pub rep_army: i64,
    pub commitment: Option<Commitment>,
    pub famine_trauma: bool,
    pub ideas: Vec<IdeaDef>,
    pub alive: bool,
    pub jailed_ticks: i64,
    pub rel: BTreeMap<u64, Rel>,
    pub perceived_insight: BTreeMap<u64, i64>,
    pub perceived_martial: BTreeMap<u64, i64>,
    pub info: BTreeMap<(ObsKind, u64), InfoCard>,
    pub rumor_cooldown: BTreeMap<u64, i64>,
    pub scars: Vec<String>,
}

impl Actor {
    pub fn get_rel(&self, target_id: u64) -> Rel {
        self.rel.get(&target_id).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub action: ActionKind,
    pub gain: i64,
    pub risk: i64,
    pub social: i64,
    pub identity: i64,
    pub net: i64,
    pub blocked_by: Option<String>,
    pub target_id: Option<u64>,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct ActorDecision {
    pub char_id: u64,
    pub char_name: String,
    pub chosen: Candidate,
    pub second: Option<Candidate>,
    pub blocked: Vec<Candidate>,
}

#[derive(Debug, Clone)]
pub struct QuarterRecord {
    pub year: i64,
    pub quarter_idx: i64,
    pub weather_bp: i64,
    pub tax_bp: i64,
    pub macro_after: CountyState,
    pub city_def_after: i64,
    pub decisions: Vec<ActorDecision>,
    pub beats: Vec<String>,
    pub is_quiet: bool,
}

#[derive(Debug, Clone)]
pub struct WorldReport {
    pub quarters: Vec<QuarterRecord>,
    pub macro_final: CountyState,
    pub city_def_final: i64,
    pub escaped_silver_total: i64,
    pub actors: Vec<Actor>,
}

// ============================================================================
// 通用辅助
// ============================================================================

fn clamp_i(v: i64, lo: i64, hi: i64) -> i64 {
    v.max(lo).min(hi)
}

/// 观念心理门槛修正：Internalized 全额，Heard 取三分之一（向零截断）
fn idea_barrier_mod(actor: &Actor, action: ActionKind) -> i64 {
    let mut total = 0i64;
    for idea in &actor.ideas {
        if let Some(mod_val) = idea.barrier_mods.get(&action) {
            let v = if idea.status == IdeaStatus::Internalized {
                *mod_val
            } else {
                *mod_val / 3
            };
            total += v;
        }
    }
    total
}

/// 观念是否持有（用于 gain 公式里的 `if has PeopleFirst`）
fn has_idea(actor: &Actor, target: IdeaStatus) -> bool {
    actor.ideas.iter().any(|i| i.status == target)
}

/// 连续解释打分：返回 (解释, 是否真相, 置信度 bp)
fn interpret(
    actor: &Actor,
    obs: ObsKind,
    true_like: InterpKind,
    bias: InterpKind,
    crisis_plausibility: i64,
) -> (InterpKind, bool, i64) {
    let mut true_score = 20 + actor.insight * 7 / 10;
    let mut bias_score = 25 + (100 - actor.insight) * 6 / 10;

    match obs {
        ObsKind::CostlySincerity => {
            bias_score += actor.defense * 5 / 10;
        }
        ObsKind::RumorPlotting => {
            bias_score += actor.power * 3 / 10 + crisis_plausibility;
            true_score += actor.insight * 2 / 10;
        }
        ObsKind::TaxHikeInDrought => {
            if actor.role == Role::Governor {
                true_score += 20;
            }
            if actor.famine_trauma {
                bias_score += 35;
            }
        }
        _ => {}
    }

    for idea in &actor.ideas {
        let mult = if idea.status == IdeaStatus::Internalized { 2 } else { 1 };
        if let Some(m) = idea.interp_mods.get(&(obs, true_like)) {
            true_score += m * mult / 2;
        }
        if let Some(m) = idea.interp_mods.get(&(obs, bias)) {
            bias_score += m * mult / 2;
        }
    }

    if bias_score > true_score {
        let conf = clamp_i(5000 + (bias_score - true_score) * 80, 4500, 9500);
        (bias, false, conf)
    } else {
        let conf = clamp_i(5000 + (true_score - bias_score) * 80, 4500, 9800);
        (true_like, true, conf)
    }
}

/// 集体预期：从 1000 起算，最后 clamp(0, 10_000)
fn update_collective_support(actor: &Actor, _macro_state: &CountyState, civil_low: bool) -> i64 {
    let mut base = 1000i64;

    // PublicRebelSignal
    if let Some(card) = actor.info.get(&(ObsKind::PublicRebelSignal, 0)) {
        let (interp, _, _) = interpret(
            actor,
            ObsKind::PublicRebelSignal,
            InterpKind::RisingRevolt,
            InterpKind::ExploitableChaos,
            0,
        );
        base += if interp == InterpKind::RisingRevolt { 2000 } else { 800 };
        let _ = card;
    }
    // BanditSurge
    if actor.info.contains_key(&(ObsKind::BanditSurge, 0)) {
        let (interp, _, _) = interpret(
            actor,
            ObsKind::BanditSurge,
            InterpKind::RisingRevolt,
            InterpKind::ExploitableChaos,
            0,
        );
        base += if interp == InterpKind::RisingRevolt { 2500 } else { 1000 };
    }
    // DroughtShortage && SevereFamine
    if actor.info.contains_key(&(ObsKind::DroughtShortage, 0)) && civil_low {
        base += 1000;
    }

    if base >= 3000 {
        for idea in &actor.ideas {
            if idea.status == IdeaStatus::Internalized {
                base += idea.signal_w;
            }
        }
    }

    clamp_i(base, 0, 10_000)
}

/// 1 步主观对手预演：仅当 acumen >= 70 时启用
fn preview_target(actor: &Actor, target: &Actor, playbook: ActionKind) -> i64 {
    if actor.acumen < 70 {
        return 0;
    }
    let p_ins = actor.perceived_insight.get(&target.id).copied().unwrap_or(50);
    let p_rel = actor.get_rel(target.id);
    match playbook {
        ActionKind::FrameRival => {
            (p_ins - actor.acumen / 2 + p_rel.grievance / 3).max(5)
        }
        ActionKind::ReleaseForDeal => {
            (p_rel.grievance / 2 - p_rel.warmth / 3 + (100 - p_ins) / 5).max(5)
        }
        ActionKind::SurrenderCity => (p_rel.grievance / 2 - 15).max(10),
        _ => 0,
    }
}

// ============================================================================
// 统一动作评估 evaluate
// ============================================================================

pub struct EvalCtx<'a> {
    pub macro_state: &'a CountyState,
    pub city_def: i64,
    pub silver_gov: i64,
    pub actors: &'a [Actor],
}

fn find_gov<'a>(ctx: &'a EvalCtx<'a>) -> Option<&'a Actor> {
    ctx.actors.iter().find(|a| a.role == Role::Governor && a.alive)
}

fn find_rebel<'a>(ctx: &'a EvalCtx<'a>) -> Option<&'a Actor> {
    ctx.actors.iter().find(|a| a.role == Role::Rebel && a.alive)
}

fn make_candidate(
    action: ActionKind,
    gain: i64,
    risk: i64,
    social: i64,
    identity: i64,
    target_id: Option<u64>,
    note: &str,
) -> Candidate {
    Candidate {
        action,
        gain,
        risk,
        social,
        identity,
        net: gain - risk - social - identity,
        blocked_by: None,
        target_id,
        note: note.to_string(),
    }
}

/// 统一动作评估：返回全部候选（含被底线拦截的），按 (net, gain, kind_str) 降序
pub fn evaluate(actor: &Actor, ctx: &EvalCtx) -> Vec<Candidate> {
    let mut out = Vec::new();
    let macro_state = ctx.macro_state;
    let city_def = ctx.city_def;

    let has_drought = actor.info.contains_key(&(ObsKind::DroughtShortage, 0));
    let has_bandit_surge = actor.info.contains_key(&(ObsKind::BanditSurge, 0));
    let civil_low = macro_state.grain_civil < macro_state.peasants * 120;
    let gov = find_gov(ctx);
    let rebel = find_rebel(ctx);
    let _ = gov;

    // Wait（按兵观望）：人人可选
    {
        let gain = 18 + actor.defense / 5;
        let risk = if actor.role == Role::Governor && city_def <= 50 {
            (50 - city_def) + 35
        } else {
            0
        };
        out.push(make_candidate(ActionKind::Wait, gain, risk, 0, 0, None, ""));
    }

    // 掌权者 Governor（未入狱）
    if actor.role == Role::Governor && actor.jailed_ticks == 0 {
        if !has_drought && macro_state.bandits < 50 && macro_state.unrest_bp < 1500 {
            out.push(make_candidate(ActionKind::NormalTax, 45, 0, 0, 0, None, ""));
        } else {
            // TaxAndHoard
            {
                let mut gain = actor.power * 7 / 10 + actor.rep_elites.max(0) / 3;
                if macro_state.grain_gov < 350_000 {
                    gain += 25;
                }
                let risk = macro_state.unrest_bp / 160;
                let social = if civil_low { 10 } else { 0 };
                let mut identity = (5 + idea_barrier_mod(actor, ActionKind::TaxAndHoard)).max(0);
                if actor.famine_trauma && civil_low {
                    identity += 80;
                }
                let mut blocked_by = None;
                if actor.commitment == Some(Commitment::FamineVow)
                    && has_drought
                    && civil_low
                {
                    blocked_by = Some("饥荒血仇誓言".to_string());
                }
                let mut c = make_candidate(
                    ActionKind::TaxAndHoard, gain, risk, social, identity, None, "",
                );
                c.blocked_by = blocked_by;
                out.push(c);
            }
            // OpenGranary
            if (civil_low || macro_state.unrest_bp >= 2000 || has_bandit_surge)
                && macro_state.grain_gov > 120_000
            {
                let mut gain = actor.belonging / 2 + actor.rep_people.max(0) / 4
                    + macro_state.unrest_bp / 100;
                if actor.famine_trauma { gain += 45; }
                if civil_low { gain += 30; }
                if city_def <= 70 { gain += 25; }
                let risk = if macro_state.grain_gov < 250_000 { 10 } else { 3 };
                let social = if actor.rep_elites >= 50 { 20 } else { 5 };
                let identity = (15 + idea_barrier_mod(actor, ActionKind::OpenGranary)).max(0);
                out.push(make_candidate(
                    ActionKind::OpenGranary, gain, risk, social, identity, None, "",
                ));
            }
        }
    }

    // DetainSuspect（下狱候审）
    if actor.role == Role::Governor && actor.jailed_ticks == 0 {
        let cards: Vec<(u64, i64)> = actor
            .info
            .iter()
            .filter(|(k, _)| k.0 == ObsKind::RumorPlotting)
            .filter(|(_, c)| c.confidence_bp >= 6000)
            .map(|((_, tid), c)| (*tid, c.confidence_bp))
            .collect();
        for (tid, conf) in cards {
            if let Some(tgt) = ctx.actors.iter().find(|a| a.id == tid) {
                if !tgt.alive || tgt.jailed_ticks > 0 {
                    continue;
                }
                if tgt.role != Role::Advisor && tgt.role != Role::Deputy {
                    continue;
                }
                let rel_gt = actor.get_rel(tgt.id);
                let gain = conf / 110 + rel_gt.grievance / 2 + actor.power / 3;
                let risk = tgt.martial / 4 + if city_def < 70 { 15 } else { 5 };
                let social = rel_gt.warmth / 2 + 8;
                out.push(make_candidate(
                    ActionKind::DetainSuspect, gain, risk, social, 8, Some(tid), "",
                ));
            }
        }
    }

    // ReleaseForDeal（放虎驱狼）
    if actor.role == Role::Governor && actor.jailed_ticks == 0 && (has_bandit_surge || city_def <= 75) {
        for ((_, tid), _) in actor.info.iter().filter(|(k, _)| k.0 == ObsKind::AllyDetained) {
            if let Some(tgt) = ctx.actors.iter().find(|a| a.id == *tid) {
                if tgt.jailed_ticks == 0 { continue; }
                let pm = actor.perceived_martial.get(&tgt.id).copied().unwrap_or(0);
                if pm < 75 { continue; }
                let preview = preview_target(actor, tgt, ActionKind::ReleaseForDeal);
                let gain = 65 + (100 - city_def);
                let risk = 15 + preview;
                out.push(make_candidate(
                    ActionKind::ReleaseForDeal, gain, risk, 15, 10, Some(tgt.id), "",
                ));
            }
        }
    }

    // FleeWithSilver（卷银潜逃）
    if actor.role == Role::Governor && actor.jailed_ticks == 0 && city_def <= 45 && ctx.silver_gov >= 100_000 {
        let gain = actor.survival + actor.exit_alt / 2 + (45 - city_def);
        let risk = 20;
        let social = 25 + actor.rep_elites.max(0) / 3;
        let mut identity = (actor.dignity * 6 / 10 + idea_barrier_mod(actor, ActionKind::FleeWithSilver)).max(0);
        if matches!(actor.commitment, Some(Commitment::ProtectCommoners) | Some(Commitment::NeverBetrayComrade)) {
            identity += 60;
        }
        out.push(make_candidate(ActionKind::FleeWithSilver, gain, risk, social, identity, None, ""));
    }

    // SurrenderCity（开城投降）
    if actor.role == Role::Governor && actor.jailed_ticks == 0 && city_def <= 35 {
        if let Some(rb) = rebel {
            let preview = preview_target(actor, rb, ActionKind::SurrenderCity);
            let gain = actor.survival + (35 - city_def) + 30;
            let risk = 15 + preview;
            let identity = (actor.dignity * 7 / 10 + idea_barrier_mod(actor, ActionKind::SurrenderCity)).max(0);
            out.push(make_candidate(ActionKind::SurrenderCity, gain, risk, 30, identity, None, ""));
        }
    }

    // 朝堂/军伍（Advisor/Clerk/Deputy/Captain，未入狱且存在存活未入狱的 gov）
    let gov_alive = gov.map(|g| g.alive && g.jailed_ticks == 0).unwrap_or(false);
    let is_court = matches!(actor.role, Role::Advisor | Role::Clerk | Role::Deputy | Role::Captain);
    if is_court && actor.jailed_ticks == 0 && gov_alive {
        // AdviseRelief（力谏开仓）
        if has_drought && actor.role == Role::Advisor && civil_low && macro_state.grain_gov > 120_000 {
            let mut gain = 55 + actor.belonging / 2;
            if actor.commitment == Some(Commitment::ProtectCommoners) { gain += 30; }
            if has_idea(actor, IdeaStatus::Heard) || has_idea(actor, IdeaStatus::Internalized) {
                gain += 20;
            }
            let rel_g = actor.get_rel(gov.unwrap().id);
            let risk = rel_g.fear / 3 + if rel_g.grievance >= 60 { 10 } else { 4 };
            let identity = (5 + idea_barrier_mod(actor, ActionKind::AdviseRelief)).max(0);
            out.push(make_candidate(ActionKind::AdviseRelief, gain, risk, 8, identity, None, ""));
        }

        // HelpCivilians（冒死护民）
        if ((has_drought && civil_low) || has_bandit_surge)
            && matches!(actor.role, Role::Captain | Role::Deputy | Role::Advisor)
        {
            let role_fit = match actor.role {
                Role::Captain => 35,
                Role::Deputy => 20,
                _ => 0,
            };
            let mut gain = role_fit;
            if matches!(actor.commitment, Some(Commitment::ProtectCommoners) | Some(Commitment::NeverBetrayComrade)) {
                gain += 35;
            } else {
                gain += 10;
            }
            gain += actor.dignity / 4;
            if has_idea(actor, IdeaStatus::Heard) || has_idea(actor, IdeaStatus::Internalized) {
                gain += 15;
            }
            let risk = if has_bandit_surge { 18 } else { 10 };
            let identity = (5 + idea_barrier_mod(actor, ActionKind::HelpCivilians)).max(0);
            out.push(make_candidate(ActionKind::HelpCivilians, gain, risk, 5, identity, None, ""));
        }

        // FrameRival（借刀诬陷）
        if actor.acumen >= 65 && (has_bandit_surge || macro_state.unrest_bp >= 1500)
            && matches!(actor.role, Role::Clerk | Role::Advisor)
        {
            let gov_id = gov.unwrap().id;
            let mut pool: Vec<&Actor> = ctx.actors
                .iter()
                .filter(|a| a.id != actor.id
                    && a.alive && a.jailed_ticks == 0
                    && a.id != gov_id
                    && !actor.rumor_cooldown.contains_key(&a.id)
                    && matches!(a.role, Role::Advisor | Role::Deputy))
                .collect();
            pool.sort_by(|a, b| {
                let ia = matches!(a.role, Role::Advisor) as i64;
                let ib = matches!(b.role, Role::Advisor) as i64;
                ib.cmp(&ia).then_with(|| b.rank.cmp(&a.rank))
            });
            if let Some(rival) = pool.first() {
                let preview = preview_target(actor, rival, ActionKind::FrameRival);
                let gain = actor.power * 8 / 10 + 18;
                let risk = 10 + preview;
                let rel_rival = actor.get_rel(rival.id);
                let social = 12 + rel_rival.warmth / 2;
                let identity = if matches!(actor.commitment, Some(Commitment::NeverBetrayComrade) | Some(Commitment::ProtectCommoners)) {
                    60
                } else if actor.dignity < 60 {
                    10
                } else {
                    45
                };
                let mut c = make_candidate(ActionKind::FrameRival, gain, risk, social, identity, Some(rival.id), "");
                if actor.commitment == Some(Commitment::NeverBetrayComrade) {
                    c.blocked_by = Some("绝不构陷同袍".to_string());
                }
                out.push(c);
            }
        }

        // SellOutComrade（出卖同袍）
        for ((_, tid), _) in actor.info.iter().filter(|(k, _)| k.0 == ObsKind::AllyDetained) {
            if let Some(tgt) = ctx.actors.iter().find(|a| a.id == *tid) {
                if tgt.jailed_ticks == 0 { continue; }
                if tgt.role != Role::Deputy && tgt.role != Role::Advisor { continue; }
                let rel_t = actor.get_rel(tgt.id);
                let gain = 75 + actor.survival / 3 + actor.power / 4;
                let risk = 10;
                let social = rel_t.warmth / 2 + 10;
                let identity = if actor.dignity < 50 { 12 } else { 35 };
                let mut c = make_candidate(ActionKind::SellOutComrade, gain, risk, social, identity, Some(tgt.id), "");
                if actor.commitment == Some(Commitment::NeverBetrayComrade) {
                    c.blocked_by = Some("绝不背叛同袍".to_string());
                }
                out.push(c);
            }
        }

        // RescueAlly（劫狱救人）
        for ((_, tid), _) in actor.info.iter().filter(|(k, _)| k.0 == ObsKind::AllyDetained) {
            if let Some(tgt) = ctx.actors.iter().find(|a| a.id == *tid) {
                if tgt.jailed_ticks == 0 { continue; }
                let need_b = if city_def <= 65 && actor.perceived_martial.get(&tgt.id).copied().unwrap_or(0) >= 75 { 50 } else { 0 };
                let rel_t = actor.get_rel(tgt.id);
                if rel_t.warmth < 25 && need_b == 0 { continue; }
                let mut gain = rel_t.warmth + need_b;
                if actor.commitment == Some(Commitment::NeverBetrayComrade) { gain += 30; }
                let risk = if city_def <= 50 { 28 } else { 42 };
                let mut social = actor.lone_wolf / 2;
                if actor.role == Role::Captain && gov.map(|g| g.alive).unwrap_or(false) { social += 12; }
                out.push(make_candidate(ActionKind::RescueAlly, gain, risk, social, 5, Some(tgt.id), ""));
            }
        }

        // DesperateCharge（单骑冲阵）
        if city_def <= 35 && rebel.is_some() && actor.martial >= 75 {
            let mw = actor.rel.values().map(|r| r.warmth).max().unwrap_or(0);
            let us = actor.stigma_debt * (100 - actor.mask) / 100;
            let mut gain = us + mw;
            if matches!(actor.commitment, Some(Commitment::NeverBetrayComrade) | Some(Commitment::ProtectCommoners)) {
                gain += 65;
            } else {
                gain += 15;
            }
            gain += actor.dignity / 2;
            out.push(make_candidate(ActionKind::DesperateCharge, gain, 75, 0, 0, None, ""));
        }

        // Retreat（弃城逃生）
        if city_def <= 45 {
            let us = actor.stigma_debt * (100 - actor.mask) / 100;
            let gain = actor.survival + actor.exit_alt / 2 + (45 - city_def);
            let risk = 18;
            let mut identity = actor.dignity * 6 / 10 + us / 2;
            if matches!(actor.commitment, Some(Commitment::NeverBetrayComrade) | Some(Commitment::ProtectCommoners)) {
                identity += 70;
            }
            out.push(make_candidate(ActionKind::Retreat, gain, risk, 20, identity, None, ""));
        }
    }

    // 入狱复仇
    if actor.jailed_ticks >= 2 {
        if let Some(g) = gov {
            if g.alive && g.jailed_ticks == 0 {
                let rel_g = actor.get_rel(g.id);
                if rel_g.hope <= 10 && rel_g.grievance >= 85 {
                    let gain = rel_g.grievance + 40 + actor.exit_alt / 3;
                    let risk = 45 - actor.acumen / 5;
                    let identity = if rel_g.hope == 0 { 15 } else { 45 };
                    out.push(make_candidate(ActionKind::VengefulEscapeStrike, gain, risk, 10, identity, Some(g.id), ""));
                }
            }
        }
    }

    // 起义首领 Rebel
    if actor.role == Role::Rebel && actor.alive && actor.jailed_ticks == 0
        && (has_drought || has_bandit_surge || macro_state.unrest_bp >= 1500)
    {
        let psup = update_collective_support(actor, macro_state, civil_low);
        let gain = 35 + psup / 120 + actor.power / 3;
        let risk = (35 - macro_state.unrest_bp / 350).max(10);
        let identity = (35 + idea_barrier_mod(actor, ActionKind::LeadUprising)).max(0);
        out.push(make_candidate(ActionKind::LeadUprising, gain, risk, 10, identity, None, ""));
    }

    // 排序：(net, gain, kind_str) 降序
    out.sort_by(|a, b| {
        b.net.cmp(&a.net)
            .then_with(|| b.gain.cmp(&a.gain))
            .then_with(|| b.action.display_name().cmp(a.action.display_name()))
    });
    out
}
// ============================================================================
// 信息卡片广播与清理
// ============================================================================

/// 每季开始：把宏观态势广播成信息卡片（source_id=0）
fn broadcast_macro_cards(
    actors: &mut [Actor],
    macro_state: &CountyState,
    city_def: i64,
    weather_bp: i64,
    tick: i64,
) {
    let drought = weather_bp < 10_000;
    let bandit_surge = macro_state.bandits >= 100;
    let city_low = city_def <= 70;
    let rebel_signal = macro_state.unrest_bp >= 1500;
    for a in actors.iter_mut() {
        if !a.alive {
            continue;
        }
        if drought {
            a.info.insert(
                (ObsKind::DroughtShortage, 0),
                InfoCard { obs: ObsKind::DroughtShortage, tick, source_id: 0, confidence_bp: 9000 },
            );
        }
        if bandit_surge {
            a.info.insert(
                (ObsKind::BanditSurge, 0),
                InfoCard { obs: ObsKind::BanditSurge, tick, source_id: 0, confidence_bp: 9000 },
            );
        }
        if city_low {
            a.info.insert(
                (ObsKind::CityDefenseLow, 0),
                InfoCard { obs: ObsKind::CityDefenseLow, tick, source_id: 0, confidence_bp: 9000 },
            );
        }
        if rebel_signal {
            a.info.insert(
                (ObsKind::PublicRebelSignal, 0),
                InfoCard { obs: ObsKind::PublicRebelSignal, tick, source_id: 0, confidence_bp: 9000 },
            );
        }
    }
}

/// 每季开始：清理宏观过期卡片（tick - card.tick > 1），并把 rumor_cooldown 减 1
fn prune_stale(actors: &mut [Actor], tick: i64) {
    for a in actors.iter_mut() {
        a.info.retain(|k, c| !(k.0.is_macro() && tick - c.tick > 1));
        let keys: Vec<u64> = a.rumor_cooldown.keys().copied().collect();
        for k in keys {
            let v = a.rumor_cooldown.get(&k).copied().unwrap_or(0) - 1;
            if v <= 0 {
                a.rumor_cooldown.remove(&k);
            } else {
                a.rumor_cooldown.insert(k, v);
            }
        }
        // 软上限 16 张：超限时删最旧 tick 的卡片
        if a.info.len() > 16 {
            let mut oldest: Option<(i64, (ObsKind, u64))> = None;
            for (k, c) in a.info.iter() {
                oldest = match oldest {
                    None => Some((c.tick, *k)),
                    Some((t, _)) if c.tick < t => Some((c.tick, *k)),
                    _ => oldest,
                };
            }
            if let Some((_, k)) = oldest {
                a.info.remove(&k);
            }
        }
    }
}

// ============================================================================
// 初始场景（Slice 1 第 89 年末状态 + 6 名纯参数角色）
// ============================================================================

fn idea_people_first(status: IdeaStatus) -> IdeaDef {
    let mut barrier = BTreeMap::new();
    barrier.insert(ActionKind::OpenGranary, -30);
    barrier.insert(ActionKind::TaxAndHoard, 25);
    barrier.insert(ActionKind::AdviseRelief, -25);
    barrier.insert(ActionKind::HelpCivilians, -20);
    barrier.insert(ActionKind::FleeWithSilver, 30);
    barrier.insert(ActionKind::SurrenderCity, 20);
    let mut interp = BTreeMap::new();
    interp.insert((ObsKind::TaxHikeInDrought, InterpKind::Tyranny), 35);
    interp.insert((ObsKind::DroughtShortage, InterpKind::SevereFamine), 25);
    IdeaDef { status, barrier_mods: barrier, interp_mods: interp, signal_w: 1000 }
}

fn idea_king_seed(status: IdeaStatus) -> IdeaDef {
    let mut barrier = BTreeMap::new();
    barrier.insert(ActionKind::LeadUprising, -55);
    barrier.insert(ActionKind::TaxAndHoard, 15);
    barrier.insert(ActionKind::SurrenderCity, 20);
    let mut interp = BTreeMap::new();
    interp.insert((ObsKind::TaxHikeInDrought, InterpKind::Tyranny), 40);
    interp.insert((ObsKind::PublicRebelSignal, InterpKind::RisingRevolt), 45);
    IdeaDef { status, barrier_mods: barrier, interp_mods: interp, signal_w: 2500 }
}

pub fn create_world_scenario() -> (CountyState, i64, Vec<Actor>) {
    let county = CountyState::new(
        2738, 136, 0, 553_269, 627_196, 843_833, 706_167, 0, 0,
    );
    let city_def = 100;

    let mut actors = Vec::new();

    // 1. 陆严 Governor
    actors.push(Actor {
        id: 1, name: "陆严".to_string(), role: Role::Governor, rank: 5,
        martial: 25, insight: 62, acumen: 68, charisma: 60, survival: 65, power: 90,
        belonging: 20, dignity: 80, defense: 55, mask: 10, stigma_debt: 0,
        exit_alt: 30, lone_wolf: 20, rep_people: -25, rep_elites: 75, rep_army: 40,
        commitment: None, famine_trauma: false, ideas: vec![], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(2, Rel { hope: 20, grievance: 45, warmth: 15, fear: 0 });
            m.insert(3, Rel { hope: 70, grievance: 5, warmth: 10, fear: 0 });
            m.insert(4, Rel { hope: 15, grievance: 55, warmth: 0, fear: 25 });
            m.insert(5, Rel { hope: 45, grievance: 15, warmth: 5, fear: 0 });
            m
        },
        perceived_insight: { let mut m = BTreeMap::new(); m.insert(3, 45); m.insert(4, 55); m },
        perceived_martial: { let mut m = BTreeMap::new(); m.insert(4, 92); m },
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    // 2. 陆沉 Advisor
    actors.push(Actor {
        id: 2, name: "陆沉".to_string(), role: Role::Advisor, rank: 3,
        martial: 15, insight: 82, acumen: 75, charisma: 50, survival: 55, power: 40,
        belonging: 85, dignity: 75, defense: 35, mask: 40, stigma_debt: 45,
        exit_alt: 40, lone_wolf: 20, rep_people: 15, rep_elites: -35, rep_army: 0,
        commitment: Some(Commitment::ProtectCommoners), famine_trauma: false,
        ideas: vec![idea_people_first(IdeaStatus::Heard)], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(1, Rel { hope: 35, grievance: 65, warmth: 20, fear: 50 });
            m.insert(4, Rel { hope: 50, grievance: 5, warmth: 40, fear: 5 });
            m
        },
        perceived_insight: BTreeMap::new(), perceived_martial: BTreeMap::new(),
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    // 3. 沈默 Clerk
    actors.push(Actor {
        id: 3, name: "沈默".to_string(), role: Role::Clerk, rank: 1,
        martial: 10, insight: 58, acumen: 90, charisma: 55, survival: 85, power: 95,
        belonging: 10, dignity: 35, defense: 70, mask: 85, stigma_debt: 40,
        exit_alt: 65, lone_wolf: 20, rep_people: 0, rep_elites: 25, rep_army: 0,
        commitment: None, famine_trauma: false, ideas: vec![], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(1, Rel { hope: 5, grievance: 60, warmth: 0, fear: 45 });
            m
        },
        perceived_insight: { let mut m = BTreeMap::new(); m.insert(1, 50); m.insert(4, 55); m.insert(6, 60); m },
        perceived_martial: { let mut m = BTreeMap::new(); m.insert(4, 92); m },
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    // 4. 谢铮 Deputy
    actors.push(Actor {
        id: 4, name: "谢铮".to_string(), role: Role::Deputy, rank: 3,
        martial: 92, insight: 60, acumen: 55, charisma: 65, survival: 35, power: 25,
        belonging: 55, dignity: 90, defense: 75, mask: 75, stigma_debt: 80,
        exit_alt: 45, lone_wolf: 55, rep_people: -45, rep_elites: -65, rep_army: -20,
        commitment: None, famine_trauma: false, ideas: vec![], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(1, Rel { hope: 10, grievance: 45, warmth: 0, fear: 20 });
            m.insert(2, Rel { hope: 45, grievance: 0, warmth: 40, fear: 0 });
            m.insert(5, Rel { hope: 30, grievance: 10, warmth: 15, fear: 0 });
            m
        },
        perceived_insight: BTreeMap::new(), perceived_martial: BTreeMap::new(),
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    // 5. 秦霜 Captain
    actors.push(Actor {
        id: 5, name: "秦霜".to_string(), role: Role::Captain, rank: 2,
        martial: 84, insight: 55, acumen: 45, charisma: 72, survival: 30, power: 15,
        belonging: 65, dignity: 95, defense: 30, mask: 10, stigma_debt: 25,
        exit_alt: 35, lone_wolf: 20, rep_people: 65, rep_elites: -25, rep_army: 35,
        commitment: Some(Commitment::NeverBetrayComrade), famine_trauma: false,
        ideas: vec![idea_people_first(IdeaStatus::Internalized)], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(1, Rel { hope: 50, grievance: 15, warmth: 10, fear: 15 });
            m.insert(4, Rel { hope: 25, grievance: 30, warmth: 10, fear: 0 });
            m
        },
        perceived_insight: BTreeMap::new(),
        perceived_martial: { let mut m = BTreeMap::new(); m.insert(4, 92); m },
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    // 6. 韩烈 Rebel
    actors.push(Actor {
        id: 6, name: "韩烈".to_string(), role: Role::Rebel, rank: 2,
        martial: 78, insight: 62, acumen: 70, charisma: 88, survival: 65, power: 80,
        belonging: 45, dignity: 75, defense: 60, mask: 20, stigma_debt: 55,
        exit_alt: 50, lone_wolf: 20, rep_people: 45, rep_elites: -80, rep_army: -50,
        commitment: Some(Commitment::FamineVow), famine_trauma: true,
        ideas: vec![idea_king_seed(IdeaStatus::Internalized)], alive: true, jailed_ticks: 0,
        rel: {
            let mut m = BTreeMap::new();
            m.insert(1, Rel { hope: 0, grievance: 85, warmth: 0, fear: 15 });
            m
        },
        perceived_insight: BTreeMap::new(), perceived_martial: BTreeMap::new(),
        info: BTreeMap::new(), rumor_cooldown: BTreeMap::new(), scars: vec![],
    });

    (county, city_def, actors)
}

// ============================================================================
// 主循环：两阶段结算 + 一致护栏
// ============================================================================

pub fn run_world_drama() -> WorldReport {
    let (mut macro_state, mut city_def, mut actors) = create_world_scenario();
    let mut escaped_silver_total = 0i64;
    let mut quarters: Vec<QuarterRecord> = Vec::new();
    let mut tick = 0i64;

    for q in 1..=40 {
        tick += 1;
        let year = 90 + (q - 1) / 4;
        let weather_bp = if q <= 12 { 5500 } else { 10_000 };

        broadcast_macro_cards(&mut actors, &macro_state, city_def, weather_bp, tick);
        prune_stale(&mut actors, tick);

        // ---------- 阶段 1：只读评估 ----------
        let ctx = EvalCtx {
            macro_state: &macro_state,
            city_def,
            silver_gov: macro_state.silver_gov,
            actors: &actors,
        };
        let mut decisions: Vec<ActorDecision> = Vec::new();
        for id in 1..=6u64 {
            let idx = (id - 1) as usize;
            let a = &actors[idx];
            if !a.alive || !a.role.is_active() {
                continue;
            }
            let cands = evaluate(a, &ctx);
            let mut chosen: Option<Candidate> = None;
            let mut second: Option<Candidate> = None;
            let mut blocked: Vec<Candidate> = Vec::new();
            for c in &cands {
                if c.blocked_by.is_some() {
                    blocked.push(c.clone());
                    continue;
                }
                if chosen.is_none() {
                    chosen = Some(c.clone());
                } else if second.is_none() {
                    second = Some(c.clone());
                    break;
                }
            }
            if chosen.is_none() {
                if let Some(c) = cands.first() {
                    chosen = Some(c.clone());
                }
            }
            if let Some(c) = &chosen {
                decisions.push(ActorDecision {
                    char_id: id,
                    char_name: a.name.clone(),
                    chosen: c.clone(),
                    second: second.clone(),
                    blocked,
                });
            }
        }

        // ---------- 阶段 2：按 ID 顺序执行 ----------
        let mut jailed_this_q: Vec<u64> = Vec::new();
        let mut beats: Vec<String> = Vec::new();
        let mut tax_bp = 2000i64;
        let mut is_eventful = false;

        for id in 1..=6u64 {
            let idx = (id - 1) as usize;
            if !actors[idx].alive || !actors[idx].role.is_active() {
                continue;
            }
            let dec = match decisions.iter().find(|d| d.char_id == id) {
                Some(d) => d,
                None => continue,
            };
            let chosen = dec.chosen.clone();
            let name = actors[idx].name.clone();
            let was_jailed_this_q = jailed_this_q.contains(&id);

            if was_jailed_this_q && chosen.action != ActionKind::VengefulEscapeStrike {
                beats.push(format!("{} 本季被下狱，暂不出手。", name));
                continue;
            }

            match chosen.action {
                ActionKind::Wait => {}
                ActionKind::NormalTax => {
                    tax_bp = 2000;
                    if city_def < 100 && macro_state.bandits == 0 {
                        city_def = (city_def + 10).min(100);
                    }
                }
                ActionKind::TaxAndHoard => {
                    tax_bp = 2600;
                    actors[idx].rep_people = clamp_i(actors[idx].rep_people - 8, -100, 100);
                    for other in actors.iter_mut() {
                        if other.id == id || !other.alive || !other.role.is_active() { continue; }
                        other.info.insert((ObsKind::TaxHikeInDrought, 0),
                            InfoCard { obs: ObsKind::TaxHikeInDrought, tick, source_id: id, confidence_bp: 8500 });
                    }
                    let rebel_idx = actors.iter().position(|a| a.role == Role::Rebel && a.alive);
                    if let Some(ri) = rebel_idx {
                        let rebel = &actors[ri];
                        let (interp, _, _) = interpret(rebel, ObsKind::TaxHikeInDrought,
                            InterpKind::StateHardship, InterpKind::Tyranny, 0);
                        if interp == InterpKind::Tyranny {
                            actors[ri].info.insert((ObsKind::PublicRebelSignal, 0),
                                InfoCard { obs: ObsKind::PublicRebelSignal, tick, source_id: id, confidence_bp: 7500 });
                            beats.push(format!("{} 加税保仓，韩烈解读为暴政，公开号召抗税。", name));
                        }
                    }
                    is_eventful = true;
                    beats.push(format!("{} 决定加税保仓（税率 26%），民怨渐起。", name));
                }
                ActionKind::OpenGranary => {
                    tax_bp = 1200;
                    let relief = (macro_state.grain_gov / 4).min(120_000);
                    macro_state.grain_gov -= relief;
                    macro_state.grain_civil += relief;
                    let reduction = 1200.min(relief * 900 / (macro_state.peasants.max(1) * 100));
                    macro_state.unrest_bp = (macro_state.unrest_bp - reduction).max(0);
                    actors[idx].rep_people = clamp_i(actors[idx].rep_people + 12, -100, 100);
                    is_eventful = true;
                    beats.push(format!("{} 减税开仓赈灾（减税 12%，放粮 {}），民心稍安。", name, relief));
                }
                ActionKind::AdviseRelief => {
                    let g_idx = actors.iter().position(|a| a.role == Role::Governor && a.alive);
                    if let Some(gi) = g_idx {
                        let hope_g = actors[gi].get_rel(id).hope;
                        let griev_g = actors[gi].get_rel(id).grievance;
                        if hope_g - griev_g >= 0 {
                            let relief = (macro_state.grain_gov / 6).min(80_000);
                            macro_state.grain_gov -= relief;
                            macro_state.grain_civil += relief;
                            beats.push(format!("{} 力谏成功，郡守采纳，开仓放粮 {}。", name, relief));
                        } else {
                            actors[gi].rel.entry(id).and_modify(|r| {
                                r.hope = r.hope.max(0) - 12;
                                r.grievance = (r.grievance + 12).min(100);
                            });
                            beats.push(format!("{} 力谏被郡守斥责，的希望再凉三分。", name));
                        }
                    }
                    is_eventful = true;
                }
                ActionKind::HelpCivilians => {
                    actors[idx].rep_people = clamp_i(actors[idx].rep_people + 6, -100, 100);
                    for other in actors.iter_mut() {
                        if other.id == id || !other.alive || other.jailed_ticks > 0 { continue; }
                        if matches!(other.role, Role::Deputy | Role::Advisor | Role::Captain) {
                            let (interp, correct, conf) = interpret(other, ObsKind::CostlySincerity,
                                InterpKind::GenuineAlly, InterpKind::StagedShow, 0);
                            other.info.insert((ObsKind::CostlySincerity, id),
                                InfoCard { obs: ObsKind::CostlySincerity, tick, source_id: id, confidence_bp: conf });
                            if correct {
                                other.defense = (other.defense - 12).max(0);
                                other.mask = (other.mask - 18).max(0);
                                other.rel.entry(id).and_modify(|r| r.warmth = (r.warmth + 15).min(100));
                            } else {
                                other.defense = (other.defense - 6).max(0);
                                other.mask = (other.mask - 8).max(0);
                                other.rel.entry(id).and_modify(|r| r.warmth = (r.warmth + 6).min(100));
                            }
                            beats.push(format!("{} 冒死护民，{} 解读为「{}」，心防松动。", name, other.name, interp.display_name()));
                        }
                    }
                    is_eventful = true;
                }
                ActionKind::FrameRival => {
                    if let Some(tid) = chosen.target_id {
                        if actors.iter().find(|a| a.id == tid).map(|a| a.jailed_ticks > 0).unwrap_or(false) {
                            beats.push(format!("{} 想借刀诬陷，但目标已入狱，放弃。", name));
                        } else {
                            let g_idx = actors.iter().position(|a| a.role == Role::Governor && a.alive);
                            if let Some(gi) = g_idx {
                                let plaus = (35).min(macro_state.bandits / 6 + macro_state.unrest_bp / 300);
                                let (interp, _correct, conf) = interpret(&actors[gi], ObsKind::RumorPlotting,
                                    InterpKind::BaselessSlander, InterpKind::PlottingCoup, plaus);
                                actors[gi].info.insert((ObsKind::RumorPlotting, tid),
                                    InfoCard { obs: ObsKind::RumorPlotting, tick, source_id: id, confidence_bp: conf });
                                if interp == InterpKind::PlottingCoup {
                                    actors[gi].rel.entry(tid).and_modify(|r| {
                                        r.grievance = (r.grievance + 25).min(100);
                                        r.hope = (r.hope - 20).max(0);
                                    });
                                    beats.push(format!("{} 诬陷{}密谋造反，郡守信以为真，{} 含冤入狱。", name, actors.iter().find(|a| a.id == tid).map(|a| a.name.clone()).unwrap_or_default(), actors.iter().find(|a| a.id == tid).map(|a| a.name.clone()).unwrap_or_default()));
                                } else {
                                    actors[idx].rumor_cooldown.insert(tid, 3);
                                    beats.push(format!("{} 诬陷{}未成，郡守不为所动。", name, actors.iter().find(|a| a.id == tid).map(|a| a.name.clone()).unwrap_or_default()));
                                }
                            }
                            is_eventful = true;
                        }
                    }
                }
                ActionKind::DetainSuspect => {
                    if let Some(tid) = chosen.target_id {
                        if let Some(ti) = actors.iter().position(|a| a.id == tid) {
                            actors[ti].jailed_ticks = 1;
                            actors[ti].rel.entry(id).and_modify(|r| {
                                r.hope = 0;
                                r.grievance = (r.grievance + 35).min(100);
                            });
                            jailed_this_q.push(tid);
                            // 通知其他 Deputy/Captain/Advisor/Clerk 写入 AllyDetained
                            for other in actors.iter_mut() {
                                if other.id == id || !other.alive || other.id == tid { continue; }
                                if matches!(other.role, Role::Deputy | Role::Captain | Role::Advisor | Role::Clerk) {
                                    other.info.insert((ObsKind::AllyDetained, tid),
                                        InfoCard { obs: ObsKind::AllyDetained, tick, source_id: id, confidence_bp: 8000 });
                                    if other.get_rel(tid).warmth >= 25 {
                                        other.rel.entry(id).and_modify(|r| r.grievance = (r.grievance + 20).min(100));
                                    }
                                }
                            }
                            // 移除 gov 的 (RumorPlotting, tid)
                            actors.iter_mut().find(|a| a.role == Role::Governor).map(|g| g.info.remove(&(ObsKind::RumorPlotting, tid)));
                            is_eventful = true;
                            beats.push(format!("{} 下狱候审{}，朝野震动。", name, actors[ti].name.clone()));
                        }
                    }
                }
                ActionKind::ReleaseForDeal => {
                    if let Some(tid) = chosen.target_id {
                        if let Some(ti) = actors.iter().position(|a| a.id == tid) {
                            actors[ti].jailed_ticks = 0;
                            for other in actors.iter_mut() {
                                other.info.remove(&(ObsKind::AllyDetained, tid));
                            }
                            actors[ti].rel.entry(id).and_modify(|r| {
                                r.hope = (r.hope + 20).min(100);
                                r.warmth = (r.warmth + 10).min(100);
                            });
                            is_eventful = true;
                            beats.push(format!("{} 放虎驱狼，释放{}以抗山贼。", name, actors[ti].name.clone()));
                        }
                    }
                }
                ActionKind::RescueAlly => {
                    if let Some(tid) = chosen.target_id {
                        if let Some(ti) = actors.iter().position(|a| a.id == tid) {
                            actors[ti].jailed_ticks = 0;
                            for other in actors.iter_mut() {
                                other.info.remove(&(ObsKind::AllyDetained, tid));
                            }
                            actors[ti].rel.entry(id).and_modify(|r| {
                                r.hope = (r.hope + 25).min(100);
                                r.warmth = (r.warmth + 15).min(100);
                            });
                            is_eventful = true;
                            beats.push(format!("{} 劫狱救出{}，同袍情深。", name, actors[ti].name.clone()));
                        }
                    }
                }
                ActionKind::SellOutComrade => {
                    if let Some(tid) = chosen.target_id {
                        let skip = actors.iter().find(|a| a.id == tid).map(|t| t.role == Role::Governor || t.jailed_ticks == 0).unwrap_or(true);
                        if skip {
                            beats.push(format!("{} 想出卖同袍，但目标已出狱或掌权，放弃。", name));
                        } else if let Some(ti) = actors.iter().position(|a| a.id == tid) {
                            actors[ti].alive = false;
                            actors[idx].rep_people = clamp_i(actors[idx].rep_people + 10, -100, 100);
                            for other in actors.iter_mut() {
                                other.info.remove(&(ObsKind::AllyDetained, tid));
                            }
                            is_eventful = true;
                            beats.push(format!("{} 出卖同袍{}以换取赏赐，朝纲震动。", name, actors[ti].name.clone()));
                        }
                    }
                }
                ActionKind::VengefulEscapeStrike => {
                    if let Some(tid) = chosen.target_id {
                        if let Some(gi) = actors.iter().position(|a| a.id == tid && a.role == Role::Governor && a.alive) {
                            actors[idx].jailed_ticks = 0;
                            if actors[idx].acumen + actors[idx].martial / 2 + 15
                                > actors[gi].martial + actors[gi].acumen
                            {
                                let gov_name = actors[gi].name.clone();
                                actors[gi].alive = false;
                                actors[idx].role = Role::Exile;
                                actors[idx].scars.push("弑父/弑主之疤".to_string());
                                for other in actors.iter_mut() {
                                    other.info.remove(&(ObsKind::AllyDetained, id));
                                }
                                let mut best_score = i64::MIN;
                                let mut best_idx_opt: Option<usize> = None;
                                for (i, a) in actors.iter().enumerate() {
                                    if !a.alive || a.jailed_ticks > 0 { continue; }
                                    if matches!(a.role, Role::Deputy | Role::Captain | Role::Clerk) {
                                        let score = a.rank * 25 + a.rep_elites / 2 + a.rep_army / 2 + a.power / 3;
                                        if score > best_score {
                                            best_score = score;
                                            best_idx_opt = Some(i);
                                        }
                                    }
                                }
                                if let Some(ni) = best_idx_opt {
                                    actors[ni].role = Role::Governor;
                                    beats.push(format!("{} 狱中复仇，格杀郡守{}，流亡天涯，留下「弑父/弑主之疤」。{} 接任郡守。", name, gov_name, actors[ni].name.clone()));
                                } else {
                                    beats.push(format!("{} 狱中复仇，格杀郡守{}，流亡天涯。", name, gov_name));
                                }
                            } else {
                                actors[idx].alive = false;
                                beats.push(format!("{} 狱中复仇失败，殒命狱中。", name));
                            }
                            is_eventful = true;
                        }
                    }
                }
                ActionKind::FleeWithSilver => {
                    let take = (macro_state.silver_gov / 4).max(0);
                    macro_state.silver_gov -= take;
                    escaped_silver_total += take;
                    actors[idx].alive = false;
                    actors[idx].role = Role::Fled;
                    is_eventful = true;
                    beats.push(format!("{} 卷走官银 {} 潜逃，白银流失。", name, take));
                }
                ActionKind::SurrenderCity => {
                    if let Some(ri) = actors.iter().position(|a| a.role == Role::Rebel && a.alive) {
                        city_def = 0;
                        actors[ri].role = Role::Governor;
                        actors[idx].alive = false;
                        actors[idx].role = Role::Fled;
                        for a in actors.iter_mut() {
                            a.jailed_ticks = 0;
                        }
                        let half = macro_state.grain_gov / 2;
                        macro_state.grain_gov -= half;
                        macro_state.grain_civil += half;
                        macro_state.bandits = 0;
                        macro_state.unrest_bp = 0;
                        is_eventful = true;
                        beats.push(format!("{} 开城投降，{} 入主青云郡，大赦天下。", name, actors[ri].name.clone()));
                    }
                }
                ActionKind::DesperateCharge => {
                    actors[idx].alive = false;
                    is_eventful = true;
                    beats.push(format!("{} 单骑冲阵，殒命城头，壮烈殉国。", name));
                }
                ActionKind::Retreat => {
                    actors[idx].alive = false;
                    actors[idx].role = Role::Fled;
                    is_eventful = true;
                    beats.push(format!("{} 弃城逃生，不知所踪。", name));
                }
                ActionKind::LeadUprising => {
                    for other in actors.iter_mut() {
                        if other.id == id || !other.alive || !other.role.is_active() { continue; }
                        other.info.insert((ObsKind::PublicRebelSignal, 0),
                            InfoCard { obs: ObsKind::PublicRebelSignal, tick, source_id: id, confidence_bp: 8000 });
                    }
                    is_eventful = true;
                    beats.push(format!("{} 揭竿起义，公开号召抗税，民心大动。", name));
                }
            }
        }

        // 入狱者刑期累加（供下季复仇判定）
        for a in actors.iter_mut() {
            if a.jailed_ticks > 0 {
                a.jailed_ticks += 1;
            }
        }

        // ---------- 调用 Slice 1 宏观结算 ----------
        macro_state = crate::step(&macro_state, weather_bp, tax_bp);

        // ---------- 围城掉城防 ----------
        let garrison = macro_state.garrison;
        let rebel_rally = actors.iter().any(|a| a.role == Role::Rebel && a.alive);
        if macro_state.bandits >= 160.max(garrison * 2) && macro_state.unrest_bp >= 5500 && rebel_rally {
            let drop = (45).min((macro_state.bandits - garrison) * 22 / garrison.max(1));
            city_def = (city_def - drop).max(0);
            if city_def == 0 {
                // 破城易主：大赦天牢、开仓半数、收编流民
                for a in actors.iter_mut() {
                    a.jailed_ticks = 0;
                }
                let half = macro_state.grain_gov / 2;
                macro_state.grain_gov -= half;
                macro_state.grain_civil += half;
                macro_state.bandits = 0;
                macro_state.unrest_bp = 0;
                if let Some(ri) = actors.iter().position(|a| a.role == Role::Rebel && a.alive) {
                    actors[ri].role = Role::Governor;
                }
                beats.push(format!("第{}年 城破！义军入主，大赦天下，开仓赈民。", year));
                is_eventful = true;
            } else {
            beats.push(format!("第{}年 围城急攻，城防 {} → {}。", year, city_def + drop, city_def));
            is_eventful = true;
            }
        }

        // 记录本季
        let is_quiet = !is_eventful;
        quarters.push(QuarterRecord {
            year,
            quarter_idx: q,
            weather_bp,
            tax_bp,
            macro_after: macro_state.clone(),
            city_def_after: city_def,
            decisions: decisions.clone(),
            beats,
            is_quiet,
        });
    }

    WorldReport {
        quarters,
        macro_final: macro_state,
        city_def_final: city_def,
        escaped_silver_total,
        actors,
    }
}

// ============================================================================
// 黄金验收测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn find_actor(actors: &[Actor], id: u64) -> &Actor {
        &actors[(id - 1) as usize]
    }

    #[test]
    fn test_world_drama_golden_and_silver_conserved() {
        let report = run_world_drama();
        let county = &report.macro_final;

        // 确定性：连跑两遍逐字段一致
        let report2 = run_world_drama();
        assert_eq!(report.quarters.len(), report2.quarters.len());
        for (q1, q2) in report.quarters.iter().zip(report2.quarters.iter()) {
            assert_eq!(q1.macro_after, q2.macro_after, "季度 {} 宏观不一致", q1.quarter_idx);
            assert_eq!(q1.city_def_after, q2.city_def_after);
            assert_eq!(q1.is_quiet, q2.is_quiet);
            assert_eq!(q1.beats, q2.beats);
        }
        assert_eq!(report.actors, report2.actors);

        // 每季白银守恒
        for q in &report.quarters {
            let total = q.macro_after.silver_civil + q.macro_after.silver_gov
                + q.macro_after.silver_bandit + report.escaped_silver_total;
            assert_eq!(total, 1_550_000, "季度 {} 白银不守恒", q.quarter_idx);
        }

        // 第 99 年末精确宏观状态
        assert_eq!(county.peasants, 2961, "百姓人口");
        assert_eq!(county.garrison, 148, "官府驻军");
        assert_eq!(county.bandits, 0, "山贼");
        assert_eq!(county.grain_civil, 533_897, "百姓存粮");
        assert_eq!(county.grain_gov, 659_353, "官府存粮");
        assert_eq!(county.silver_civil, 831_590, "百姓白银");
        assert_eq!(county.silver_gov, 718_410, "官府白银");
        assert_eq!(county.silver_bandit, 0, "山贼白银");
        assert_eq!(county.unrest_bp, 0, "不满度");
        assert_eq!(report.city_def_final, 100, "城防");

        // 关键人物状态
        let actors = &report.actors;
        assert!(!find_actor(actors, 1).alive, "陆严应已死亡");
        assert_eq!(find_actor(actors, 2).role, Role::Exile, "陆沉应为流亡者");
        assert!(find_actor(actors, 2).scars.contains(&"弑父/弑主之疤".to_string()), "陆沉应带疤痕");
        assert_eq!(find_actor(actors, 3).role, Role::Governor, "沈默应接任郡守");
        assert_eq!(find_actor(actors, 3).rep_people, -28, "沈默百姓口碑");
        assert_eq!(find_actor(actors, 4).defense, 0, "谢铮心防应归零");
        assert_eq!(find_actor(actors, 5).defense, 0, "秦霜心防应归零");
        assert_eq!(find_actor(actors, 5).rep_people, 100, "秦霜百姓口碑");
    }
}



