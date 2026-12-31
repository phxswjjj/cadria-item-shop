use std::time::{Duration, Instant};

const INPUT_IDLE_LIMIT: Duration = Duration::from_secs(10 * 60);
const COOLDOWN: Duration = Duration::from_secs(10 * 60);

/// Brings a matching game window forward after a long period without user input.
#[derive(Debug, Default)]
pub struct TopFocusBot {
    last_run: Option<Instant>,
}

impl TopFocusBot {
    /// Start one focus attempt when the foreground and idle conditions allow it.
    pub fn should_focus_at(
        &mut self,
        foreground_matches: bool,
        input_idle: Duration,
        now: Instant,
    ) -> bool {
        if foreground_matches
            || input_idle <= INPUT_IDLE_LIMIT
            || self
                .last_run
                .is_some_and(|last| now.saturating_duration_since(last) < COOLDOWN)
        {
            return false;
        }
        self.last_run = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::TopFocusBot;
    use std::time::{Duration, Instant};

    #[test]
    fn requires_nonmatching_foreground_and_more_than_ten_idle_minutes() {
        let now = Instant::now();
        let mut bot = TopFocusBot::default();
        assert!(!bot.should_focus_at(true, Duration::from_secs(601), now));
        assert!(!bot.should_focus_at(false, Duration::from_secs(600), now));
        assert!(bot.should_focus_at(false, Duration::from_secs(601), now));
    }

    #[test]
    fn applies_ten_minute_cooldown_after_an_attempt() {
        let now = Instant::now();
        let mut bot = TopFocusBot::default();
        assert!(bot.should_focus_at(false, Duration::from_secs(601), now));
        assert!(!bot.should_focus_at(
            false,
            Duration::from_secs(601),
            now + Duration::from_secs(599)
        ));
        assert!(bot.should_focus_at(
            false,
            Duration::from_secs(601),
            now + Duration::from_secs(600)
        ));
    }
}
