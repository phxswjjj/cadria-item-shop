use crate::bot_action::{BotAction, click_center};
use crate::recognition::IconKind;
use crate::state::{Scenario, StateMachine};

/// Handles a completed work bar in the shop situation.
#[derive(Debug, Default)]
pub struct ShopCompleteBot;

impl ShopCompleteBot {
    /// Return the completed work-bar click when the shop situation is active.
    pub fn next_action(&mut self, state: &StateMachine) -> Option<BotAction> {
        if state.scenario() != Some(Scenario::Shop) {
            return None;
        }

        state
            .marks()
            .iter()
            .find(|mark| mark.kind == IconKind::WorkBarComplete)
            .copied()
            .map(click_center)
    }
}

#[cfg(test)]
mod tests {
    use super::ShopCompleteBot;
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
    fn clicks_completed_work_bar_in_shop_situation() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 80, 20),
            mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
        ]);

        assert_eq!(
            ShopCompleteBot.next_action(&state),
            Some(BotAction::MouseClick { x: 215, y: 125 })
        );
    }

    #[test]
    fn requires_shop_situation_and_completed_work_bar() {
        let mut state = StateMachine::default();
        state.update(vec![mark(IconKind::WorkBarComplete, 200, 120, 30, 10)]);
        assert_eq!(ShopCompleteBot.next_action(&state), None);

        state.update(vec![mark(IconKind::GoTown, 10, 10, 80, 20)]);
        assert_eq!(ShopCompleteBot.next_action(&state), None);
    }
}
