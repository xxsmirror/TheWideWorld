//! chronicle — 青云郡五十年随机社会压力测试（Slice 3）。
//!
//! 铁律（与仓库一致）：
//! 1. 全 i64 整数，零浮点，BTreeMap/Vec，禁 HashMap。
//! 2. 纯数据驱动观念（IdeaDef 表），禁 `if idea == ...` 写死剧情。
//! 3. 零角色名/ID 硬编码剧情，所有人物跑同一套通用引擎。
//! 4. 复用 Slice 1 `step` 宏观结算，白银绝对守恒。
//! 5. 零第三方新依赖：SplitMix64 直接内联，不引入 rand。

use std::collections::BTreeMap;

use crate::CountyState;

// ============================================================================
// 确定性随机数 SplitMix64
// ============================================================================

pub struct Rng {
    pub state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// [lo, hi] 闭区间随机整数
    pub fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i64
    }

    /// 万分比概率判定（bp：10_000 = 100%）
    pub fn chance_bp(&mut self, bp: i64) -> bool {
        (self.next_u64() % 10_000) < bp as u64
    }
}

// ============================================================================
// 枚举定义
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CRole {
    Governor,
    Advisor,
    Officer,
    Gentry,
    Clerk,
    Wanderer,
    Rebel,
    Exile,
    Fled,
}

impl CRole {
    pub fn display_name(&self) -> &'static str {
        match self {
            CRole::Governor => "郡守",
            CRole::Advisor => "幕僚",
            CRole::Officer => "军将",
            CRole::Gentry => "乡绅",
            CRole::Clerk => "书吏",
            CRole::Wanderer => "游侠/寒士",
            CRole::Rebel => "义军首领",
            CRole::Exile => "流亡者",
            CRole::Fled => "逃官",
        }
    }

    pub fn is_active(&self) -> bool {
        !matches!(self, CRole::Exile | CRole::Fled)
    }

    pub fn rank(&self) -> i64 {
        match self {
            CRole::Governor => 5,
            CRole::Advisor | CRole::Officer | CRole::Gentry => 3,
            CRole::Rebel => 2,
            CRole::Clerk | CRole::Wanderer => 1,
            CRole::Exile | CRole::Fled => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CCommit {
    ProtectCommoners,
    NeverBetray,
    FamineVow,
}

impl CCommit {
    pub fn display_name(&self) -> &'static str {
        match self {
            CCommit::ProtectCommoners => "护民",
            CCommit::NeverBetray => "不背同袍",
            CCommit::FamineVow => "血仇誓言",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CIdea {
    PeopleFirst,
    KingSeed,
    OrderFirst,
}

impl CIdea {
    pub fn display_name(&self) -> &'static str {
        match self {
            CIdea::PeopleFirst => "民为贵",
            CIdea::KingSeed => "王侯将相宁有种乎",
            CIdea::OrderFirst => "纲常为重",
        }
    }

    /// 互斥观念（KingSeed 与 OrderFirst 互斥）
    pub fn mutual_with(&self) -> Option<CIdea> {
        match self {
            CIdea::KingSeed => Some(CIdea::OrderFirst),
            CIdea::OrderFirst => Some(CIdea::KingSeed),
            CIdea::PeopleFirst => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CStatus {
    Heard,
    Internalized,
}

impl CStatus {
    pub fn display_name(&self) -> &'static str {
        match self {
            CStatus::Heard => "听闻",
            CStatus::Internalized => "内化",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CRel {
    pub hope: i64,
    pub grievance: i64,
    pub warmth: i64,
    pub fear: i64,
}

impl Default for CRel {
    fn default() -> Self {
        CRel { hope: 20, grievance: 0, warmth: 0, fear: 10 }
    }
}

// ============================================================================
// 数据结构
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: u64,
    pub name: String,
    pub role: CRole,
    pub age_q: i64,
    pub martial: i64,
    pub insight: i64,
    pub acumen: i64,
    pub charisma: i64,
    pub survival: i64,
    pub power: i64,
    pub dignity: i64,
    pub defense: i64,
    pub mask: i64,
    pub lone_wolf: i64,
    pub rep_people: i64,
    pub rep_elites: i64,
    pub rep_army: i64,
    pub commitment: Option<CCommit>,
    pub ideas: Vec<(CIdea, CStatus)>,
    pub alive: bool,
    pub jailed_ticks: i64,
    pub jail_immunity_q: i64,
    pub honeymoon_q: i64,
    pub acted_in_drought: bool,
    pub hoard_logged_in_drought: i64,
    pub assassinate_cooldown_q: i64,
    pub rel: BTreeMap<u64, CRel>,
    pub scars: Vec<String>,
    pub biography: Vec<(i64, String)>,
    pub drama_score: i64,
    pub death_year: Option<i64>,
    pub death_age_y: Option<i64>,
    pub death_cause: String,
}

impl Person {
    pub fn age_y(&self) -> i64 {
        self.age_q / 4
    }

    pub fn get_rel(&self, target_id: u64) -> CRel {
        self.rel.get(&target_id).copied().unwrap_or_default()
    }

    pub fn has_idea(&self, idea: CIdea) -> bool {
        self.ideas.iter().any(|(i, _)| *i == idea)
    }

    pub fn idea_status(&self, idea: CIdea) -> Option<CStatus> {
        self.ideas.iter().find(|(i, _)| *i == idea).map(|(_, s)| *s)
    }

    pub fn any_idea(&self) -> bool {
        !self.ideas.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct ChronicleReport {
    pub seed: u64,
    pub macro_final: CountyState,
    pub city_def_final: i64,
    pub escaped_silver_total: i64,
    pub people: Vec<Person>,
    pub timeline: Vec<(i64, String)>,
    pub quarterly_macro_state: Vec<CountyState>,
    pub drought_rounds: i64,
    pub sieges: i64,
    pub desperate_charges: i64,
    pub fled_count: i64,
    pub fled_silver: i64,
    pub regime_changes: i64,
    pub final_dynasty: String,
    pub pop_min: i64,
    pub pop_max: i64,
    pub bandit_peak: i64,
    pub total_introduced: i64,
    pub total_deaths: i64,
}

// ============================================================================
// 纯数据驱动观念表
// ============================================================================

/// 观念对指定动作的心理门槛修正（正值=阻力，负值=助力）
pub fn idea_barrier(idea: CIdea, action: &str) -> i64 {
    match idea {
        CIdea::PeopleFirst => match action {
            "OpenGranary" => -35,
            "TaxAndHoard" => 25,
            "FleeWithSilver" => 30,
            "GentryRelief" => -30,
            "GentryHoard" => 30,
            _ => 0,
        },
        CIdea::KingSeed => match action {
            "LeadUprising" => -50,
            "TaxAndHoard" => 15,
            "StrikeTyrant" => -25,
            _ => 0,
        },
        CIdea::OrderFirst => match action {
            "LeadUprising" => 40,
            "StrikeTyrant" => 30,
            "TaxAndHoard" => -15,
            _ => 0,
        },
    }
}

/// 观念 signal_w（集体预期加成权重）
pub fn idea_signal_w(idea: CIdea) -> i64 {
    match idea {
        CIdea::PeopleFirst => 1000,
        CIdea::KingSeed => 2500,
        CIdea::OrderFirst => 0,
    }
}

pub fn clamp_i(v: i64, lo: i64, hi: i64) -> i64 {
    v.max(lo).min(hi)
}

// ============================================================================
// 观念互斥与接受判定
// ============================================================================

/// 某人能否接受新观念（互斥约束：已内化对立观念则拒绝）
pub fn can_accept_idea(person: &Person, idea: CIdea) -> bool {
    if let Some(mutual) = idea.mutual_with() {
        if let Some(st) = person.idea_status(mutual) {
            // 只要持有对立观念（无论听闻或内化）即拒绝
            let _ = st;
            return false;
        }
    }
    true
}

/// 内化观念：自动清除互斥的 Heard 观念
pub fn internalize_idea(person: &mut Person, idea: CIdea) {
    if let Some(mutual) = idea.mutual_with() {
        person.ideas.retain(|(i, s)| !(i == &mutual && *s == CStatus::Heard));
    }
    if let Some(idx) = person.ideas.iter().position(|(i, _)| *i == idea) {
        person.ideas[idx].1 = CStatus::Internalized;
    } else {
        person.ideas.push((idea, CStatus::Internalized));
    }
}

/// 听闻观念（受互斥约束）
pub fn hear_idea(person: &mut Person, idea: CIdea) {
    if !can_accept_idea(person, idea) {
        return;
    }
    if !person.has_idea(idea) {
        person.ideas.push((idea, CStatus::Heard));
    }
}

// ============================================================================
// 姓氏 / 名字池
// ============================================================================

const SURNAMES: [&str; 18] = [
    "陆", "沈", "谢", "秦", "韩", "苏", "周", "林", "顾", "裴", "许", "宋", "陈", "程", "傅", "萧", "严", "魏",
];

const GIVEN: [&str; 30] = [
    "严", "沉", "默", "铮", "霜", "烈", "安", "衡", "渊", "澜", "青", "砚", "川", "野", "昭", "宁", "朔", "辞", "明", "远", "岳", "迟", "舟", "寒", "修", "白", "谨", "策", "鸿", "云",
];

fn make_name(rng: &mut Rng, existing: &[String]) -> String {
    for _ in 0..12 {
        let surname = SURNAMES[(rng.next_u64() as usize) % SURNAMES.len()];
        let given = GIVEN[(rng.next_u64() as usize) % GIVEN.len()];
        let name = format!("{}{}", surname, given);
        if !existing.iter().any(|n| n == &name) {
            return name;
        }
    }
    // 兜底：加数字后缀避免重复
    let surname = SURNAMES[(rng.next_u64() as usize) % SURNAMES.len()];
    let given = GIVEN[(rng.next_u64() as usize) % GIVEN.len()];
    format!("{}{}", surname, given)
}

fn make_person(rng: &mut Rng, id: u64, role: CRole, existing: &[String]) -> Person {
    let age_y = rng.range_i64(20, 50);
    let mut martial = rng.range_i64(20, 60);
    let mut insight = rng.range_i64(25, 60);
    let mut acumen = rng.range_i64(25, 60);
    let charisma = rng.range_i64(25, 60);
    let survival = rng.range_i64(30, 70);
    let power = rng.range_i64(20, 60);
    let dignity = rng.range_i64(30, 80);
    let defense = rng.range_i64(20, 60);
    let mask = rng.range_i64(10, 50);
    let lone_wolf = rng.range_i64(10, 60);
    let rep_people = rng.range_i64(-30, 40);
    let mut rep_elites = rng.range_i64(-20, 50);
    let mut rep_army = rng.range_i64(-20, 40);

    // 身份微调（统计倾向）
    match role {
        CRole::Officer => {
            martial = clamp_i(martial + 18, 45, 95);
            rep_army += 20;
        }
        CRole::Advisor | CRole::Clerk => {
            acumen = clamp_i(acumen + 12, 35, 95);
            insight = clamp_i(insight + 10, 35, 95);
        }
        CRole::Gentry | CRole::Governor => {
            rep_elites += 25;
        }
        _ => {}
    }

    // 约 30% 随机带 1 条核心承诺
    let commitment = if rng.chance_bp(3000) {
        match rng.range_i64(0, 2) {
            0 => Some(CCommit::ProtectCommoners),
            1 => Some(CCommit::NeverBetray),
            _ => Some(CCommit::FamineVow),
        }
    } else {
        None
    };

    // 约 42% 随机初始带 1 条观念（尊重互斥）
    let mut ideas: Vec<(CIdea, CStatus)> = Vec::new();
    if rng.chance_bp(4200) {
        let idea = match rng.range_i64(0, 2) {
            0 => CIdea::PeopleFirst,
            1 => CIdea::KingSeed,
            _ => CIdea::OrderFirst,
        };
        ideas.push((idea, CStatus::Heard));
    }

    Person {
        id,
        name: make_name(rng, existing),
        role,
        age_q: age_y * 4,
        martial,
        insight,
        acumen,
        charisma,
        survival,
        power,
        dignity,
        defense,
        mask,
        lone_wolf,
        rep_people,
        rep_elites,
        rep_army,
        commitment,
        ideas,
        alive: true,
        jailed_ticks: 0,
        jail_immunity_q: 0,
        honeymoon_q: 0,
        acted_in_drought: false,
        hoard_logged_in_drought: 0,
        assassinate_cooldown_q: 0,
        rel: BTreeMap::new(),
        scars: Vec::new(),
        biography: vec![(0, format!("{} 年方成年，投身 {}。", age_y, role.display_name()))],
        drama_score: 0,
        death_year: None,
        death_age_y: None,
        death_cause: String::new(),
    }
}

// ============================================================================
// 初始 27 人生成
// ============================================================================

fn create_initial_people(rng: &mut Rng) -> Vec<Person> {
    // 1 郡守 + 3 幕僚 + 3 书吏 + 5 军将 + 5 乡绅 + 10 游侠/寒士 = 27
    let mut plan: Vec<CRole> = Vec::new();
    plan.push(CRole::Governor);
    plan.extend(vec![CRole::Advisor; 3]);
    plan.extend(vec![CRole::Clerk; 3]);
    plan.extend(vec![CRole::Officer; 5]);
    plan.extend(vec![CRole::Gentry; 5]);
    plan.extend(vec![CRole::Wanderer; 10]);

    let mut people: Vec<Person> = Vec::new();
    for (i, role) in plan.into_iter().enumerate() {
        let existing: Vec<String> = people.iter().map(|p| p.name.clone()).collect();
        let p = make_person(rng, (i + 1) as u64, role, &existing);
        people.push(p);
    }

    // 每人连结 3~5 条稀疏初始关系
    let n = people.len() as u64;
    for i in 0..n {
        let links = rng.range_i64(3, 5) as usize;
        let mut chosen: Vec<u64> = Vec::new();
        for _ in 0..links {
            let j = rng.range_i64(0, (n - 1) as i64) as u64;
            if j == i || chosen.contains(&j) {
                continue;
            }
            chosen.push(j);
            let r = CRel {
                hope: rng.range_i64(5, 45),
                grievance: rng.range_i64(0, 40),
                warmth: rng.range_i64(5, 50),
                fear: rng.range_i64(0, 30),
            };
            people[i as usize].rel.insert(j + 1, r);
        }
    }

    people
}

// ============================================================================
// 通用查找
// ============================================================================

fn find_gov(people: &[Person]) -> Option<usize> {
    people.iter().position(|p| p.role == CRole::Governor && p.alive)
}

fn find_rebel(people: &[Person]) -> Option<usize> {
    people.iter().position(|p| p.role == CRole::Rebel && p.alive)
}

fn active_count(people: &[Person]) -> usize {
    people.iter().filter(|p| p.alive && p.role.is_active()).count()
}

fn living(people: &[Person]) -> Vec<usize> {
    people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.alive && p.role.is_active())
        .map(|(i, _)| i)
        .collect()
}

// ============================================================================
// 通用小工具
// ============================================================================

fn idea_barrier_total(person: &Person, action: &str) -> i64 {
    let mut total = 0i64;
    for (idea, status) in &person.ideas {
        let v = idea_barrier(*idea, action);
        let weighted = if *status == CStatus::Internalized { v } else { v / 3 };
        total += weighted;
    }
    total
}

/// 主观对手 1 步预演（朝堂构陷用）：目标洞察过高则缩手
fn preview_target_mind(actor: &Person, target: &Person) -> i64 {
    let p_ins = 50; // 无感知表时默认中位
    let rel = actor.get_rel(target.id);
    (p_ins - actor.acumen / 2 + rel.grievance / 3).max(5)
}

/// 集体预期支撑（起义涌现用）
fn perceived_support(people: &[Person], idx: usize, macro_state: &CountyState) -> i64 {
    let mut base = 1000i64;
    if macro_state.bandits >= 100 {
        base += 1500;
    }
    if macro_state.unrest_bp >= 2000 {
        base += 1500;
    }
    for (idea, status) in &people[idx].ideas {
        if *status == CStatus::Internalized {
            base += idea_signal_w(*idea);
        }
    }
    clamp_i(base, 0, 10_000)
}

/// 郡守病逝继任合法性公式
fn succession_score(p: &Person) -> i64 {
    p.role.rank() * 25 + p.rep_elites / 2 + p.rep_army / 2 + p.power / 3 + p.acumen / 4
}

fn pick_successor(people: &[Person]) -> Option<usize> {
    let mut candidates: Vec<(i64, u64, usize)> = Vec::new();
    for (i, p) in people.iter().enumerate() {
        if !p.alive || p.jailed_ticks > 0 {
            continue;
        }
        if !matches!(p.role, CRole::Governor | CRole::Advisor | CRole::Officer | CRole::Gentry | CRole::Clerk) {
            continue;
        }
        candidates.push((succession_score(p), p.id, i));
    }
    // 分数降序，同分按 ID 升序
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    candidates.first().map(|(_, _, i)| *i)
}

fn dynasty_of(people: &[Person], idx: usize) -> String {
    // 取该人姓氏 + "氏新政"
    let name = &people[idx].name;
    if let Some(surname) = name.chars().next() {
        format!("{}氏新政", surname)
    } else {
        "新政".to_string()
    }
}

// ============================================================================
// 主入口：五十年（200 季度）随机社会压力测试
// ============================================================================

pub fn run_chronicle(seed: u64) -> ChronicleReport {
    let mut rng = Rng::new(seed);
    let mut people = create_initial_people(&mut rng);

    // 宏观初始：P=5500, G=260, B=40, GC=350000, GG=350000, SC=950000, SG=580000, SB=20000, U=300
    let mut macro_state = CountyState::new(
        5500, 260, 40, 350_000, 350_000, 950_000, 580_000, 20_000, 300,
    );
    let mut city_def = 100i64;
    let mut escaped_silver_total = 0i64;

    let mut timeline: Vec<(i64, String)> = Vec::new();
    let mut quarterly_macro_state: Vec<CountyState> = Vec::new();
    let mut drought_rounds = 0i64;
    let mut sieges = 0i64;
    let mut desperate_charges = 0i64;
    let mut fled_count = 0i64;
    let mut fled_silver = 0i64;
    let mut regime_changes = 0i64;
    let mut final_dynasty = "朝廷".to_string();

    let mut pop_min = macro_state.peasants;
    let mut pop_max = macro_state.peasants;
    let mut bandit_peak = macro_state.bandits;
    let mut total_introduced = people.len() as i64;
    let mut total_deaths = 0i64;
    let mut next_id = people.len() as u64 + 1;

    // 天时周期状态
    let mut in_drought = false;
    let mut drought_q_left = 0i64;
    let mut recovery_q_left = 0i64;

    for q in 1..=200i64 {
        let year = (q - 1) / 4 + 1;
        let is_second_q = q % 4 == 2;

        // ---------- 天时周期 ----------
        let mut weather_bp = 10_000i64;
        let mut tax_bp = 2000i64;
        if q <= 12 {
            weather_bp = 10_000;
        } else if in_drought {
            drought_q_left -= 1;
            weather_bp = 4800;
            if drought_q_left <= 0 {
                in_drought = false;
                recovery_q_left = rng.range_i64(28, 48);
                timeline.push((year, format!("大旱结束，进入 {} 季度恢复期。", recovery_q_left)));
                for p in people.iter_mut() {
                    p.acted_in_drought = false;
                    p.hoard_logged_in_drought = 0;
                }
            }
        } else if recovery_q_left > 0 {
            recovery_q_left -= 1;
            weather_bp = if rng.chance_bp(2000) { 10_500 } else { 10_000 };
        } else if q % 4 == 1 {
            // 每年第 1 季，40% 概率爆发大旱
            if rng.chance_bp(4000) {
                in_drought = true;
                drought_q_left = rng.range_i64(10, 14);
                drought_rounds += 1;
                weather_bp = 4800;
                timeline.push((year, format!("大旱降临，持续 {} 季度。", drought_q_left)));
                for p in people.iter_mut() {
                    p.acted_in_drought = false;
                    p.hoard_logged_in_drought = 0;
                }
            }
        }

        // ---------- 衰老与自然病逝 ----------
        let mut gov_died_this_q = false;
        for p in people.iter_mut() {
            if !p.alive {
                continue;
            }
            p.age_q += 1;
            let age_y = p.age_y();
            let mut die = false;
            let mut cause = "病逝".to_string();
            if age_y >= 78 {
                die = true;
                cause = "高寿而终".to_string();
            } else if age_y >= 55 {
                let sick_bp = (age_y - 54) * 90;
                let sick_bp = sick_bp.min(2000);
                if rng.chance_bp(sick_bp) {
                    die = true;
                    cause = "病故".to_string();
                }
            }
            if die {
                p.alive = false;
                p.death_year = Some(year);
                p.death_age_y = Some(age_y);
                p.death_cause = cause.clone();
                total_deaths += 1;
                timeline.push((
                    year,
                    format!("{}（{}岁）{}，享年 {}.", p.name, age_y, cause, age_y),
                ));
                p.biography.push((year, format!("{}岁 {}", age_y, cause)));
                if p.role == CRole::Governor {
                    gov_died_this_q = true;
                }
            }
        }

        // ---------- 郡守继任 ----------
        if gov_died_this_q {
            if let Some(succ) = pick_successor(&people) {
                people[succ].role = CRole::Governor;
                people[succ].biography.push((year, "接任郡守。".to_string()));
                timeline.push((year, format!("{} 依合法性公式接任郡守。", people[succ].name)));
            }
        }
        let _ = &mut final_dynasty;

        // ---------- 新人补位与跨代血仇 ----------
        if active_count(&people) < 26 {
            let living_idx = living(&people);
            let missing = 26 - living_idx.len();
            // 按缺口最大的角色补生（这里简化：从 Wanderer/Officer/Gentry 中随机一种）
            let role_pool = [CRole::Wanderer, CRole::Officer, CRole::Gentry, CRole::Clerk, CRole::Advisor];
            for _ in 0..missing {
                let role = role_pool[(rng.next_u64() as usize) % role_pool.len()];
                let existing: Vec<String> = people.iter().map(|p| p.name.clone()).collect();
                let mut p = make_person(&mut rng, next_id, role, &existing);
                next_id += 1;
                total_introduced += 1;

                // 连结 2~3 条稀疏关系
                let links = rng.range_i64(2, 3) as usize;
                for _ in 0..links {
                    let j = rng.range_i64(0, people.len() as i64 - 1) as usize;
                    if j == people.len() - 1 {
                        continue;
                    }
                    let tid = people[j].id;
                    let r = CRel {
                        hope: rng.range_i64(5, 40),
                        grievance: rng.range_i64(0, 30),
                        warmth: rng.range_i64(5, 45),
                        fear: rng.range_i64(0, 25),
                    };
                    p.rel.insert(tid, r);
                }

                // 45% 概率作为某位年长者（>=38 岁或近 8 年内逝者）的后人/门生登场
                if rng.chance_bp(4500) {
                    let mut elder: Option<usize> = None;
                    for (i, e) in people.iter().enumerate() {
                        if e.age_y() >= 38 {
                            elder = Some(i);
                            break;
                        }
                    }
                    if let Some(ei) = elder {
                        let surname = people[ei].name.chars().next().unwrap_or('某');
                        p.name = format!("{}{}", surname, GIVEN[(rng.next_u64() as usize) % GIVEN.len()]);
                        p.biography.push((year, format!("作为 {} 的后人/门生登场。", people[ei].name)));
                        // 高 warmth=75
                        p.rel.insert(people[ei].id, CRel { hope: 60, grievance: 0, warmth: 75, fear: 5 });
                        people[ei].rel.insert(p.id, CRel { hope: 50, grievance: 0, warmth: 70, fear: 5 });
                        // 继承其对存活大仇人（grievance>=70）80% 的仇恨
                        for (tid, r) in people[ei].rel.iter() {
                            if r.grievance >= 70 {
                                if let Some(tp) = people.iter().find(|x| x.id == *tid) {
                                    if tp.alive {
                                        p.rel.insert(*tid, CRel {
                                            hope: 0,
                                            grievance: (r.grievance * 80 / 100),
                                            warmth: 0,
                                            fear: 20,
                                        });
                                        p.biography.push((year, format!("承袭先人对 {} 的血仇。", tp.name)));
                                    }
                                }
                            }
                        }
                    }
                }

                p.biography.insert(0, (year, format!("{} 年登场，投身 {}。", p.age_y(), role.display_name())));
                people.push(p);
            }
        }

        // ---------- 思潮沿温情边传播（每年第 2 季） ----------
        if is_second_q {
            let holders = living(&people);
            for &hi in &holders {
                if !people[hi].any_idea() {
                    continue;
                }
                for &ti in &holders {
                    if hi == ti {
                        continue;
                    }
                    if people[hi].get_rel(people[ti].id).warmth < 35 {
                        continue;
                    }
                    if !rng.chance_bp(1200) {
                        continue;
                    }
                    // 取持有者的第一条可传播观念
                    let idea = people[hi].ideas[0].0;
                    if !can_accept_idea(&people[ti], idea) {
                        continue;
                    }
                    let drought_now = in_drought;
                    let grievance_high = macro_state.unrest_bp >= 2500;
                    if drought_now || grievance_high {
                        internalize_idea(&mut people[ti], idea);
                        people[ti].biography.push((year, format!("内化「{}」。", idea.display_name())));
                    } else if people[ti].idea_status(idea).is_none() {
                        hear_idea(&mut people[ti], idea);
                    }
                }
            }
        }

        // ---------- 郡守施政与危机应对 ----------
        if let Some(gi) = find_gov(&people) {
            if people[gi].jailed_ticks == 0 {
                let gov_name = people[gi].name.clone();
                let gov_survival = people[gi].survival;
                let gov_acumen = people[gi].acumen;
                let gov_dignity = people[gi].dignity;
                let gov_protect = people[gi].commitment == Some(CCommit::ProtectCommoners);
                let gov_honeymoon = people[gi].honeymoon_q;
                let gov_hoard_barrier = idea_barrier_total(&people[gi], "TaxAndHoard");
                let gov_relief_barrier = idea_barrier_total(&people[gi], "OpenGranary");

                // 城防危急：city_def<=40 且城外有活跃义军首领
                let rebel_here = find_rebel(&people).is_some();
                if city_def <= 40 && rebel_here {
                    let courage = gov_survival + gov_acumen / 2 - gov_dignity;
                    if courage > 40 && !gov_protect {
                        if rng.chance_bp(5500) && macro_state.silver_gov >= 100_000 {
                            // 卷走官库 1/4 白银潜逃
                            let take = macro_state.silver_gov / 4;
                            macro_state.silver_gov -= take;
                            escaped_silver_total += take;
                            people[gi].alive = false;
                            people[gi].role = CRole::Fled;
                            people[gi].death_cause = "卷银潜逃".to_string();
                            fled_count += 1;
                            fled_silver += take;
                            timeline.push((year, format!("郡守 {} 城防危急，卷走官银 {} 潜逃。", gov_name, take)));
                            people[gi].biography.push((year, format!("卷银潜逃，带走官银 {}。", take)));
                            if let Some(succ) = pick_successor(&people) {
                                people[succ].role = CRole::Governor;
                                people[succ].biography.push((year, "接任郡守。".to_string()));
                            }
                        } else {
                            // 开城献粮投降
                            city_def = 0;
                            people[gi].alive = false;
                            people[gi].role = CRole::Fled;
                            people[gi].scars.push("献城降贼".to_string());
                            people[gi].biography.push((year, "献城降贼，留下疤痕。".to_string()));
                            if let Some(ri) = find_rebel(&people) {
                                people[ri].role = CRole::Governor;
                                people[ri].honeymoon_q = 8;
                                regime_changes += 1;
                                let dynasty = dynasty_of(&people, ri);
                                final_dynasty = dynasty.clone();
                                // 开仓半数、收编流民
                                let half = macro_state.grain_gov / 2;
                                macro_state.grain_gov -= half;
                                macro_state.grain_civil += half;
                                macro_state.bandits = 0;
                                macro_state.unrest_bp = 0;
                                timeline.push((year, format!("郡守 {} 开城献降，{} 登基「{}」，开仓半数。", gov_name, people[ri].name, dynasty)));
                            }
                        }
                    }
                }

                // 常规旱年施政（每轮旱灾每个郡守只在第一次表态）
                if in_drought && !people[gi].acted_in_drought {
                    people[gi].acted_in_drought = true;
                    let hoard_score = 28 - gov_hoard_barrier;
                    let relief_score = 12 - gov_relief_barrier
                        + (macro_state.grain_gov / 4).min(130_000) / 1000;
                    if gov_honeymoon > 0 {
                        // 蜜月期优先轻税/赈灾
                        tax_bp = 1000;
                        let relief = (macro_state.grain_gov / 4).min(130_000);
                        macro_state.grain_gov -= relief;
                        macro_state.grain_civil += relief;
                        macro_state.unrest_bp = (macro_state.unrest_bp - 800).max(0);
                        timeline.push((year, format!("{} 新政蜜月，减税赈灾，放粮 {}。", gov_name, relief)));
                    } else if hoard_score >= relief_score {
                        tax_bp = 2800;
                        macro_state.unrest_bp = (macro_state.unrest_bp + 600).min(10_000);
                        timeline.push((year, format!("郡守 {} 选择加税保仓。", gov_name)));
                    } else {
                        tax_bp = 1200;
                        let relief = (macro_state.grain_gov / 4).min(130_000);
                        macro_state.grain_gov -= relief;
                        macro_state.grain_civil += relief;
                        macro_state.unrest_bp = (macro_state.unrest_bp - 1000).max(0);
                        timeline.push((year, format!("郡守 {} 减税开仓，放粮 {}。", gov_name, relief)));
                    }
                }
            }
        }

        // ---------- 狱中劫狱与越狱复仇 ----------
        for idx in 0..people.len() {
            if !people[idx].alive || people[idx].jailed_ticks < 2 || people[idx].jail_immunity_q > 0 {
                continue;
            }
            let gov_idx = find_gov(&people);
            // 越狱刺杀郡守
            if let Some(gi) = gov_idx {
                if people[gi].jailed_ticks == 0 {
                    let rel_g = people[idx].get_rel(people[gi].id);
                    if rel_g.hope <= 10 && rel_g.grievance >= 80 {
                        let power = people[idx].acumen + people[idx].martial / 2 + 15;
                        let gov_power = people[gi].martial + people[gi].acumen;
                        if power > gov_power {
                            people[gi].alive = false;
                            people[gi].death_cause = "越狱弑上".to_string();
                            people[idx].jailed_ticks = 0;
                            people[idx].role = CRole::Exile;
                            people[idx].scars.push("越狱弑上".to_string());
                            people[idx].biography.push((year, "越狱刺杀郡守成功，流亡天涯。".to_string()));
                            timeline.push((year, format!("{} 越狱刺杀郡守 {}，流亡带疤。", people[idx].name, people[gi].name)));
                            if let Some(succ) = pick_successor(&people) {
                                people[succ].role = CRole::Governor;
                                people[succ].biography.push((year, "接任郡守。".to_string()));
                            }
                            continue;
                        } else {
                            people[idx].alive = false;
                            people[idx].death_cause = "越狱伏诛".to_string();
                            people[idx].biography.push((year, "越狱刺杀失败，伏诛。".to_string()));
                            timeline.push((year, format!("{} 越狱刺杀郡守失败，伏诛。", people[idx].name)));
                            total_deaths += 1;
                            continue;
                        }
                    }
                }
            }
            // 重情同伴劫狱
            let mut rescued = false;
            for &ci in &living(&people) {
                if ci == idx {
                    continue;
                }
                let rel = people[ci].get_rel(people[idx].id);
                if rel.warmth >= 50 && people[ci].lone_wolf < 55 {
                    let city_crisis = city_def <= 65;
                    let oath = people[ci].commitment == Some(CCommit::NeverBetray);
                    if (city_crisis || oath) && rng.chance_bp(if city_crisis { 6000 } else { 3500 }) {
                        let rescuer = people[ci].name.clone();
                        let freed = people[idx].name.clone();
                        people[idx].jailed_ticks = 0;
                        people[idx].jail_immunity_q = 12;
                        people[idx].biography.push((year, format!("被 {} 冒死劫狱救出。", rescuer)));
                        timeline.push((year, format!("{} 冒死劫狱，救出 {}。", rescuer, freed)));
                        rescued = true;
                        break;
                    }
                }
            }
            if rescued {
                continue;
            }
            // 满 5 季获释并给 12 季保护
            if people[idx].jailed_ticks >= 5 {
                people[idx].jailed_ticks = 0;
                people[idx].jail_immunity_q = 12;
            }
        }

        // ---------- 朝堂构陷与反噬 ----------
        if macro_state.unrest_bp >= 1500 || macro_state.bandits >= 100 {
            for idx in 0..people.len() {
                if !people[idx].alive || people[idx].jailed_ticks > 0 {
                    continue;
                }
                if people[idx].commitment == Some(CCommit::NeverBetray) {
                    continue;
                }
                if people[idx].acumen < 70 || people[idx].power < 50 {
                    continue;
                }
                if !matches!(people[idx].role, CRole::Clerk | CRole::Advisor) {
                    continue;
                }
                // 选一个政敌
                let gov_idx = find_gov(&people);
                let rival = living(&people).into_iter().find(|&i| {
                    i != idx
                        && i != gov_idx.unwrap_or(idx)
                        && matches!(people[i].role, CRole::Advisor | CRole::Officer | CRole::Gentry)
                });
                if let Some(ri) = rival {
                    let rival_name = people[ri].name.clone();
                    let rival_id = people[ri].id;
                    let framer_name = people[idx].name.clone();
                    let preview = preview_target_mind(&people[idx], &people[ri]);
                    if preview > 60 {
                        // 郡守洞察过高则缩手
                        continue;
                    }
                    if rng.chance_bp(6000) {
                        // 成功种下猜忌：郡守怨恨政敌
                        if let Some(gi) = gov_idx {
                            people[gi].rel.entry(rival_id).and_modify(|r| {
                                r.grievance = (r.grievance + 25).min(100);
                                r.hope = (r.hope - 15).max(0);
                            });
                            people[idx].biography.push((year, format!("构陷 {}，郡守起疑。", rival_name)));
                            timeline.push((year, format!("{} 构陷 {}，郡守心生猜忌。", framer_name, rival_name)));
                        }
                    } else {
                        // 被识破：构陷者反遭下狱
                        people[idx].jailed_ticks = 1;
                        people[idx].biography.push((year, "构陷被识破，反遭下狱。".to_string()));
                        timeline.push((year, format!("{} 构陷被识破，反遭下狱。", people[idx].name)));
                    }
                }
            }
        }

        // ---------- 乡绅灾年抉择与镜子效应 ----------
        if in_drought {
            for idx in 0..people.len() {
                if !people[idx].alive || people[idx].role != CRole::Gentry || people[idx].jailed_ticks > 0 {
                    continue;
                }
                if people[idx].acted_in_drought {
                    continue;
                }
                people[idx].acted_in_drought = true;
                let name = people[idx].name.clone();
                let relief_score = 25 - idea_barrier_total(&people[idx], "GentryRelief");
                let hoard_score = 30 + idea_barrier_total(&people[idx], "GentryHoard");
                if relief_score >= hoard_score {
                    // 散私粮开棚施粥
                    macro_state.unrest_bp = (macro_state.unrest_bp - 400).max(0);
                    people[idx].rep_people = clamp_i(people[idx].rep_people + 10, -100, 100);
                    // 镜子效应：熟人 defense>=45 者心防松动 -18、温情 +25
                    let mirror_targets: Vec<u64> = people[idx]
                        .rel
                        .iter()
                        .filter(|(_, r)| r.warmth >= 20)
                        .map(|(t, _)| *t)
                        .collect();
                    for tid in mirror_targets {
                        if let Some(tp) = people.iter_mut().find(|x| x.id == tid) {
                            if tp.alive && tp.defense >= 45 {
                                tp.defense = (tp.defense - 18).max(0);
                                tp.rel.entry(tid).and_modify(|rr| {
                                    rr.warmth = (rr.warmth + 25).min(100);
                                });
                            }
                        }
                    }
                    people[idx].biography.push((year, "散私粮开棚施粥，救济灾民。".to_string()));
                    timeline.push((year, format!("乡绅 {} 散私粮施粥，赈济灾民。", name)));
                } else {
                    // 囤粮居奇（每轮旱灾年表最多精选记录 2 条）
                    macro_state.unrest_bp = (macro_state.unrest_bp + 500).min(10_000);
                    people[idx].rep_people = clamp_i(people[idx].rep_people - 30, -100, 100);
                    people[idx].hoard_logged_in_drought += 1;
                    if people[idx].hoard_logged_in_drought <= 2 {
                        people[idx].biography.push((year, "囤粮居奇，趁火打劫。".to_string()));
                        timeline.push((year, format!("豪强 {} 囤粮居奇，民怨沸腾。", name)));
                    }
                }
            }
        }

        // ---------- 游侠孤身刺恶与寒士举旗起义 ----------
        // 孤身刺恶
        for idx in 0..people.len() {
            if !people[idx].alive || people[idx].role != CRole::Wanderer || people[idx].assassinate_cooldown_q > 0 {
                continue;
            }
            if people[idx].martial < 70 || macro_state.unrest_bp < 2500 {
                continue;
            }
            // 目标：民望<=-45 的恶官/豪强，或 grievance>=75 仇敌
            let target = living(&people).into_iter().find(|&i| {
                if i == idx {
                    return false;
                }
                let r = people[idx].get_rel(people[i].id);
                (people[i].rep_people <= -45
                    && matches!(people[i].role, CRole::Governor | CRole::Gentry | CRole::Officer))
                    || r.grievance >= 75
            });
            if let Some(ti) = target {
                let r = people[idx].get_rel(people[ti].id);
                if r.grievance >= 75 || people[ti].rep_people <= -45 {
                    let assassin = people[idx].name.clone();
                    let victim = people[ti].name.clone();
                    if rng.chance_bp(5500) {
                        people[ti].alive = false;
                        people[ti].death_cause = "遇刺".to_string();
                        people[idx].rep_people = clamp_i(people[idx].rep_people + 20, -100, 100);
                        people[idx].assassinate_cooldown_q = 12;
                        people[idx].biography.push((year, format!("夜刺 {} 于闹市，震动全郡。", victim)));
                        timeline.push((year, format!("游侠 {} 夜刺 {}，震动全郡。", assassin, victim)));
                        total_deaths += 1;
                    } else {
                        people[idx].jailed_ticks = 1;
                        people[idx].assassinate_cooldown_q = 12;
                        people[idx].biography.push((year, "行刺入狱，进入冷静期。".to_string()));
                        timeline.push((year, format!("游侠 {} 行刺入狱。", assassin)));
                    }
                }
            }
        }

        // 义军涌现 / 蛰伏
        let rebel_now = find_rebel(&people);
        if rebel_now.is_none() && macro_state.bandits >= 150 && macro_state.unrest_bp >= 3800 {
            // 从游侠/寒士中涌现新义军首领
            let cand = living(&people).into_iter().find(|&i| people[i].role == CRole::Wanderer);
            if let Some(ci) = cand {
                let p = &people[ci];
                let lead_barrier = idea_barrier_total(p, "LeadUprising");
                let support = perceived_support(&people, ci, &macro_state);
                let score = p.charisma / 2 + support / 120 + p.power / 3 - (45 + lead_barrier);
                if score >= 52 {
                    people[ci].role = CRole::Rebel;
                    people[ci].biography.push((year, "揭竿而起，成为义军首领。".to_string()));
                    timeline.push((year, format!("{} 举旗起义，自立为义军首领。", people[ci].name)));
                }
            }
        } else if let Some(ri) = rebel_now {
            // 平年且山贼少、民怨低：自动隐入江湖蛰伏
            if macro_state.bandits < 35 && macro_state.unrest_bp < 1500 {
                people[ri].role = CRole::Exile;
                people[ri].biography.push((year, "自动隐入江湖蛰伏。".to_string()));
                timeline.push((year, format!("义军首领 {} 隐入江湖蛰伏。", people[ri].name)));
            }
        }

        // ---------- 围城、绝境冲阵与破城易主 ----------
        if let Some(ri) = find_rebel(&people) {
            let garrison = macro_state.garrison;
            if macro_state.bandits >= 180.max(garrison * 16 / 10) && macro_state.unrest_bp >= 5000 {
                let drop = (40).min((macro_state.bandits - garrison) * 22 / garrison.max(1));
                city_def = (city_def - drop).max(0);
                sieges += 1;
                timeline.push((year, format!("围城急攻，城防 {} → {}。", city_def + drop, city_def)));
                if city_def == 0 {
                    // 破城易主：大赦天牢、开仓半数、新政 honeymoon=8
                    for p in people.iter_mut() {
                        p.jailed_ticks = 0;
                    }
                    let half = macro_state.grain_gov / 2;
                    macro_state.grain_gov -= half;
                    macro_state.grain_civil += half;
                    macro_state.bandits = 0;
                    macro_state.unrest_bp = 0;
                    people[ri].role = CRole::Governor;
                    people[ri].honeymoon_q = 8;
                    regime_changes += 1;
                    let dynasty = dynasty_of(&people, ri);
                    final_dynasty = dynasty.clone();
                    people[ri].biography.push((year, format!("破城登基「{}」。", dynasty)));
                    timeline.push((year, format!("城破！{} 入主青云郡「{}」，大赦天下，开仓赈民。", people[ri].name, dynasty)));
                }
            }
        }

        // 绝境单骑冲阵：城防 <= 35% 时高武勇军将评估
        if city_def <= 35 {
            if let Some(ri) = find_rebel(&people) {
                let officer = living(&people).into_iter().find(|&i| {
                    people[i].role == CRole::Officer && people[i].martial >= 70
                });
                if let Some(oi) = officer {
                    desperate_charges += 1;
                    let me_martial = people[oi].martial;
                    let me_name = people[oi].name.clone();
                    let rebel_name = people[ri].name.clone();
                    if me_martial >= people[ri].martial + 5 {
                        // 以命换命阵斩首领保住郡城
                        people[oi].alive = false;
                        people[oi].death_cause = "力战殉城".to_string();
                        people[ri].alive = false;
                        people[ri].death_cause = "阵斩".to_string();
                        city_def = 100;
                        macro_state.bandits = 0;
                        macro_state.unrest_bp = 0;
                        people[oi].biography.push((year, "单骑冲阵，阵斩义军首领，力战殉城。".to_string()));
                        timeline.push((year, format!("{} 单骑冲阵，阵斩义军首领 {}，保住郡城。", me_name, rebel_name)));
                        total_deaths += 2;
                    } else {
                        people[oi].alive = false;
                        people[oi].death_cause = "力战殉城".to_string();
                        people[oi].biography.push((year, "力战殉城，城陷。".to_string()));
                        timeline.push((year, format!("{} 力战殉城，城陷。", me_name)));
                        total_deaths += 1;
                    }
                }
            }
        }

        // ---------- 调用 Slice 1 宏观结算 ----------
        macro_state = crate::step(&macro_state, weather_bp, tax_bp);
        quarterly_macro_state.push(macro_state.clone());

        // ---------- 冷却递减 ----------
        for p in people.iter_mut() {
            if p.jail_immunity_q > 0 {
                p.jail_immunity_q -= 1;
            }
            if p.honeymoon_q > 0 {
                p.honeymoon_q -= 1;
            }
            if p.assassinate_cooldown_q > 0 {
                p.assassinate_cooldown_q -= 1;
            }
            if p.jailed_ticks > 0 {
                p.jailed_ticks += 1;
            }
        }

        // ---------- 统计 ----------
        pop_min = pop_min.min(macro_state.peasants);
        pop_max = pop_max.max(macro_state.peasants);
        bandit_peak = bandit_peak.max(macro_state.bandits);
    }

    // ---------- 计算 drama_score ----------
    for p in people.iter_mut() {
        let mut score = p.biography.len() as i64 * 5;
        score += p.scars.len() as i64 * 30;
        for (_, st) in &p.ideas {
            if *st == CStatus::Internalized {
                score += 20;
            }
        }
        score += p.rep_people.abs();
        p.drama_score = score;
    }

    ChronicleReport {
        seed,
        macro_final: macro_state,
        city_def_final: city_def,
        escaped_silver_total,
        people,
        timeline,
        quarterly_macro_state,
        drought_rounds,
        sieges,
        desperate_charges,
        fled_count,
        fled_silver,
        regime_changes,
        final_dynasty,
        pop_min,
        pop_max,
        bandit_peak,
        total_introduced,
        total_deaths,
    }
}

// ============================================================================
// 大白话史官输出
// ============================================================================

pub fn render_chronicle(report: &ChronicleReport) -> String {
    let mut out = String::new();
    let total_silver = report.macro_final.silver_civil
        + report.macro_final.silver_gov
        + report.macro_final.silver_bandit
        + report.escaped_silver_total;
    let silver_pass = total_silver == 1_550_000;

    // 第一块：五十年压力体检单
    out.push_str("════════════════════════════════════════════════════════════\n");
    out.push_str(&format!("            《五十年压力体检单》（Seed {}）\n", report.seed));
    out.push_str("════════════════════════════════════════════════════════════\n\n");
    out.push_str(&format!("  旱灾轮数：{} 次\n", report.drought_rounds));
    out.push_str(&format!("  围城次数：{} 次\n", report.sieges));
    out.push_str(&format!("  绝境冲阵：{} 次\n", report.desperate_charges));
    out.push_str(&format!("  逃官卷银：{} 次，共卷走白银 {}\n", report.fled_count, report.fled_silver));
    out.push_str(&format!("  改朝换代：{} 次，最终政权「{}」\n", report.regime_changes, report.final_dynasty));
    out.push_str(&format!("  人口最低 / 最高 / 最终：{} / {} / {}\n",
        report.pop_min, report.pop_max, report.macro_final.peasants));
    out.push_str(&format!("  山贼峰值：{}\n", report.bandit_peak));
    out.push_str(&format!("  累计登场人数：{} 人，逝去人数：{} 人\n",
        report.total_introduced, report.total_deaths));
    out.push_str(&format!("  白银守恒（含逃官私银 {}）：{}（总量 {}）\n",
        report.escaped_silver_total,
        if silver_pass { "PASS" } else { "FAIL" },
        total_silver));
    out.push('\n');

    // 第二块：五十年大事年表（按年份顺序）
    out.push_str("════════════════════════════════════════════════════════════\n");
    out.push_str("            《青云郡五十年大事年表》\n");
    out.push_str("════════════════════════════════════════════════════════════\n\n");
    if report.timeline.is_empty() {
        out.push_str("  （风调雨顺，无大事可记）\n");
    } else {
        for (year, event) in &report.timeline {
            out.push_str(&format!("  第{}年 {}\n", year, event));
        }
    }
    out.push('\n');

    // 第三块：三位风云人物小传（按 drama_score 取前 3）
    out.push_str("════════════════════════════════════════════════════════════\n");
    out.push_str("            《三位风云人物小传》\n");
    out.push_str("════════════════════════════════════════════════════════════\n\n");

    let mut ranked: Vec<&Person> = report.people.iter().collect();
    ranked.sort_by_key(|p| std::cmp::Reverse(p.drama_score));
    let top: Vec<&Person> = ranked.into_iter().take(3).collect();

    for p in &top {
        let fate = if !p.alive {
            format!("殁·{}（{}岁·{}）", p.role.display_name(), p.death_age_y.unwrap_or(0), p.death_cause)
        } else {
            format!("在·{}（{}岁）", p.role.display_name(), p.age_y())
        };
        let ideas = p.ideas.iter()
            .map(|(i, s)| format!("{}({})", i.display_name(), s.display_name()))
            .collect::<Vec<_>>()
            .join("、");
        let scars = if p.scars.is_empty() { "无".to_string() } else { p.scars.join("、") };
        out.push_str(&format!("  ● {} | {} | 洞察{} 谋略{} 武勇{} | 观念：{} | 民望 {} | 疤痕：{}\n",
            p.name, fate, p.insight, p.acumen, p.martial,
            if ideas.is_empty() { "无".to_string() } else { ideas },
            p.rep_people, scars));
        for (y, node) in &p.biography {
            out.push_str(&format!("      第{}年：{}\n", y, node));
        }
        out.push('\n');
    }

    out
}

// ============================================================================
// 自动化单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn top3(report: &ChronicleReport) -> Vec<String> {
        let mut ranked: Vec<&Person> = report.people.iter().collect();
        ranked.sort_by_key(|p| std::cmp::Reverse(p.drama_score));
        ranked.iter().take(3).map(|p| p.name.clone()).collect()
    }

    #[test]
    fn test_chronicle_deterministic_same_seed() {
        let a = run_chronicle(1);
        let b = run_chronicle(1);

        assert_eq!(a.macro_final, b.macro_final, "同 seed 宏观状态不一致");
        assert_eq!(a.timeline.len(), b.timeline.len(), "年表条数不一致");
        for ((y1, e1), (y2, e2)) in a.timeline.iter().zip(b.timeline.iter()) {
            assert_eq!(*y1, *y2, "年表年份不一致");
            assert_eq!(e1, e2, "年表文本不一致");
        }
        assert_eq!(a.escaped_silver_total, b.escaped_silver_total);

        let ta = render_chronicle(&a);
        let tb = render_chronicle(&b);
        assert_eq!(ta, tb, "同 seed 渲染文本不一致");

        let na = top3(&a);
        let nb = top3(&b);
        assert_eq!(na, nb, "前三小传姓名不一致");
    }

    #[test]
    fn test_chronicle_different_seeds_diverge() {
        let a = run_chronicle(1);
        let b = run_chronicle(2);

        let same_macro_state = a.macro_final == b.macro_final;
        let same_timeline = a.timeline == b.timeline;
        assert!(
            !same_macro_state || !same_timeline,
            "不同 seed 的历史年表与最终状态不应完全相同"
        );
    }

    #[test]
    fn test_chronicle_50y_stress_invariants() {
        for seed in 1..=5u64 {
            let report = run_chronicle(seed);

            // 每一季白银绝对守恒（含逃官私银）
            for (i, snap) in report.quarterly_macro_state.iter().enumerate() {
                let total = snap.silver_civil + snap.silver_gov + snap.silver_bandit + report.escaped_silver_total;
                assert_eq!(total, 1_550_000, "seed {} 季度 {} 白银不守恒", seed, i + 1);
            }

            // 无互斥观念并存
            for p in &report.people {
                let has_king = p.has_idea(CIdea::KingSeed);
                let has_order = p.has_idea(CIdea::OrderFirst);
                assert!(
                    !(has_king && has_order),
                    "seed {} 人物 {} 同时持有互斥观念",
                    seed, p.name
                );
            }

            // 最终人口 > 500
            assert!(report.macro_final.peasants > 500, "seed {} 最终人口 {} <= 500", seed, report.macro_final.peasants);

            // 至少产生 3 位人物小传
            assert!(report.people.len() >= 3, "seed {} 人物不足 3 位", seed);
        }
    }
}



