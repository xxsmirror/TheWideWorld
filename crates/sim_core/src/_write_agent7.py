path = r'e:\Space\TheWideWorld\crates\sim_core\src\agent_v01.rs'

content = '''
    for &action in &suggested {
        let alignment = goal_alignment(char.goal, action);
        let mut goal_gain = 100 * alignment / 100;
        if action == ActionKind::InciteRevolt && perceived_support_bp > 1000 {
            goal_gain += perceived_support_bp / 500;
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
            ActionKind::InciteRevolt => 60,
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
'''

with open(path, 'a', encoding='utf-8') as f:
    f.write(content)

print(f'Appended {len(content)} chars')
