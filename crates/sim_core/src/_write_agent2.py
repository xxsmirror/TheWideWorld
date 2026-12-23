import os

path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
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
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
