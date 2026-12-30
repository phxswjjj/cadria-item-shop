use crate::bot_action::BotAction;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing_appender::non_blocking::WorkerGuard;

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

struct DatedLogWriter;

impl Write for DatedLogWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let path = PathBuf::from("logs").join(format!(
            "{}-cadria-item-shop.log",
            utc_date(SystemTime::now())
        ));
        fs::create_dir_all("logs")?;
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(buffer)?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn utc_date(time: SystemTime) -> String {
    let days = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
        / 86_400;
    let shifted_days = days + 719_468;
    let era = if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - 146_096
    } / 146_097;
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_parameter = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_parameter + 2) / 5 + 1;
    let month = month_parameter + if month_parameter < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Initialize daily rolling file logs in the application's `logs` directory.
pub fn initialize() {
    let (writer, guard) = tracing_appender::non_blocking(DatedLogWriter);
    if tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .try_init()
        .is_ok()
    {
        let _ = LOG_GUARD.set(guard);
    }
}

/// Record a bot input operation with its source and parameters.
pub fn record_bot_action(source: &str, action: BotAction) {
    match action {
        BotAction::MouseClick { x, y } => {
            tracing::info!(
                source = source,
                operation = "mouse_click",
                x,
                y,
                "bot input"
            )
        }
        BotAction::MouseMove {
            x,
            y,
            delta_y,
            duration,
        } => tracing::info!(
            source = source,
            operation = "mouse_move",
            x,
            y,
            delta_y,
            duration_ms = duration.as_millis() as u64,
            "bot input"
        ),
        BotAction::KeyPress { virtual_key } => {
            tracing::info!(
                source = source,
                operation = "key_press",
                virtual_key,
                "bot input"
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::utc_date;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn formats_log_date_with_iso_year_month_day_order() {
        assert_eq!(utc_date(UNIX_EPOCH), "1970-01-01");
        assert_eq!(
            utc_date(UNIX_EPOCH + Duration::from_secs(1_767_225_600)),
            "2026-01-01"
        );
    }
}
