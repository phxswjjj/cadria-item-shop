use crate::bot_action::{BotAction, click_center};
use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::{Duration, Instant};

const SHOP_ORDERS_CLICK_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_INITIAL_WAIT: Duration = Duration::from_secs(2);
const MANUFACTURE_EXECUTE_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_RESOURCE_COOLDOWN: Duration = Duration::from_secs(60);
const RESOURCE_WAIT: Duration = Duration::from_secs(2);
const MANUFACTURE_RESULT_WAIT: Duration = Duration::from_secs(5);
const CLOSE_WAIT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy)]
enum ManufactureStage {
    Resources { deadline: Instant },
    ManufactureResult { deadline: Instant },
    Close { deadline: Instant },
}

/// Owns automated actions for the shop-orders and manufacture situations.
#[derive(Debug)]
pub struct ShopOrdersBot {
    last_shop_orders_click: Option<Instant>,
    last_manufacture_execute_click: Option<Instant>,
    last_manufacture_resource_click: Option<Instant>,
    manufacture_entry_armed: bool,
    manufacture_stage: Option<ManufactureStage>,
}

impl Default for ShopOrdersBot {
    fn default() -> Self {
        Self {
            last_shop_orders_click: None,
            last_manufacture_execute_click: None,
            last_manufacture_resource_click: None,
            manufacture_entry_armed: true,
            manufacture_stage: None,
        }
    }
}

impl ShopOrdersBot {
    /// Return the next shop-orders or manufacture action, if a rule matches.
    pub fn next_action(&mut self, state: &StateMachine) -> Option<BotAction> {
        self.next_action_at(state, Instant::now())
    }

    pub(crate) fn next_action_at(
        &mut self,
        state: &StateMachine,
        now: Instant,
    ) -> Option<BotAction> {
        if let Some(stage) = self.manufacture_stage {
            return self.advance_manufacture(state, stage, now);
        }

        match state.scenario() {
            Some(Scenario::Manufacture) => self.manufacture_action(state, now),
            Some(Scenario::ShopOrders) => self.shop_orders_action(state, now),
            _ => {
                self.manufacture_entry_armed = true;
                None
            }
        }
    }

    pub(crate) fn is_running(&self) -> bool {
        self.manufacture_stage.is_some()
    }

    pub(crate) fn start_manufacture(&mut self, marker: IconMatch, now: Instant) -> BotAction {
        self.last_shop_orders_click = Some(now);
        self.manufacture_entry_armed = false;
        self.manufacture_stage = Some(ManufactureStage::Resources {
            deadline: now + RESOURCE_WAIT,
        });
        click_center(marker)
    }

    pub(crate) fn click_mark(&mut self, state: &StateMachine, kind: IconKind) -> Option<BotAction> {
        find_mark(state, kind).map(click_center)
    }

    fn shop_orders_action(&mut self, state: &StateMachine, now: Instant) -> Option<BotAction> {
        let manufacture = find_mark(state, IconKind::Manufacture);
        let has_empty_work_bar = find_mark(state, IconKind::WorkBarEmpty).is_some();
        if manufacture.is_none() || !has_empty_work_bar {
            self.manufacture_entry_armed = true;
        }

        if has_empty_work_bar && let Some(manufacture) = manufacture {
            if self.manufacture_entry_armed
                && self.last_shop_orders_click.is_none_or(|last_click| {
                    now.saturating_duration_since(last_click) >= SHOP_ORDERS_CLICK_COOLDOWN
                })
            {
                return Some(self.start_manufacture(manufacture, now));
            }
            return None;
        }
        None
    }

    fn manufacture_action(&mut self, state: &StateMachine, now: Instant) -> Option<BotAction> {
        let elapsed = state
            .scenario_started_at()
            .map(|started| now.saturating_duration_since(started))
            .unwrap_or_default();
        if elapsed >= MANUFACTURE_INITIAL_WAIT
            && let Some(mark) = find_mark(state, IconKind::ManufactureExecute)
            && self
                .last_manufacture_execute_click
                .is_none_or(|last_click| {
                    now.saturating_duration_since(last_click) >= MANUFACTURE_EXECUTE_COOLDOWN
                })
        {
            self.last_manufacture_execute_click = Some(now);
            return Some(click_center(mark));
        }

        if let Some(mark) = find_mark(state, IconKind::CollectResourceAction)
            && self
                .last_manufacture_resource_click
                .is_none_or(|last_click| {
                    now.saturating_duration_since(last_click) >= MANUFACTURE_RESOURCE_COOLDOWN
                })
        {
            self.last_manufacture_resource_click = Some(now);
            return Some(click_center(mark));
        }
        None
    }

    fn advance_manufacture(
        &mut self,
        state: &StateMachine,
        stage: ManufactureStage,
        now: Instant,
    ) -> Option<BotAction> {
        match stage {
            ManufactureStage::Resources { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::CollectResourceAction)
                {
                    self.manufacture_stage = Some(ManufactureStage::ManufactureResult {
                        deadline: now + MANUFACTURE_RESULT_WAIT,
                    });
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.manufacture_stage = Some(ManufactureStage::ManufactureResult {
                        deadline: now + MANUFACTURE_RESULT_WAIT,
                    });
                }
            }
            ManufactureStage::ManufactureResult { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::ManufactureExecute)
                {
                    self.manufacture_stage = None;
                    return Some(click_center(mark));
                }
                if now <= deadline && find_mark(state, IconKind::ManufactureDiamond).is_some() {
                    self.manufacture_stage = Some(ManufactureStage::Close {
                        deadline: now + CLOSE_WAIT,
                    });
                } else if now >= deadline {
                    self.manufacture_stage = None;
                }
            }
            ManufactureStage::Close { deadline } => {
                if now <= deadline
                    && let Some(mark) = find_mark(state, IconKind::Close)
                {
                    self.manufacture_stage = None;
                    return Some(click_center(mark));
                }
                if now >= deadline {
                    self.manufacture_stage = None;
                }
            }
        }
        None
    }
}

fn find_mark(state: &StateMachine, kind: IconKind) -> Option<IconMatch> {
    state.marks().iter().find(|mark| mark.kind == kind).copied()
}

#[cfg(test)]
mod tests {
    use super::ShopOrdersBot;
    use crate::bot_action::BotAction;
    use crate::recognition::{IconKind, IconMatch};
    use crate::state::{Scenario, StateMachine};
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
    fn clicks_manufacture_and_runs_the_configured_marker_sequence() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
            ],
            start,
        );
        assert_eq!(
            bot.next_action_at(&state, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
            ],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
        assert!(!bot.is_running());
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(3)),
            None
        );
    }

    #[test]
    fn ignores_leave_marker_and_continues_to_resource_search() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
            ],
            start,
        );
        assert!(bot.next_action_at(&state, start).is_some());
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Leave, 300, 100, 40, 30),
            ],
            start + Duration::from_millis(500),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_millis(500)),
            None
        );
        assert!(bot.is_running());
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Leave, 300, 100, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
    }

    #[test]
    fn diamond_manufacture_marker_advances_to_close_click() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
            ],
            start,
        );
        assert_eq!(
            bot.next_action_at(&state, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::ManufactureDiamond, 300, 100, 50, 25),
            ],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            None
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::ManufactureDiamond, 300, 100, 50, 25),
            ],
            start + Duration::from_secs(3),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(3)),
            None
        );
        assert!(bot.is_running());

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Close, 400, 20, 40, 40),
            ],
            start + Duration::from_secs(4),
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(4)),
            Some(BotAction::MouseClick { x: 420, y: 40 })
        );
        assert!(!bot.is_running());
    }

    #[test]
    fn does_not_click_completed_work_bar() {
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
        ]);

        assert_eq!(bot.next_action_at(&state, Instant::now()), None);
    }

    #[test]
    fn continues_running_when_scenario_marker_disappears_after_entry_click() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
            ],
            start,
        );
        assert_eq!(
            bot.next_action_at(&state, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );

        state.update_at(
            vec![mark(IconKind::ManufactureExecute, 300, 100, 40, 30)],
            start + Duration::from_millis(500),
        );
        assert_eq!(state.scenario(), None);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_millis(500)),
            None
        );
        assert!(bot.is_running());

        state.update_at(
            vec![mark(IconKind::CollectResourceAction, 200, 80, 30, 30)],
            start + Duration::from_secs(1),
        );
        assert_eq!(state.scenario(), None);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
    }

    #[test]
    fn manufacture_scenario_uses_one_minute_resource_cooldown() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![mark(IconKind::CollectResourceAction, 200, 80, 30, 30)],
            start,
        );
        state.enter_scenario_at(Scenario::Manufacture, start);
        assert_eq!(
            bot.next_action_at(&state, start),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(59)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(60)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
    }

    #[test]
    fn manufacture_execute_waits_two_seconds_then_uses_ten_second_cooldown() {
        let start = Instant::now();
        let mut bot = ShopOrdersBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![mark(IconKind::ManufactureExecute, 300, 100, 40, 30)],
            start,
        );
        state.enter_scenario_at(Scenario::Manufacture, start);

        let expected = Some(BotAction::MouseClick { x: 320, y: 115 });
        assert_eq!(bot.next_action_at(&state, start), None);
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(2)),
            expected
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(11)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, start + Duration::from_secs(12)),
            expected
        );
    }
}
