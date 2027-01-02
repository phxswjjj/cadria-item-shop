use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::StateMachine;
use std::time::Instant;

#[derive(Debug, Clone, Copy)]
enum Stage {
    Item,
    CloseOrReturn,
    Return,
}

/// Executes the 六合之力 shop manufacture workflow after an empty work-bar click.
#[derive(Debug, Default)]
pub struct ShopManufactureBot {
    stage: Option<Stage>,
}

impl ShopManufactureBot {
    pub(crate) fn start(&mut self, work_bar: IconMatch, _now: Instant) -> BotAction {
        self.stage = Some(Stage::Item);
        click_center(work_bar)
    }

    pub(crate) fn is_running(&self) -> bool {
        self.stage.is_some()
    }

    pub(crate) fn next_action_at(
        &mut self,
        state: &StateMachine,
        _now: Instant,
    ) -> Option<BotAction> {
        match self.stage? {
            Stage::Item => {
                if let Some(mark) = find_item_mark(state) {
                    self.stage = Some(Stage::CloseOrReturn);
                    return Some(click_center(mark));
                }
            }
            Stage::CloseOrReturn => {
                if let Some(mark) = find_mark(state, IconKind::Close) {
                    self.stage = Some(Stage::Return);
                    return Some(click_center(mark));
                }
                if find_mark(state, IconKind::Back).is_some() {
                    self.stage = Some(Stage::Return);
                }
            }
            Stage::Return => {
                if let Some(mark) = find_mark(state, IconKind::Back) {
                    self.stage = None;
                    return Some(click_center(mark));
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
    fn clicks_item_then_returns_when_close_is_absent() {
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
        state.update_at(
            vec![mark(IconKind::Back, 40)],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            None
        );
        assert!(bot.is_running());
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(3)),
            Some(BotAction::MouseClick { x: 50, y: 15 })
        );
        assert!(!bot.is_running());
    }

    #[test]
    fn clicks_close_then_returns() {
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
            vec![mark(IconKind::Close, 60)],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 70, y: 15 })
        );
        assert!(bot.is_running());
        state.update_at(
            vec![mark(IconKind::Back, 80)],
            start + Duration::from_secs(3),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(3)),
            Some(BotAction::MouseClick { x: 90, y: 15 })
        );
        assert!(!bot.is_running());
    }

    #[test]
    fn keeps_searching_for_item_until_it_appears() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let mut state = StateMachine::default();
        bot.start(mark(IconKind::WorkBarEmpty, 0), start);
        bot.next_action_at(&state, start + Duration::from_secs(30));
        assert!(bot.is_running());
        state.update_at(
            vec![mark(IconKind::SixfoldPower, 20)],
            start + Duration::from_secs(31),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(31)),
            Some(BotAction::MouseClick { x: 30, y: 15 })
        );
    }

    #[test]
    fn waits_for_close_or_back_without_timeout() {
        let start = Instant::now();
        let mut bot = ShopManufactureBot::default();
        let mut state = StateMachine::default();
        bot.start(mark(IconKind::WorkBarEmpty, 0), start);
        state.update_at(
            vec![mark(IconKind::SixfoldPower, 20)],
            start + Duration::from_secs(1),
        );
        bot.next_action_at(&state, start + Duration::from_secs(1));
        state.update_at(vec![], start + Duration::from_secs(30));
        bot.next_action_at(&state, start + Duration::from_secs(30));
        assert!(bot.is_running());
        state.update_at(
            vec![mark(IconKind::Back, 80)],
            start + Duration::from_secs(31),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(31)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(32)),
            Some(BotAction::MouseClick { x: 90, y: 15 })
        );
    }
}
