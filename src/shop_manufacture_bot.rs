use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::StateMachine;
use std::time::{Duration, Instant};

const ITEM_WAIT: Duration = Duration::from_secs(10);
const RESOURCE_WAIT: Duration = Duration::from_secs(2);
const RESULT_WAIT: Duration = Duration::from_secs(5);
const DIAMOND_CLOSE_WAIT: Duration = Duration::from_secs(2);
const RETURN_WAIT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy)]
enum Stage {
    Item { deadline: Instant },
    Resource { deadline: Instant },
    Result { deadline: Instant },
    DiamondClose { deadline: Instant },
    Return { deadline: Instant },
}

/// Executes the 六合之力 shop manufacture workflow after an empty work-bar click.
#[derive(Debug, Default)]
pub struct ShopManufactureBot {
    stage: Option<Stage>,
}

impl ShopManufactureBot {
    pub(crate) fn start(&mut self, work_bar: IconMatch, now: Instant) -> BotAction {
        self.stage = Some(Stage::Item {
            deadline: now + ITEM_WAIT,
        });
        click_center(work_bar)
    }

    pub(crate) fn is_running(&self) -> bool {
        self.stage.is_some()
    }

    pub(crate) fn next_action_at(
        &mut self,
        state: &StateMachine,
        now: Instant,
    ) -> Option<BotAction> {
        match self.stage? {
            Stage::Item { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_item_mark(state)
                {
                    self.stage = Some(Stage::Resource {
                        deadline: now + RESOURCE_WAIT,
                    });
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.stage = None;
                }
            }
            Stage::Resource { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::CollectResourceAction)
                {
                    self.stage = Some(Stage::Result {
                        deadline: now + RESULT_WAIT,
                    });
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.stage = Some(Stage::Result {
                        deadline: deadline + RESULT_WAIT,
                    });
                }
            }
            Stage::Result { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::ManufactureExecute)
                {
                    self.stage = None;
                    return Some(click_center(mark));
                }
                if now <= deadline && find_mark(state, IconKind::ManufactureDiamond).is_some() {
                    self.stage = Some(Stage::DiamondClose {
                        deadline: now + DIAMOND_CLOSE_WAIT,
                    });
                } else if now >= deadline {
                    self.stage = None;
                }
            }
            Stage::DiamondClose { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::Close)
                {
                    self.stage = Some(Stage::Return {
                        deadline: now + RETURN_WAIT,
                    });
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.stage = None;
                }
            }
            Stage::Return { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::Back)
                {
                    self.stage = None;
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.stage = None;
                }
            }
        }
        None
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

fn find_item_mark(state: &StateMachine) -> Option<IconMatch> {
    find_mark(state, IconKind::SixfoldPower).or_else(|| find_mark(state, IconKind::DeceptionWatch))
}

#[cfg(test)]
mod tests {
    use super::ShopManufactureBot;
    use crate::bot_action::BotAction;
    use crate::recognition::{IconKind, IconMatch};
    use crate::state::StateMachine;
    use std::time::{Duration, Instant};

    fn mark(kind: IconKind, x: usize) -> IconMatch {
        IconMatch {
            kind,
            x,
            y: 10,
            width: 20,
            height: 10,
        }
    }

    #[test]
    fn clicks_item_optional_resource_and_execute_in_order() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let mut state = StateMachine::default();
        assert_eq!(
            bot.start(mark(IconKind::WorkBarEmpty, 0), start),
            BotAction::MouseClick { x: 10, y: 15 }
        );
        state.update_at(
            vec![mark(IconKind::DeceptionWatch, 20)],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 30, y: 15 })
        );
        state.update_at(vec![], start + Duration::from_secs(3));
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(3)),
            None
        );
        state.update_at(
            vec![mark(IconKind::ManufactureExecute, 40)],
            start + Duration::from_secs(4),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(4)),
            Some(BotAction::MouseClick { x: 50, y: 15 })
        );
        assert!(!bot.is_running());
    }

    #[test]
    fn diamond_result_waits_for_close_and_times_out() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let mut state = StateMachine::default();
        bot.start(mark(IconKind::WorkBarEmpty, 0), start);
        state.update_at(
            vec![mark(IconKind::SixfoldPower, 20)],
            start + Duration::from_secs(1),
        );
        bot.next_action_at(&state, start + Duration::from_secs(1));
        state.update_at(vec![], start + Duration::from_secs(3));
        bot.next_action_at(&state, start + Duration::from_secs(3));
        state.update_at(
            vec![mark(IconKind::ManufactureDiamond, 40)],
            start + Duration::from_secs(4),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(4)),
            None
        );
        state.update_at(
            vec![mark(IconKind::Close, 60)],
            start + Duration::from_secs(5),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(5)),
            Some(BotAction::MouseClick { x: 70, y: 15 })
        );
        assert!(bot.is_running());
        state.update_at(
            vec![mark(IconKind::Back, 80)],
            start + Duration::from_secs(6),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(6)),
            Some(BotAction::MouseClick { x: 90, y: 15 })
        );
        assert!(!bot.is_running());
    }

    #[test]
    fn missing_item_ends_flow_after_ten_seconds() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let state = StateMachine::default();
        bot.start(mark(IconKind::WorkBarEmpty, 0), start);
        bot.next_action_at(&state, start + Duration::from_secs(10));
        assert!(!bot.is_running());
    }

    #[test]
    fn clicks_resource_when_found_and_ends_when_close_times_out() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let mut state = StateMachine::default();
        bot.start(mark(IconKind::WorkBarEmpty, 0), start);
        state.update_at(
            vec![mark(IconKind::SixfoldPower, 20)],
            start + Duration::from_secs(1),
        );
        bot.next_action_at(&state, start + Duration::from_secs(1));
        state.update_at(
            vec![mark(IconKind::CollectResourceAction, 40)],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 50, y: 15 })
        );
        state.update_at(
            vec![mark(IconKind::ManufactureDiamond, 60)],
            start + Duration::from_secs(3),
        );
        bot.next_action_at(&state, start + Duration::from_secs(3));
        bot.next_action_at(&state, start + Duration::from_secs(4));
        state.update_at(vec![], start + Duration::from_secs(5));
        bot.next_action_at(&state, start + Duration::from_secs(5));
        assert!(!bot.is_running());
        state.update_at(
            vec![mark(IconKind::Back, 80)],
            start + Duration::from_secs(6),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(6)),
            None
        );
    }
}
