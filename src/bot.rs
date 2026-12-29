use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::{Duration, Instant};

const COLLECT_RESOURCES_COOLDOWN: Duration = Duration::from_secs(60);
const COLLECT_RESOURCES_CLOSED_COOLDOWN: Duration = Duration::from_secs(60 * 60);
const COLLECT_RESOURCES_CLOSED_MOVE_DURATION: Duration = Duration::from_secs(2);

/// An input operation the bot can perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotAction {
    MouseClick {
        x: usize,
        y: usize,
    },
    MouseMove {
        x: usize,
        y: usize,
        delta_y: usize,
        duration: Duration,
    },
    KeyPress {
        virtual_key: u16,
    },
}

/// Executes actions derived from the latest recognized game state.
#[derive(Debug, Default)]
pub struct Bot {
    last_collect_resources_click: Option<Instant>,
    last_collect_resources_closed_move: Option<Instant>,
}

impl Bot {
    /// Return the next action for the current state, if a configured rule matches.
    /// The expanded resource button is clicked no more than once per minute.
    pub fn next_action(&mut self, state: &StateMachine, screen_height: usize) -> Option<BotAction> {
        self.next_action_at(state, screen_height, Instant::now())
    }

    fn next_action_at(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        if !state.scenarios().contains(&Scenario::Shop) {
            return None;
        }

        if let Some(mark) = state
            .marks()
            .iter()
            .find(|mark| mark.kind == IconKind::CollectResourcesExpanded)
            .copied()
            && self.last_collect_resources_click.is_none_or(|last_click| {
                now.saturating_duration_since(last_click) >= COLLECT_RESOURCES_COOLDOWN
            })
        {
            self.last_collect_resources_click = Some(now);
            return Some(click_center(mark));
        }

        if let Some(mark) = state
            .marks()
            .iter()
            .find(|mark| mark.kind == IconKind::CollectResourcesClosed)
            .copied()
            && self
                .last_collect_resources_closed_move
                .is_none_or(|last_move| {
                    now.saturating_duration_since(last_move) >= COLLECT_RESOURCES_CLOSED_COOLDOWN
                })
        {
            self.last_collect_resources_closed_move = Some(now);
            return Some(move_down_from_center(mark, screen_height));
        }

        None
    }
}

fn click_center(mark: IconMatch) -> BotAction {
    BotAction::MouseClick {
        x: mark.x + mark.width / 2,
        y: mark.y + mark.height / 2,
    }
}

fn move_down_from_center(mark: IconMatch, screen_height: usize) -> BotAction {
    BotAction::MouseMove {
        x: mark.x + mark.width / 2,
        y: mark.y + mark.height / 2,
        delta_y: screen_height * 80 / 100,
        duration: COLLECT_RESOURCES_CLOSED_MOVE_DURATION,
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
            Bot::default().next_action_at(&state, 500, Instant::now()),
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
        assert_eq!(bot.next_action_at(&state, 500, Instant::now()), None);

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(bot.next_action_at(&state, 500, Instant::now()), None);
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
        assert_eq!(bot.next_action_at(&state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(59)),
            None
        );

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(59)),
            None
        );
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(60)),
            expected
        );
    }

    #[test]
    fn moves_down_from_closed_resource_marker_for_80_percent_of_screen_height() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesClosed, 100, 60, 40, 30),
        ]);
        let expected = Some(BotAction::MouseMove {
            x: 120,
            y: 75,
            delta_y: 800,
            duration: Duration::from_secs(2),
        });
        assert_eq!(bot.next_action_at(&state, 1000, start), expected);
        assert_eq!(
            bot.next_action_at(&state, 1000, start + Duration::from_secs(3599)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 1000, start + Duration::from_secs(3600)),
            expected
        );
    }
}
