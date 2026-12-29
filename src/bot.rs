use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::{Duration, Instant};

const COLLECT_RESOURCES_COOLDOWN: Duration = Duration::from_secs(60);

/// An input operation the bot can perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotAction {
    MouseClick { x: usize, y: usize },
    KeyPress { virtual_key: u16 },
}

/// Executes actions derived from the latest recognized game state.
#[derive(Debug, Default)]
pub struct Bot {
    last_collect_resources_click: Option<Instant>,
}

impl Bot {
    /// Return the next action for the current state, if a configured rule matches.
    /// The expanded resource button is clicked no more than once per minute.
    pub fn next_action(&mut self, state: &StateMachine) -> Option<BotAction> {
        self.next_action_at(state, Instant::now())
    }

    fn next_action_at(&mut self, state: &StateMachine, now: Instant) -> Option<BotAction> {
        let target = state
            .scenarios()
            .contains(&Scenario::Shop)
            .then(|| {
                state
                    .marks()
                    .iter()
                    .find(|mark| mark.kind == IconKind::CollectResourcesExpanded)
                    .copied()
            })
            .flatten();

        let mark = target?;
        if self.last_collect_resources_click.is_some_and(|last_click| {
            now.saturating_duration_since(last_click) < COLLECT_RESOURCES_COOLDOWN
        }) {
            return None;
        }

        self.last_collect_resources_click = Some(now);
        Some(click_center(mark))
    }
}

fn click_center(mark: IconMatch) -> BotAction {
    BotAction::MouseClick {
        x: mark.x + mark.width / 2,
        y: mark.y + mark.height / 2,
    }
}

#[cfg(test)]
mod tests {
    use super::{Bot, BotAction};
    use crate::recognition::{IconKind, IconMatch};
    use crate::state::StateMachine;
    use std::time::{Duration, Instant};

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
    fn clicks_expanded_resource_marker_in_shop_situation() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);

        assert_eq!(
            Bot::default().next_action(&state),
            Some(BotAction::MouseClick { x: 120, y: 75 })
        );
    }

    #[test]
    fn does_not_click_without_shop_situation_or_expanded_marker() {
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![mark(
            IconKind::CollectResourcesExpanded,
            100,
            60,
            40,
            30,
        )]);
        assert_eq!(bot.next_action(&state), None);

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(bot.next_action(&state), None);
    }

    #[test]
    fn applies_one_minute_cooldown_even_if_marker_disappears() {
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        let start = Instant::now();
        let expected = Some(BotAction::MouseClick { x: 120, y: 75 });
        assert_eq!(bot.next_action_at(&state, start), expected);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(59)),
            None
        );

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(59)),
            None
        );
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(60)),
            expected
        );
    }
}
