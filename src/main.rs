use std::process::ExitCode;

#[cfg(windows)]
mod windows;

const DEFAULT_WINDOW_TITLE: &str = "Cadria Item Shop";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut title = String::from(DEFAULT_WINDOW_TITLE);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--title" => match args.next() {
                Some(value) if !value.trim().is_empty() => title = value,
                _ => {
                    eprintln!("--title requires a nonempty window title substring");
                    return ExitCode::FAILURE;
                }
            },
            "--help" | "-h" => {
                println!("Usage: cadria-item-shop [--title <window title substring>]");
                println!(
                    "F12 exits. Caps Lock pauses the overlay. Default title: {DEFAULT_WINDOW_TITLE}"
                );
                return ExitCode::SUCCESS;
            }
            _ => {
                eprintln!("Unknown argument: {arg}");
                return ExitCode::FAILURE;
            }
        }
    }

    #[cfg(windows)]
    {
        match windows::run(&title) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = title;
        eprintln!("The overlay requires Windows.");
        ExitCode::FAILURE
    }
}
