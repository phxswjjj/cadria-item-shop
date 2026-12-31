use crate::bot_action::BotAction;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::OnceLock;
#[cfg(not(windows))]
use std::time::{SystemTime, UNIX_EPOCH};
use tracing_appender::non_blocking::WorkerGuard;

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

struct DatedLogWriter;

struct LocalTimer;

impl tracing_subscriber::fmt::time::FormatTime for LocalTimer {
    fn format_time(&self, writer: &mut tracing_subscriber::fmt::format::Writer<'_>) -> fmt::Result {
        #[cfg(windows)]
        {
            let local_time = windows_local_time();
            std::fmt::Write::write_fmt(
                writer,
                format_args!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
                    local_time.year,
                    local_time.month,
                    local_time.day,
                    local_time.hour,
                    local_time.minute,
                    local_time.second,
                    local_time.milliseconds
                ),
            )
        }
        #[cfg(not(windows))]
        {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            let seconds = now.as_secs() % 86_400;
            std::fmt::Write::write_fmt(
                writer,
                format_args!(
                    "{} {:02}:{:02}:{:02}.{:03} UTC",
                    utc_date(SystemTime::now()),
                    seconds / 3_600,
                    (seconds / 60) % 60,
                    seconds % 60,
                    now.subsec_millis()
                ),
            )
        }
    }
}

impl Write for DatedLogWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let path = PathBuf::from("logs").join(format!("{}-cadria-item-shop.log", local_date()));
        fs::create_dir_all("logs")?;
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(buffer)?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(windows)]
#[repr(C)]
struct WindowsSystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(time: *mut WindowsSystemTime);
}

#[cfg(windows)]
fn local_date() -> String {
    let local_time = windows_local_time();
    format!(
        "{:04}-{:02}-{:02}",
        local_time.year, local_time.month, local_time.day
    )
}

#[cfg(windows)]
fn windows_local_time() -> WindowsSystemTime {
    let mut local_time = WindowsSystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut local_time) };
    local_time
}

#[cfg(not(windows))]
fn local_date() -> String {
    utc_date(SystemTime::now())
}

#[cfg(not(windows))]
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
    let day = day_of_era - (153 * month_parameter + 2) / 5 + 1;
    let month = month_parameter + if month_parameter < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Initialize daily rolling file logs in the application's `logs` directory.
pub fn initialize() {
    let (writer, guard) = tracing_appender::non_blocking(DatedLogWriter);
    if tracing_subscriber::fmt()
        .with_writer(writer)
        .with_timer(LocalTimer)
        .with_ansi(false)
        .try_init()
        .is_ok()
    {
        let _ = LOG_GUARD.set(guard);
    }
}

/// Record a bot input operation with its source and parameters.
pub fn record_bot_action(source: &str, target: Option<&str>, action: BotAction) {
    match action {
        BotAction::MouseClick { x, y } => {
            tracing::info!(
                source = source,
                operation = "mouse_click",
                purpose = "click_detected_marker",
                target = target.unwrap_or("unknown"),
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
            purpose = "move_screen_to_reveal_marker",
            target = target.unwrap_or("unknown"),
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
                purpose = "press_virtual_key",
                virtual_key,
                "bot input"
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::local_date;

    #[test]
    fn formats_local_log_date_with_iso_year_month_day_order() {
        let date = local_date();
        assert_eq!(date.len(), 10);
        assert_eq!(&date[4..5], "-");
        assert_eq!(&date[7..8], "-");
    }
}
