use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};

/// Handles a completed general work bar in the shop-orders situation.
#[derive(Debug, Default)]
pub struct ShopOrdersCompleteBot;

impl ShopOrdersCompleteBot {
    /// Return the completed work-bar click when all activation markers are visible.
    pub fn next_action(&mut self, state: &StateMachine) -> Option<BotAction> {
        if state.scenario() != Some(Scenario::ShopOrders)
            || find_mark(state, IconKind::Manufacture).is_none()
        {
            return None;
        }

        find_mark(state, IconKind::GeneralWorkBarComplete).map(click_center)
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

#[cfg(test)]
mod tests {
    use super::ShopOrdersCompleteBot;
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
    fn clicks_completed_work_bar_with_shop_orders_and_manufacture_markers() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::GeneralWorkBarComplete, 200, 120, 30, 10),
        ]);

        assert_eq!(
            ShopOrdersCompleteBot.next_action(&state),
            Some(BotAction::MouseClick { x: 215, y: 125 })
        );
    }

    #[test]
    fn requires_shop_orders_scenario_and_manufacture_marker() {
        let mut state = StateMachine::default();
        state.update(vec![mark(
            IconKind::GeneralWorkBarComplete,
            200,
            120,
            30,
            10,
        )]);
        assert_eq!(ShopOrdersCompleteBot.next_action(&state), None);

        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::GeneralWorkBarComplete, 200, 120, 30, 10),
        ]);
        assert_eq!(ShopOrdersCompleteBot.next_action(&state), None);
    }
}
