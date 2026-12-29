use crate::recognition::{IconKind, IconMatch};

/// A game situation identified by one or more visible UI markers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Shop,
    Faction,
}

/// Keeps the latest recognized marker positions and derives the current situation.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StateMachine {
    marks: Vec<IconMatch>,
}

impl StateMachine {
    /// Replace the saved positions with the markers visible in the latest frame.
    pub fn update(&mut self, marks: Vec<IconMatch>) {
        self.marks = marks;
    }

    /// Return the markers currently saved by the state machine.
    pub fn marks(&self) -> &[IconMatch] {
        &self.marks
    }

    /// Return all situations whose defining marker is currently present.
    pub fn scenarios(&self) -> Vec<Scenario> {
        let mut scenarios = Vec::with_capacity(2);
        if self.has_marker(IconKind::GoTown) {
            scenarios.push(Scenario::Shop);
        }
        if self.has_marker(IconKind::Faction) {
            scenarios.push(Scenario::Faction);
        }
        scenarios
    }

    fn has_marker(&self, kind: IconKind) -> bool {
        self.marks.iter().any(|mark| mark.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::{Scenario, StateMachine};
    use crate::recognition::{IconKind, IconMatch};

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
    fn stores_marker_positions_and_identifies_shop_situation() {
        let go_town = mark(IconKind::GoTown, 31, 47);
        let mut state = StateMachine::default();
        state.update(vec![go_town]);

        assert_eq!(state.marks(), &[go_town]);
        assert_eq!(state.scenarios(), vec![Scenario::Shop]);
    }

    #[test]
    fn identifies_faction_situation() {
        let mut state = StateMachine::default();
        state.update(vec![mark(IconKind::Faction, 8, 12)]);

        assert_eq!(state.scenarios(), vec![Scenario::Faction]);
    }

    #[test]
    fn reports_both_situations_and_clears_old_positions_on_update() {
        let mut state = StateMachine::default();
        state.update(vec![
            mark(IconKind::GoTown, 1, 2),
            mark(IconKind::Faction, 3, 4),
        ]);
        assert_eq!(state.scenarios(), vec![Scenario::Shop, Scenario::Faction]);

        state.update(Vec::new());
        assert!(state.marks().is_empty());
        assert!(state.scenarios().is_empty());
    }
}
