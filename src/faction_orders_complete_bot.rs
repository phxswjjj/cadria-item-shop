use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};

/// Handles a completed work bar in the faction-orders situation.
#[derive(Debug, Default)]
pub struct FactionOrdersCompleteBot;

impl FactionOrdersCompleteBot {
    /// Return the completed work-bar click when all activation markers are visible.
    pub fn next_action(&mut self, state: &StateMachine) -> Option<BotAction> {
        if state.scenario() != Some(Scenario::Faction)
            || find_mark(state, IconKind::Manufacture).is_none()
        {
            return None;
        }
        find_mark(state, IconKind::WorkBarComplete).map(click_center)
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

#[cfg(test)]
mod tests {
    use super::FactionOrdersCompleteBot;
    use crate::bot_action::BotAction;
    use crate::recognition::{IconKind, IconMatch};
    use crate::state::StateMachine;

    fn mark(kind: IconKind, x: usize, y: usize, width: usize, height: usize) -> IconMatch {
        IconMatch {
            kind,
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn clicks_completed_work_bar_with_faction_and_manufacture_markers() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::Faction, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
        ]);
        assert_eq!(
            FactionOrdersCompleteBot.next_action(&state),
            Some(BotAction::MouseClick { x: 215, y: 125 })
        );
    }

    #[test]
    fn requires_faction_scenario_and_manufacture_marker() {
        let mut state = StateMachine::default();
        state.update(vec![mark(IconKind::WorkBarComplete, 200, 120, 30, 10)]);
        assert_eq!(FactionOrdersCompleteBot.next_action(&state), None);
        state.update(vec![
            mark(IconKind::Faction, 10, 10, 80, 20),
            mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
        ]);
        assert_eq!(FactionOrdersCompleteBot.next_action(&state), None);
    }
}
