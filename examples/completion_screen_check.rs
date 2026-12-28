use cadria_item_shop::recognition::{find_completed_general_work_bar_icons, verify_work_bar_at};
use std::{env, fs, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("Usage: completion_screen_check <top-down.bgra> <width> <height>".into());
    }
    let pixels = fs::read(&args[0])?;
    let width = args[1].parse()?;
    let height = args[2].parse()?;
    let start = Instant::now();
    let marks = find_completed_general_work_bar_icons(&pixels, width, height);
    println!(
        "search_ms={:.1} marks={marks:?}",
        start.elapsed().as_secs_f64() * 1000.0
    );
    for mark in marks {
        println!(
            "verified={}",
            verify_work_bar_at(&pixels, width, height, mark)
        );
    }
    Ok(())
}
