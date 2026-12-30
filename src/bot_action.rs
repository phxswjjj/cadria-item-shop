use crate::recognition::IconMatch;
use std::time::Duration;

/// A mouse or keyboard operation requested by a flow bot.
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

pub(crate) fn click_center(mark: IconMatch) -> BotAction {
    BotAction::MouseClick {
        x: mark.x + mark.width / 2,
        y: mark.y + mark.height / 2,
    }
}
