pub mod bot_action;
pub mod faction_orders_bot;
pub mod faction_orders_complete_bot;
pub mod log_service;
pub mod main_bot;
pub mod recognition;
pub mod resource_collection_bot;
pub mod shop_complete_bot;
pub mod shop_manufacture_bot;
pub mod shop_orders_bot;
pub mod shop_orders_complete_bot;
pub mod state;
pub mod top_focus_bot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeState {
    Running,
    Paused,
    Stopped,
}

impl RuntimeState {
    pub fn update(self, stop_pressed: bool, caps_lock_on: bool) -> Self {
        if self == Self::Stopped || stop_pressed {
            Self::Stopped
        } else if caps_lock_on {
            Self::Paused
        } else {
            Self::Running
        }
    }

    pub fn shows_overlay(self, game_is_foreground: bool) -> bool {
        self == Self::Running && game_is_foreground
    }
}

#[cfg(test)]
mod tests {
    use super::RuntimeState;

    #[test]
    fn caps_lock_pauses_and_releasing_it_resumes() {
        let paused = RuntimeState::Running.update(false, true);
        assert_eq!(paused, RuntimeState::Paused);
        assert!(!paused.shows_overlay(true));
        assert_eq!(paused.update(false, false), RuntimeState::Running);
    }

    #[test]
    fn f12_stops_even_when_paused_and_cannot_resume() {
        let stopped = RuntimeState::Paused.update(true, true);
        assert_eq!(stopped, RuntimeState::Stopped);
        assert_eq!(stopped.update(false, false), RuntimeState::Stopped);
        assert!(!stopped.shows_overlay(true));
    }

    #[test]
    fn overlay_requires_the_game_to_be_foreground() {
        assert!(RuntimeState::Running.shows_overlay(true));
        assert!(!RuntimeState::Running.shows_overlay(false));
    }
}
