use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::{Duration, Instant};

const COLLECT_RESOURCES_COOLDOWN: Duration = Duration::from_secs(60);
const COLLECT_RESOURCES_CLOSED_COOLDOWN: Duration = Duration::from_secs(60 * 60);
const COLLECT_RESOURCES_CLOSED_MOVE_DURATION: Duration = Duration::from_secs(2);

/// An input operation a bot can perform.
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

/// Handles the general shop resource markers.
#[derive(Debug, Default)]
pub struct MainBot {
    last_collect_resources_click: Option<Instant>,
    last_collect_resources_move: Option<Instant>,
}

impl MainBot {
    /// Return the next general shop action, if a rule matches.
    pub fn next_action(&mut self, state: &StateMachine, screen_height: usize) -> Option<BotAction> {
        self.next_action_at(state, screen_height, Instant::now())
    }

    fn next_action_at(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        if state.scenario() != Some(Scenario::Shop) {
            return None;
        }

        if let Some(mark) = find_mark(state, IconKind::CollectResourcesExpanded)
            && self.last_collect_resources_click.is_none_or(|last_click| {
                now.saturating_duration_since(last_click) >= COLLECT_RESOURCES_COOLDOWN
            })
        {
            self.last_collect_resources_click = Some(now);
            return Some(click_center(mark));
        }

        if let Some(mark) = find_mark(state, IconKind::CollectResourcesClosed)
            && self.last_collect_resources_move.is_none_or(|last_move| {
                now.saturating_duration_since(last_move) >= COLLECT_RESOURCES_CLOSED_COOLDOWN
            })
        {
            self.last_collect_resources_move = Some(now);
            return Some(BotAction::MouseMove {
                x: mark.x + mark.width / 2,
                y: mark.y + mark.height / 2,
                delta_y: screen_height * 80 / 100,
                duration: COLLECT_RESOURCES_CLOSED_MOVE_DURATION,
            });
        }
        None
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

pub(crate) fn click_center(mark: IconMatch) -> BotAction {
    BotAction::MouseClick {
        x: mark.x + mark.width / 2,
        y: mark.y + mark.height / 2,
    }
}

#[cfg(test)]
mod tests {
    use super::{BotAction, MainBot};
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
    fn clicks_expanded_resource_marker_only_in_shop_situation() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        assert_eq!(
            MainBot::default().next_action_at(&state, 500, Instant::now()),
            Some(BotAction::MouseClick { x: 120, y: 75 })
        );
    }

    #[test]
    fn expanded_resource_click_has_one_minute_cooldown() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 10, 10, 20, 20),
                mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
            ],
            start,
        );
        let expected = Some(BotAction::MouseClick { x: 120, y: 75 });
        assert_eq!(bot.next_action_at(&state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(59)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(60)),
            expected
        );
    }

    #[test]
    fn moves_down_from_closed_resource_marker_with_one_hour_cooldown() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 10, 10, 20, 20),
                mark(IconKind::CollectResourcesClosed, 100, 60, 40, 30),
            ],
            start,
        );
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
