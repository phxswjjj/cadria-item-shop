use crate::bot_action::BotAction;
use crate::faction_orders_bot::FactionOrdersBot;
use crate::faction_orders_complete_bot::FactionOrdersCompleteBot;
use crate::recognition::{IconKind, IconMatch};
use crate::resource_collection_bot::ResourceCollectionBot;
use crate::shop_complete_bot::ShopCompleteBot;
use crate::shop_manufacture_bot::ShopManufactureBot;
use crate::shop_orders_bot::ShopOrdersBot;
use crate::shop_orders_complete_bot::ShopOrdersCompleteBot;
use crate::state::{Scenario, StateMachine};
use crate::top_focus_bot::TopFocusBot;
use std::time::{Duration, Instant};

const RESOURCE_CLICK_COOLDOWN: Duration = Duration::from_secs(60);
const RESOURCE_MOVE_COOLDOWN: Duration = Duration::from_secs(30 * 60);
const SHOP_ORDERS_CLICK_COOLDOWN: Duration = Duration::from_secs(10);
const SHOP_COMPLETE_CLICK_COOLDOWN: Duration = Duration::from_secs(10);
const FACTION_ORDERS_COMPLETE_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_MARKER_COOLDOWN: Duration = Duration::from_secs(60);
const MANUFACTURE_MARKER_POSITION_TOLERANCE: usize = 20;
const FACTION_ORDERS_FLOW_COOLDOWN: Duration = Duration::from_secs(60);
const MANUFACTURE_INITIAL_WAIT: Duration = Duration::from_secs(2);
const MANUFACTURE_EXECUTE_COOLDOWN: Duration = Duration::from_secs(10);
const MANUFACTURE_RESOURCE_COOLDOWN: Duration = Duration::from_secs(60);

/// Selects and launches one complete flow bot at a time.
#[derive(Debug)]
pub struct MainBot {
    top_focus: TopFocusBot,
    shop_manufacture_enabled: bool,
    active_shop_orders: Option<ShopOrdersBot>,
    active_shop_manufacture: Option<ShopManufactureBot>,
    active_faction_orders: Option<FactionOrdersBot>,
    last_resource_click: Option<Instant>,
    last_resource_move: Option<Instant>,
    last_shop_orders_click: Option<Instant>,
    last_shop_complete_click: Option<Instant>,
    last_faction_orders_flow_completed: Option<Instant>,
    last_faction_orders_click: Option<Instant>,
    last_manufacture_marker_clicks: Vec<ManufactureMarkerClick>,
    last_manufacture_marker: Option<IconMatch>,
    last_manufacture_execute_click: Option<Instant>,
    last_manufacture_resource_click: Option<Instant>,
    shop_orders_entry_armed: bool,
    faction_orders_entry_armed: bool,
}

#[derive(Debug, Clone, Copy)]
struct ManufactureMarkerClick {
    marker: IconMatch,
    clicked_at: Instant,
}

/// An action paired with the flow bot that requested it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BotCommand {
    pub source: &'static str,
    pub target: Option<&'static str>,
    pub action: BotAction,
}

impl Default for MainBot {
    fn default() -> Self {
        Self::new(false)
    }
}

impl MainBot {
    /// Create MainBot with the optional shop-manufacture flow setting.
    pub fn new(shop_manufacture_enabled: bool) -> Self {
        Self {
            top_focus: TopFocusBot::default(),
            shop_manufacture_enabled,
            active_shop_orders: None,
            active_shop_manufacture: None,
            active_faction_orders: None,
            last_resource_click: None,
            last_resource_move: None,
            last_shop_orders_click: None,
            last_shop_complete_click: None,
            last_faction_orders_flow_completed: None,
            last_faction_orders_click: None,
            last_manufacture_marker_clicks: Vec::new(),
            last_manufacture_marker: None,
            last_manufacture_execute_click: None,
            last_manufacture_resource_click: None,
            shop_orders_entry_armed: true,
            faction_orders_entry_armed: true,
        }
    }
}

impl MainBot {
    /// Let the managed TopFocusBot decide whether a focus attempt may start.
    pub fn should_focus_window(&mut self, foreground_matches: bool, input_idle: Duration) -> bool {
        self.should_focus_window_at(foreground_matches, input_idle, Instant::now())
    }

    /// Deterministic focus-rule variant for tests and time-aware callers.
    pub fn should_focus_window_at(
        &mut self,
        foreground_matches: bool,
        input_idle: Duration,
        now: Instant,
    ) -> bool {
        self.top_focus
            .should_focus_at(foreground_matches, input_idle, now)
    }

    /// Return the name of the currently retained flow bot, if one is running.
    pub fn active_bot_name(&self) -> Option<&'static str> {
        if self.active_faction_orders.is_some() {
            Some("FactionOrdersBot")
        } else if self.active_shop_manufacture.is_some() {
            Some("ShopManufactureBot")
        } else {
            self.active_shop_orders.as_ref().map(|_| "ShopOrdersBot")
        }
    }

    /// Advance the active flow, or create a flow when its activation rule matches.
    pub fn next_action(&mut self, state: &StateMachine, screen_height: usize) -> Option<BotAction> {
        self.next_action_at(state, screen_height, Instant::now())
    }

    /// Advance the bot and retain the name of the bot responsible for its action.
    pub fn next_command(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
    ) -> Option<BotCommand> {
        let source = if self.active_faction_orders.is_some() {
            "FactionOrdersBot"
        } else if self.active_shop_manufacture.is_some() {
            "ShopManufactureBot"
        } else if self.active_shop_orders.is_some() {
            "ShopOrdersBot"
        } else {
            match state.scenario() {
                Some(Scenario::Shop)
                    if self.shop_manufacture_enabled
                        && state
                            .marks()
                            .iter()
                            .any(|mark| mark.kind == IconKind::WorkBarEmpty) =>
                {
                    "ShopManufactureBot"
                }
                Some(Scenario::Shop)
                    if state
                        .marks()
                        .iter()
                        .any(|mark| mark.kind == IconKind::WorkBarComplete)
                        && self.last_shop_complete_click.is_none_or(|last| {
                            Instant::now().saturating_duration_since(last)
                                >= SHOP_COMPLETE_CLICK_COOLDOWN
                        }) =>
                {
                    "ShopCompleteBot"
                }
                Some(Scenario::Shop) => "ResourceCollectionBot",
                Some(Scenario::ShopOrders)
                    if self.shop_orders_entry_armed
                        && state
                            .marks()
                            .iter()
                            .any(|mark| mark.kind == IconKind::WorkBarEmpty)
                        && self
                            .next_manufacture_marker(state, Instant::now())
                            .is_some() =>
                {
                    "ShopOrdersBot"
                }
                Some(Scenario::ShopOrders) => "ShopOrdersCompleteBot",
                Some(Scenario::Manufacture) => "ShopOrdersBot",
                Some(Scenario::Faction)
                    if state
                        .marks()
                        .iter()
                        .any(|mark| mark.kind == IconKind::Faction)
                        && state
                            .marks()
                            .iter()
                            .any(|mark| mark.kind == IconKind::Manufacture)
                        && state
                            .marks()
                            .iter()
                            .any(|mark| mark.kind == IconKind::WorkBarEmpty) =>
                {
                    "FactionOrdersBot"
                }
                Some(Scenario::Faction) => "FactionOrdersCompleteBot",
                _ => return None,
            }
        };
        self.next_action(state, screen_height).map(|action| {
            let target = action_target(action, state);
            BotCommand {
                source,
                target,
                action,
            }
        })
    }

    fn next_action_at(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        if let Some(mut flow) = self.active_faction_orders.take() {
            let action = flow.next_action_at(state, now);
            if flow.is_running() {
                self.active_faction_orders = Some(flow);
            } else {
                self.last_faction_orders_flow_completed = Some(now);
            }
            return action;
        }

        if let Some(mut flow) = self.active_shop_manufacture.take() {
            let action = flow.next_action_at(state, now);
            if flow.is_running() {
                self.active_shop_manufacture = Some(flow);
            }
            return action;
        }

        if let Some(mut flow) = self.active_shop_orders.take() {
            let action = flow.next_action_at(state, now);
            if flow.is_running() {
                self.active_shop_orders = Some(flow);
            }
            return action;
        }

        match state.scenario() {
            Some(Scenario::Shop) => {
                self.start_shop_manufacture_or_resource_flow(state, screen_height, now)
            }
            Some(Scenario::ShopOrders) => self.start_shop_orders_flow(state, now),
            Some(Scenario::Faction) => self.start_faction_orders_flow(state, now),
            Some(Scenario::Manufacture) => self.start_manufacture_action(state, now),
            Some(Scenario::FactionWar) | Some(Scenario::GeneralManufacture) | None => {
                self.shop_orders_entry_armed = true;
                None
            }
        }
    }

    fn start_shop_manufacture_or_resource_flow(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        let work_bar = state
            .marks()
            .iter()
            .find(|mark| mark.kind == IconKind::WorkBarEmpty)
            .copied();
        if self.shop_manufacture_enabled
            && let Some(work_bar) = work_bar
        {
            let mut flow = ShopManufactureBot::default();
            let action = flow.start(work_bar, now);
            self.active_shop_manufacture = Some(flow);
            return Some(action);
        }
        let has_completed_work_bar = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::WorkBarComplete);
        if has_completed_work_bar
            && self.last_shop_complete_click.is_none_or(|last| {
                now.saturating_duration_since(last) >= SHOP_COMPLETE_CLICK_COOLDOWN
            })
        {
            let action = ShopCompleteBot.next_action(state);
            if action.is_some() {
                self.last_shop_complete_click = Some(now);
                return action;
            }
        }
        self.start_resource_flow(state, screen_height, now)
    }

    fn start_faction_orders_flow(
        &mut self,
        state: &StateMachine,
        now: Instant,
    ) -> Option<BotAction> {
        let has_faction = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::Faction);
        let has_manufacture = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::Manufacture);
        let has_empty_work_bar = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::WorkBarEmpty);
        let has_completed_work_bar = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::WorkBarComplete);
        if has_faction && has_manufacture && has_empty_work_bar {
            if !self.faction_orders_entry_armed
                || self.last_faction_orders_flow_completed.is_some_and(|last| {
                    now.saturating_duration_since(last) < FACTION_ORDERS_FLOW_COOLDOWN
                })
            {
                return None;
            }
            self.faction_orders_entry_armed = false;
            let mut flow = FactionOrdersBot::default();
            let action = flow.next_action_at(state, now);
            if flow.is_running() {
                self.active_faction_orders = Some(flow);
            }
            return action;
        }

        self.faction_orders_entry_armed = true;
        if has_faction
            && has_manufacture
            && has_completed_work_bar
            && self.last_faction_orders_click.is_none_or(|last| {
                now.saturating_duration_since(last) >= FACTION_ORDERS_COMPLETE_COOLDOWN
            })
        {
            let action = FactionOrdersCompleteBot.next_action(state);
            if action.is_some() {
                self.last_faction_orders_click = Some(now);
            }
            return action;
        }
        None
    }

    fn start_resource_flow(
        &mut self,
        state: &StateMachine,
        screen_height: usize,
        now: Instant,
    ) -> Option<BotAction> {
        let expanded = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::CollectResourcesExpanded);
        if expanded
            && self
                .last_resource_click
                .is_none_or(|last| now.saturating_duration_since(last) >= RESOURCE_CLICK_COOLDOWN)
        {
            let action = ResourceCollectionBot::default().next_action(state, screen_height);
            if action.is_some() {
                self.last_resource_click = Some(now);
            }
            return action;
        }

        let closed = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::CollectResourcesClosed);
        if closed
            && self
                .last_resource_move
                .is_none_or(|last| now.saturating_duration_since(last) >= RESOURCE_MOVE_COOLDOWN)
        {
            let action = ResourceCollectionBot::default().next_action(state, screen_height);
            if matches!(action, Some(BotAction::MouseMove { .. })) {
                self.last_resource_move = Some(now);
            }
            return action;
        }
        None
    }

    fn start_shop_orders_flow(&mut self, state: &StateMachine, now: Instant) -> Option<BotAction> {
        let has_manufacture = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::Manufacture);
        let has_empty_work_bar = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::WorkBarEmpty);
        let has_completed_work_bar = state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::WorkBarComplete);
        if !has_manufacture || !has_empty_work_bar {
            self.shop_orders_entry_armed = true;
        }

        let manufacture_marker =
            if has_manufacture && has_empty_work_bar && self.shop_orders_entry_armed {
                self.next_manufacture_marker(state, now)
            } else {
                None
            };
        if let Some(manufacture_marker) = manufacture_marker {
            self.shop_orders_entry_armed = false;
            let mut flow = ShopOrdersBot::default();
            let action = flow.start_manufacture(manufacture_marker, now);
            self.last_manufacture_marker = Some(manufacture_marker);
            self.record_manufacture_marker_click(manufacture_marker, now);
            self.active_shop_orders = Some(flow);
            return Some(action);
        }

        if has_manufacture
            && has_completed_work_bar
            && self.last_shop_orders_click.is_none_or(|last| {
                now.saturating_duration_since(last) >= SHOP_ORDERS_CLICK_COOLDOWN
            })
        {
            let mut flow = ShopOrdersCompleteBot;
            let action = flow.next_action(state);
            if action.is_some() {
                self.last_shop_orders_click = Some(now);
            }
            return action;
        }
        None
    }

    fn next_manufacture_marker(&self, state: &StateMachine, now: Instant) -> Option<IconMatch> {
        let mut markers = state
            .marks()
            .iter()
            .filter(|mark| mark.kind == IconKind::Manufacture)
            .copied()
            .collect::<Vec<_>>();
        markers.sort_by_key(|marker| (marker.y, marker.x));
        markers.dedup_by(|a, b| same_manufacture_marker(*a, *b));
        if markers.is_empty() {
            return None;
        }

        let start = self
            .last_manufacture_marker
            .and_then(|last| {
                markers
                    .iter()
                    .position(|marker| same_manufacture_marker(*marker, last))
            })
            .map_or(0, |index| (index + 1) % markers.len());

        (0..markers.len())
            .map(|offset| markers[(start + offset) % markers.len()])
            .find(|marker| {
                self.last_manufacture_marker_clicks
                    .iter()
                    .find(|click| same_manufacture_marker(click.marker, *marker))
                    .is_none_or(|click| {
                        now.saturating_duration_since(click.clicked_at)
                            >= MANUFACTURE_MARKER_COOLDOWN
                    })
            })
    }

    fn record_manufacture_marker_click(&mut self, marker: IconMatch, now: Instant) {
        if let Some(click) = self
            .last_manufacture_marker_clicks
            .iter_mut()
            .find(|click| same_manufacture_marker(click.marker, marker))
        {
            click.marker = marker;
            click.clicked_at = now;
        } else {
            self.last_manufacture_marker_clicks
                .push(ManufactureMarkerClick {
                    marker,
                    clicked_at: now,
                });
        }
    }

    fn start_manufacture_action(
        &mut self,
        state: &StateMachine,
        now: Instant,
    ) -> Option<BotAction> {
        let elapsed = state
            .scenario_started_at()
            .map(|started| now.saturating_duration_since(started))
            .unwrap_or_default();
        if elapsed >= MANUFACTURE_INITIAL_WAIT
            && state
                .marks()
                .iter()
                .any(|mark| mark.kind == IconKind::ManufactureExecute)
            && self.last_manufacture_execute_click.is_none_or(|last| {
                now.saturating_duration_since(last) >= MANUFACTURE_EXECUTE_COOLDOWN
            })
        {
            let action = ShopOrdersBot::default().click_mark(state, IconKind::ManufactureExecute);
            if action.is_some() {
                self.last_manufacture_execute_click = Some(now);
            }
            return action;
        }

        if state
            .marks()
            .iter()
            .any(|mark| mark.kind == IconKind::CollectResourceAction)
            && self.last_manufacture_resource_click.is_none_or(|last| {
                now.saturating_duration_since(last) >= MANUFACTURE_RESOURCE_COOLDOWN
            })
        {
            let action =
                ShopOrdersBot::default().click_mark(state, IconKind::CollectResourceAction);
            if matches!(action, Some(BotAction::MouseClick { .. })) {
                self.last_manufacture_resource_click = Some(now);
            }
            return action;
        }
        None
    }
}

fn same_manufacture_marker(a: IconMatch, b: IconMatch) -> bool {
    a.x.abs_diff(b.x) <= MANUFACTURE_MARKER_POSITION_TOLERANCE
        && a.y.abs_diff(b.y) <= MANUFACTURE_MARKER_POSITION_TOLERANCE
}

fn action_target(action: BotAction, state: &StateMachine) -> Option<&'static str> {
    let (x, y) = match action {
        BotAction::MouseClick { x, y } | BotAction::MouseMove { x, y, .. } => (x, y),
        BotAction::KeyPress { .. } => return None,
    };
    state
        .marks()
        .iter()
        .find(|mark| mark.x + mark.width / 2 == x && mark.y + mark.height / 2 == y)
        .map(|mark| mark.kind.label())
}

#[cfg(test)]
mod tests {
    use super::{MainBot, action_target};
    use crate::bot_action::BotAction;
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
    fn associates_action_with_the_detected_marker_label() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 10, 10, 20, 20),
            mark(IconKind::CollectResourcesExpanded, 100, 60, 40, 30),
        ]);

        assert_eq!(
            action_target(BotAction::MouseClick { x: 120, y: 75 }, &state),
            Some("收資源(展開)")
        );
    }

    #[test]
    fn manages_top_focus_bot_conditions_and_cooldown() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        assert!(!bot.should_focus_window_at(true, Duration::from_secs(601), start));
        assert!(!bot.should_focus_window_at(false, Duration::from_secs(600), start));
        assert!(bot.should_focus_window_at(false, Duration::from_secs(601), start));
        assert!(!bot.should_focus_window_at(
            false,
            Duration::from_secs(601),
            start + Duration::from_secs(599)
        ));
        assert!(bot.should_focus_window_at(
            false,
            Duration::from_secs(601),
            start + Duration::from_secs(600)
        ));
    }

    #[test]
    fn launches_and_drops_resource_flow_after_one_action() {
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

        assert_eq!(
            bot.next_action_at(&state, 500, start),
            Some(BotAction::MouseClick { x: 120, y: 75 })
        );
        assert!(bot.active_shop_orders.is_none());
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(59)),
            None
        );
    }

    #[test]
    fn shop_empty_work_bar_starts_shop_manufacture_before_resource_collection() {
        let start = Instant::now();
        let mut bot = MainBot::new(true);
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 5, 5, 20, 20),
                mark(IconKind::WorkBarEmpty, 40, 50, 30, 20),
                mark(IconKind::CollectResourcesExpanded, 100, 50, 30, 20),
            ],
            start,
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start),
            Some(BotAction::MouseClick { x: 55, y: 60 })
        );
        assert_eq!(bot.active_bot_name(), Some("ShopManufactureBot"));
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(59)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(60)),
            None
        );
        assert_eq!(bot.active_bot_name(), Some("ShopManufactureBot"));
    }

    #[test]
    fn shop_manufacture_can_restart_immediately_after_completion() {
        let start = Instant::now();
        let mut bot = MainBot::new(true);
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 5, 5, 20, 20),
                mark(IconKind::WorkBarEmpty, 40, 50, 30, 20),
            ],
            start,
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start),
            Some(BotAction::MouseClick { x: 55, y: 60 })
        );

        state.update_at(
            vec![mark(IconKind::DeceptionWatch, 100, 50, 30, 20)],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 115, y: 60 })
        );

        state.update_at(
            vec![mark(IconKind::Close, 150, 50, 30, 20)],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 165, y: 60 })
        );

        state.update_at(
            vec![
                mark(IconKind::GoTown, 5, 5, 20, 20),
                mark(IconKind::Back, 200, 50, 30, 20),
                mark(IconKind::WorkBarEmpty, 40, 50, 30, 20),
            ],
            start + Duration::from_secs(3),
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(3)),
            Some(BotAction::MouseClick { x: 215, y: 60 })
        );
        assert_eq!(
            bot.next_action_at(&state, 600, start + Duration::from_secs(3)),
            Some(BotAction::MouseClick { x: 55, y: 60 })
        );
    }

    #[test]
    fn launches_shop_completed_work_bar_bot_with_its_own_cooldown() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 10, 10, 80, 20),
                mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
            ],
            start,
        );
        let expected = Some(BotAction::MouseClick { x: 215, y: 125 });
        assert_eq!(bot.next_action_at(&state, 500, start), expected);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(9)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(10)),
            expected
        );
    }

    #[test]
    fn shop_manufacture_precedes_completed_work_bar_when_both_are_visible() {
        let start = Instant::now();
        let mut bot = MainBot::new(true);
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 10, 10, 80, 20),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
                mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
            ],
            start,
        );

        assert_eq!(
            bot.next_action_at(&state, 500, start),
            Some(BotAction::MouseClick { x: 205, y: 130 })
        );
        assert_eq!(bot.active_bot_name(), Some("ShopManufactureBot"));
    }

    #[test]
    fn shop_manufacture_is_disabled_by_default() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::GoTown, 5, 5, 20, 20),
                mark(IconKind::WorkBarEmpty, 40, 50, 30, 20),
                mark(IconKind::CollectResourcesExpanded, 100, 50, 30, 20),
            ],
            start,
        );

        assert_eq!(
            bot.next_action_at(&state, 600, start),
            Some(BotAction::MouseClick { x: 115, y: 60 })
        );
        assert_eq!(bot.active_bot_name(), None);
    }

    #[test]
    fn creates_shop_orders_flow_and_skips_leave_marker_check() {
        let start = Instant::now();
        let mut bot = MainBot::default();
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
            bot.next_action_at(&state, 500, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );
        assert!(bot.active_shop_orders.is_some());
        assert_eq!(bot.active_bot_name(), Some("ShopOrdersBot"));
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(1)),
            None
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Leave, 300, 100, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_millis(1500),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(1500)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
            ],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
        assert!(bot.active_shop_orders.is_none());
        assert_eq!(bot.active_bot_name(), None);
    }

    #[test]
    fn creates_faction_orders_flow_only_when_all_three_markers_are_present() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::Faction, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
            ],
            start,
        );
        assert_eq!(bot.next_action_at(&state, 500, start), None);
        assert!(bot.active_faction_orders.is_none());

        state.update_at(
            vec![
                mark(IconKind::Faction, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
            ],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );
        assert_eq!(bot.active_bot_name(), Some("FactionOrdersBot"));

        state.update_at(
            vec![
                mark(IconKind::Faction, 10, 10, 80, 20),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
    }

    #[test]
    fn manufacture_markers_rotate_and_each_has_its_own_cooldown() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        let entry_markers = vec![
            mark(IconKind::ShopOrders, 10, 10, 80, 20),
            mark(IconKind::Manufacture, 110, 140, 40, 30),
            mark(IconKind::Manufacture, 110, 20, 40, 30),
            mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
        ];
        state.update_at(entry_markers.clone(), start);
        assert_eq!(
            bot.next_action_at(&state, 500, start),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 140, 40, 30),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_secs(1),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(1)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 140, 40, 30),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
            ],
            start + Duration::from_secs(2),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(2)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(2100)),
            None
        );

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 140, 40, 30),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
            ],
            start + Duration::from_millis(2200),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(2200)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(2300)),
            None
        );

        state.update_at(entry_markers.clone(), start + Duration::from_millis(2400));
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(2400)),
            Some(BotAction::MouseClick { x: 130, y: 155 })
        );

        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 140, 40, 30),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::CollectResourceAction, 200, 80, 30, 30),
            ],
            start + Duration::from_millis(3400),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(3400)),
            Some(BotAction::MouseClick { x: 215, y: 95 })
        );
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 140, 40, 30),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::ManufactureExecute, 300, 100, 40, 30),
            ],
            start + Duration::from_millis(4400),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(4400)),
            Some(BotAction::MouseClick { x: 320, y: 115 })
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(4500)),
            None
        );
        state.update_at(entry_markers, start + Duration::from_millis(4600));
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(4600)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_millis(59_999)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(60)),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );
    }

    #[test]
    fn launches_completed_work_bar_bot_from_the_three_requested_markers() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::ShopOrders, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
            ],
            start,
        );
        let expected = Some(BotAction::MouseClick { x: 215, y: 125 });
        assert_eq!(bot.next_action_at(&state, 500, start), expected);
        assert!(bot.active_shop_orders.is_none());
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(9)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(10)),
            expected
        );
    }

    #[test]
    fn launches_faction_completed_work_bar_bot_and_prioritizes_empty_work_bar() {
        let start = Instant::now();
        let mut bot = MainBot::default();
        let mut state = StateMachine::default();
        state.update_at(
            vec![
                mark(IconKind::Faction, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
            ],
            start,
        );
        let expected = Some(BotAction::MouseClick { x: 215, y: 125 });
        assert_eq!(bot.next_action_at(&state, 500, start), expected);
        assert_eq!(bot.active_bot_name(), None);
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(9)),
            None
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(10)),
            expected
        );

        state.update_at(
            vec![
                mark(IconKind::Faction, 10, 10, 80, 20),
                mark(IconKind::Manufacture, 110, 20, 40, 30),
                mark(IconKind::WorkBarEmpty, 180, 100, 50, 60),
                mark(IconKind::WorkBarComplete, 200, 120, 30, 10),
            ],
            start + Duration::from_secs(11),
        );
        assert_eq!(
            bot.next_action_at(&state, 500, start + Duration::from_secs(11)),
            Some(BotAction::MouseClick { x: 130, y: 35 })
        );
        assert_eq!(bot.active_bot_name(), Some("FactionOrdersBot"));
    }
}
