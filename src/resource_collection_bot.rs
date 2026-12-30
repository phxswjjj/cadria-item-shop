use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::Duration;

const CLOSED_RESOURCE_MOVE_DURATION: Duration = Duration::from_secs(2);

/// Handles the general shop resource markers.
#[derive(Debug, Default)]
pub struct ResourceCollectionBot {}

impl ResourceCollectionBot {
    /// Return the next general shop action, if a rule matches.
    pub fn next_action(&mut self, state: &StateMachine, screen_height: usize) -> Option<BotAction> {
        if state.scenario() != Some(Scenario::Shop) {
            return None;
        }

        if let Some(mark) = find_mark(state, IconKind::CollectResourcesExpanded) {
            return Some(click_center(mark));
        }

        if let Some(mark) = find_mark(state, IconKind::CollectResourcesClosed) {
            return Some(BotAction::MouseMove {
                x: mark.x + mark.width / 2,
                y: mark.y + mark.height / 2,
                delta_y: screen_height * 80 / 100,
                duration: CLOSED_RESOURCE_MOVE_DURATION,
            });
        }
        None
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

#[cfg(test)]
mod tests {
    use super::ResourceCollectionBot;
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
    fn clicks_expanded_resource_marker_only_in_shop_situation() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        assert_eq!(
            ResourceCollectionBot::default().next_action(&state, 500),
            Some(BotAction::MouseClick { x: 120, y: 75 })
        );
    }
}
