use crate::recognition::{IconKind, IconMatch};
use std::time::{Duration, Instant};

const MANUFACTURE_SCENARIO_DURATION: Duration = Duration::from_secs(60);

/// The single active game situation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Shop,
    Faction,
    ShopOrders,
    Manufacture,
    GeneralManufacture,
    FactionWar,
}

/// Keeps the latest marker positions and the single active game situation.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StateMachine {
    marks: Vec<IconMatch>,
    scenario: Option<Scenario>,
    scenario_started_at: Option<Instant>,
}

impl StateMachine {
    /// Replace saved marker positions and refresh the marker-derived situation.
    pub fn update(&mut self, marks: Vec<IconMatch>) {
        self.update_at(marks, Instant::now());
    }

    /// Deterministic update variant for tests and time-aware callers.
    pub fn update_at(&mut self, marks: Vec<IconMatch>, now: Instant) {
        self.marks = marks;
        if self.has_marker(IconKind::War) {
            self.scenario = Some(Scenario::FactionWar);
            self.scenario_started_at = None;
            return;
        }
        if self.has_marker(IconKind::GeneralManufacture) {
            self.scenario = Some(Scenario::GeneralManufacture);
            self.scenario_started_at = None;
            return;
        }
        if self.scenario == Some(Scenario::Manufacture)
            && self.scenario_started_at.is_some_and(|started| {
                now.saturating_duration_since(started) < MANUFACTURE_SCENARIO_DURATION
            })
        {
            return;
        }

        self.scenario_started_at = None;
        self.scenario = if self.has_marker(IconKind::ShopOrders) {
            Some(Scenario::ShopOrders)
        } else if self.has_marker(IconKind::Faction) {
            Some(Scenario::Faction)
        } else if self.has_marker(IconKind::GoTown) {
            Some(Scenario::Shop)
        } else {
            None
        };
    }

    /// Enter a timed scenario such as Manufacture.
    pub fn enter_scenario(&mut self, scenario: Scenario) {
        self.enter_scenario_at(scenario, Instant::now());
    }

    /// Deterministic scenario transition variant for tests and time-aware callers.
    pub fn enter_scenario_at(&mut self, scenario: Scenario, now: Instant) {
        self.scenario = Some(scenario);
        self.scenario_started_at = (scenario == Scenario::Manufacture).then_some(now);
    }

    /// Return the one active scenario, if any.
    pub fn scenario(&self) -> Option<Scenario> {
        self.scenario
    }

    /// Return the time at which the current scenario began.
    pub fn scenario_started_at(&self) -> Option<Instant> {
        self.scenario_started_at
    }

    /// Return the markers currently saved by the state machine.
    pub fn marks(&self) -> &[IconMatch] {
        &self.marks
    }

    fn has_marker(&self, kind: IconKind) -> bool {
        self.marks.iter().any(|mark| mark.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::{Scenario, StateMachine};
    use crate::recognition::{IconKind, IconMatch};
    use std::time::{Duration, Instant};

    fn mark(kind: IconKind, x: usize, y: usize) -> IconMatch {
        IconMatch {
            kind,
            x,
            y,
            width: 20,
            height: 10,
        }
    }

    #[test]
    fn saves_marker_positions_and_selects_only_one_marker_derived_scenario() {
        let go_town = mark(IconKind::GoTown, 31, 47);
        let mut state = StateMachine::default();
        let shop_orders = mark(IconKind::ShopOrders, 80, 12);
        state.update(vec![go_town, mark(IconKind::Faction, 8, 12), shop_orders]);

        assert_eq!(
            state.marks(),
            &[go_town, mark(IconKind::Faction, 8, 12), shop_orders]
        );
        assert_eq!(state.scenario(), Some(Scenario::ShopOrders));
    }

    #[test]
    fn identifies_faction_and_shop_orders_scenarios() {
        let mut state = StateMachine::default();
        state.update(vec![mark(IconKind::Faction, 8, 12)]);
        assert_eq!(state.scenario(), Some(Scenario::Faction));

        state.update(vec![mark(IconKind::ShopOrders, 80, 12)]);
        assert_eq!(state.scenario(), Some(Scenario::ShopOrders));
    }

    #[test]
    fn general_manufacture_marker_selects_its_scenario_until_removed() {
        let start = Instant::now();
        let mut state = StateMachine::default();
        state.enter_scenario_at(Scenario::Manufacture, start);
        state.update_at(
            vec![
                mark(IconKind::GeneralManufacture, 8, 12),
                mark(IconKind::Faction, 80, 12),
            ],
            start + Duration::from_secs(1),
        );
        assert_eq!(state.scenario(), Some(Scenario::GeneralManufacture));
        assert_eq!(state.scenario_started_at(), None);
        state.update_at(
            vec![mark(IconKind::Faction, 80, 12)],
            start + Duration::from_secs(2),
        );
        assert_eq!(state.scenario(), Some(Scenario::Faction));
    }

    #[test]
    fn war_emblem_selects_faction_war_until_removed() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::Faction, 0, 0),
            mark(IconKind::War, 5, 5),
        ]);
        assert_eq!(state.scenario(), Some(Scenario::FactionWar));
        state.update(vec![mark(IconKind::Faction, 0, 0)]);
        assert_eq!(state.scenario(), Some(Scenario::Faction));
    }

    #[test]
    fn manufacture_scenario_exits_after_one_minute_to_marker_derived_scenario() {
        let start = Instant::now();
        let mut state = StateMachine::default();
        state.update_at(vec![mark(IconKind::ShopOrders, 80, 12)], start);
        state.enter_scenario_at(Scenario::Manufacture, start);

        state.update_at(
            vec![mark(IconKind::ShopOrders, 80, 12)],
            start + Duration::from_secs(59),
        );
        assert_eq!(state.scenario(), Some(Scenario::Manufacture));

        state.update_at(
            vec![mark(IconKind::ShopOrders, 80, 12)],
            start + Duration::from_secs(60),
        );
        assert_eq!(state.scenario(), Some(Scenario::ShopOrders));
        assert_eq!(state.scenario_started_at(), None);
    }

    #[test]
    fn clears_marks_and_scenario_when_no_marker_is_visible() {
        let mut state = StateMachine::default();
        state.update(vec![mark(IconKind::Faction, 8, 12)]);
        state.update(Vec::new());

        assert!(state.marks().is_empty());
        assert_eq!(state.scenario(), None);
    }
}
