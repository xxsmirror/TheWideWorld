path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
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
            id: 1, name: "\\u7532".to_string(),
            insight: 88, acumen: 25, goal: Goal::ProtectKin,
            commitments: vec![Commitment::ProtectFamily],
            hope: 60, grievance: 20, warmth: 50, fear: 30,
            exit_alternative: 10, defense_level: 30,
            social_access: 70, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 2, name: "\\u4e59".to_string(),
            insight: 30, acumen: 88, goal: Goal::SeekPower,
            commitments: vec![],
            hope: 20, grievance: 40, warmth: 10, fear: 20,
            exit_alternative: 70, defense_level: 20,
            social_access: 65, target_id: 3, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 3, name: "\\u4e19".to_string(),
            insight: 90, acumen: 85, goal: Goal::UpholdJustice,
            commitments: vec![],
            hope: 10, grievance: 10, warmth: 5, fear: 10,
            exit_alternative: 80, defense_level: 10,
            social_access: 75, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 4, name: "\\u4e01".to_string(),
            insight: 55, acumen: 50, goal: Goal::UpholdJustice,
            commitments: vec![Commitment::NeverBetrayComrade, Commitment::NeverHarmInnocent],
            hope: 40, grievance: 20, warmth: 30, fear: 20,
            exit_alternative: 40, defense_level: 30,
            social_access: 60, target_id: 0, sincerity_evidence_count: 0,
            info_space: military_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 5, name: "\\u620a".to_string(),
            insight: 60, acumen: 40, goal: Goal::Survive,
            commitments: vec![],
            hope: 15, grievance: 70, warmth: 20, fear: 50,
            exit_alternative: 30, defense_level: 85,
            social_access: 20, target_id: 0, sincerity_evidence_count: 0,
            info_space: civilian_info(), broken_history: vec![], ideas: vec![],
        },
        Character {
            id: 6, name: "\\u5df1".to_string(),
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
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
