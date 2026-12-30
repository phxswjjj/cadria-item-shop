use cadria_item_shop::recognition::{
    find_collect_resource_icons, find_empty_work_bar_icons, verify_work_bar_at,
};
use std::{env, fs, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() < 3 || args.len() > 4 {
        return Err(
            "Usage: collect_screen_check <top-down.bgra> <width> <height> [--work-bars-first]"
                .into(),
        );
    }
    let pixels = fs::read(&args[0])?;
    let width = args[1].parse()?;
    let height = args[2].parse()?;
    if args.get(3).is_some_and(|arg| arg == "--work-bars-first") {
        let start = Instant::now();
        let marks = find_empty_work_bar_icons(&pixels, width, height);
        println!(
            "work_bars_ms={:.1} hits={}",
            start.elapsed().as_secs_f64() * 1000.0,
            marks.len()
        );
    }
    let start = Instant::now();
    let marks = find_collect_resource_icons(&pixels, width, height);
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
