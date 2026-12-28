use cadria_item_shop::recognition::{
    IconKind, find_collect_resource_icons, find_completed_general_work_bar_icons,
    find_general_work_bar_icons,
};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let (width, height) = (1920, 1080);
    let mut frame = vec![0; width * height * 4];
    let light = std::env::args().any(|arg| arg == "--light");
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;
            let noise = (((x * 17) ^ (y * 31) ^ ((x / 13) * (y / 11))) & 31) as u8;
            let color = if light {
                [155 + noise, 178 + noise, 201 + noise, 255]
            } else {
                [35 + noise, 46 + noise, 55 + noise, 255]
            };
            frame[i..i + 4].copy_from_slice(&color);
        }
    }
    for (pixels, w, h, left, top) in [
        (
            include_bytes!("../assets/general-work-bar-complete.bgra").as_slice(),
            82,
            30,
            500,
            950,
        ),
        (
            include_bytes!("../assets/collect-resource-action.bgra").as_slice(),
            110,
            99,
            1300,
            450,
        ),
    ] {
        for y in 0..h {
            let dest = ((top + y) * width + left) * 4;
            frame[dest..dest + w * 4].copy_from_slice(&pixels[y * w * 4..(y + 1) * w * 4]);
        }
    }
    let top = height * 70 / 100;
    for full in [true, false] {
        let start = Instant::now();
        let marks = if full {
            black_box(find_completed_general_work_bar_icons(&frame, width, height))
        } else {
            black_box(find_completed_general_work_bar_icons(
                &frame[top * width * 4..],
                width,
                height - top,
            ))
        };
        println!(
            "completion_full={full} ms={:.2} hits={}",
            start.elapsed().as_secs_f64() * 1000.0,
            marks.len()
        );
    }
    for _ in 0..3 {
        let start = Instant::now();
        let general = black_box(find_general_work_bar_icons(
            &frame[top * width * 4..],
            width,
            height - top,
        ));
        let general_ms = start.elapsed().as_secs_f64() * 1000.0;
        let start = Instant::now();
        let collect = black_box(find_collect_resource_icons(&frame, width, height));
        println!(
            "general_ms={general_ms:.2} complete={} collect_ms={:.2} collect={}",
            general
                .iter()
                .filter(|m| m.kind == IconKind::GeneralWorkBarComplete)
                .count(),
            start.elapsed().as_secs_f64() * 1000.0,
            collect.len()
        );
    }
}
