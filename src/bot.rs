use crate::recognition::{IconKind, IconMatch};
use crate::state::{Scenario, StateMachine};
use std::time::{Duration, Instant};

const COLLECT_RESOURCES_COOLDOWN: Duration = Duration::from_secs(60);
const COLLECT_RESOURCES_CLOSED_COOLDOWN: Duration = Duration::from_secs(60 * 60);
const COLLECT_RESOURCES_CLOSED_MOVE_DURATION: Duration = Duration::from_secs(2);
const SHOP_ORDERS_CLICK_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_INITIAL_WAIT: Duration = Duration::from_secs(2);
const MANUFACTURE_ACTION_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_RESOURCE_COOLDOWN: Duration = Duration::from_secs(60);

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
#[derive(Debug)]
pub struct Bot {
    last_collect_resources_click: Option<Instant>,
    last_collect_resources_closed_move: Option<Instant>,
    last_shop_orders_click: Option<Instant>,
    last_manufacture_execute_click: Option<Instant>,
    last_manufacture_resource_click: Option<Instant>,
    manufacture_entry_armed: bool,
}

impl Default for Bot {
    fn default() -> Self {
        Self {
            last_collect_resources_click: None,
            last_collect_resources_closed_move: None,
            last_shop_orders_click: None,
            last_manufacture_execute_click: None,
            last_manufacture_resource_click: None,
            manufacture_entry_armed: true,
        }
    }
}

impl Bot {
    /// Return the next action for the current state, if a configured rule matches.
    /// The expanded resource button is clicked no more than once per minute.
    pub fn next_action(
        &mut self,
        state: &mut StateMachine,
        screen_height: usize,
    ) -> Option<BotAction> {
        self.next_action_at(state, screen_height, Instant::now())
    }

    fn next_action_at(
        &mut self,
        state: &mut StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        match state.scenario() {
            Some(Scenario::Manufacture) => {
                let elapsed = state
                    .scenario_started_at()
                    .map(|started| now.saturating_duration_since(started))
                    .unwrap_or_default();
                if elapsed >= MANUFACTURE_INITIAL_WAIT
                    && let Some(mark) = state
                        .marks()
                        .iter()
                        .find(|mark| mark.kind == IconKind::ManufactureExecute)
                        .copied()
                    && self
                        .last_manufacture_execute_click
                        .is_none_or(|last_click| {
                            now.saturating_duration_since(last_click) >= MANUFACTURE_ACTION_COOLDOWN
                        })
                {
                    self.last_manufacture_execute_click = Some(now);
                    return Some(click_center(mark));
                }

                if let Some(mark) = state
                    .marks()
                    .iter()
                    .find(|mark| mark.kind == IconKind::CollectResourceAction)
                    .copied()
                    && self
                        .last_manufacture_resource_click
                        .is_none_or(|last_click| {
                            now.saturating_duration_since(last_click)
                                >= MANUFACTURE_RESOURCE_COOLDOWN
                        })
                {
                    self.last_manufacture_resource_click = Some(now);
                    return Some(click_center(mark));
                }
            }
            Some(Scenario::Shop) => {
                self.manufacture_entry_armed = true;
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
                            now.saturating_duration_since(last_move)
                                >= COLLECT_RESOURCES_CLOSED_COOLDOWN
                        })
                {
                    self.last_collect_resources_closed_move = Some(now);
                    return Some(move_down_from_center(mark, screen_height));
                }
            }

            Some(Scenario::ShopOrders) => {
                let manufacture = state
                    .marks()
                    .iter()
                    .find(|mark| mark.kind == IconKind::Manufacture)
                    .copied();
                let has_empty_work_bar =
                    state.marks().iter().any(|mark| mark.kind == IconKind::Tool);
                if manufacture.is_none() || !has_empty_work_bar {
                    self.manufacture_entry_armed = true;
                }

                if let Some(manufacture) = manufacture {
                    if has_empty_work_bar {
                        if self.manufacture_entry_armed
                            && self.last_shop_orders_click.is_none_or(|last_click| {
                                now.saturating_duration_since(last_click)
                                    >= SHOP_ORDERS_CLICK_COOLDOWN
                            })
                        {
                            self.last_shop_orders_click = Some(now);
                            self.manufacture_entry_armed = false;
                            state.enter_scenario_at(Scenario::Manufacture, now);
                            return Some(click_center(manufacture));
                        }
                        return None;
                    }

                    if let Some(mark) = state
                        .marks()
                        .iter()
                        .find(|mark| mark.kind == IconKind::GeneralWorkBarComplete)
                        .copied()
                        && self.last_shop_orders_click.is_none_or(|last_click| {
                            now.saturating_duration_since(last_click) >= SHOP_ORDERS_CLICK_COOLDOWN
                        })
                    {
                        self.last_shop_orders_click = Some(now);
                        return Some(click_center(mark));
                    }
                }
            }
            _ => self.manufacture_entry_armed = true,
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
    fn clicks_expanded_resource_marker_in_shop_situation() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);

        assert_eq!(
            Bot::default().next_action_at(&mut state, 500, Instant::now()),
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
        assert_eq!(bot.next_action_at(&mut state, 500, Instant::now()), None);

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(bot.next_action_at(&mut state, 500, Instant::now()), None);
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
        assert_eq!(bot.next_action_at(&mut state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(59)),
            None
        );

        state.update(vec![mark(IconKind::GoTown, 10, 10, 20, 20)]);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(59)),
            None
        );
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(60)),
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
        assert_eq!(bot.next_action_at(&mut state, 1000, start), expected);
        assert_eq!(
            bot.next_action_at(&mut state, 1000, start + Duration::from_secs(3599)),
            None
        );
        assert_eq!(
            bot.next_action_at(&mut state, 1000, start + Duration::from_secs(3600)),
            expected
        );
    }

    #[test]
    fn clicks_completed_work_bar_with_manufacture_in_shop_orders_and_cools_down_for_ten_seconds() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::GeneralWorkBarComplete, 200, 120, 30, 10),
        ]);
        let expected = Some(BotAction::MouseClick { x: 215, y: 125 });
        assert_eq!(bot.next_action_at(&mut state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(9)),
            None
        );
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(10)),
            expected
        );
    }

    #[test]
    fn does_not_click_completed_work_bar_without_manufacture_marker() {
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::GeneralWorkBarComplete, 200, 120, 30, 10),
        ]);

        assert_eq!(bot.next_action_at(&mut state, 500, Instant::now()), None);
    }

    #[test]
    fn clicks_manufacture_when_empty_work_bar_is_present_and_uses_ten_second_cooldown() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
            mark(IconKind::Tool, 180, 100, 50, 60),
        ]);
        let expected = Some(BotAction::MouseClick { x: 130, y: 35 });
        assert_eq!(bot.next_action_at(&mut state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(1)),
            None
        );
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
        assert_eq!(state.scenario(), Some(Scenario::Manufacture));
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(11)),
            None
        );
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(12)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
    }

    #[test]
    fn clicks_collect_resource_in_manufacture_and_waits_two_seconds_for_manufacture_button() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start,
        );
        state.enter_scenario_at(Scenario::Manufacture, start);

        assert_eq!(
            bot.next_action_at(&mut state, 500, start),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
    }

    #[test]
    fn collect_resource_cooldown_is_one_minute_in_manufacture() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![mark(IconKind::CollectResourceAction, 200, 80, 30, 30)],
            start,
        );
        state.enter_scenario_at(Scenario::Manufacture, start);

        let expected = Some(BotAction::MouseClick { x: 215, y: 95 });
        assert_eq!(bot.next_action_at(&mut state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(59)),
            None
        );
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(60)),
            expected
        );
    }

    #[test]
    fn manufacture_exits_after_one_minute_without_immediate_reentry() {
        let start = Instant::now();
        let mut bot = Bot::default();
        let mut state = StateMachine::default();
        let markers = vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::Tool, 180, 100, 50, 60),
        ];
        state.update_at(markers.clone(), start);
        assert_eq!(
            bot.next_action_at(&mut state, 500, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );

        state.update_at(markers, start + Duration::from_secs(60));
        assert_eq!(state.scenario(), Some(Scenario::ShopOrders));
        assert_eq!(
            bot.next_action_at(&mut state, 500, start + Duration::from_secs(60)),
            None
        );
    }
}
