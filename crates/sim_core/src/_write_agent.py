import os

path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

# Write the file in chunks to avoid command length limits
chunks = []

chunks.append('''//! agent_v01 — Agent Core v0.1 最小活人引擎（信息空间 + 数据驱动观念 + 通用招式库）。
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
''')

with open(path, 'w', encoding='utf-8') as f:
    for chunk in chunks:
        f.write(chunk)

print(f'Written {len(chunks)} chunks, total {sum(len(c) for c in chunks)} chars')
