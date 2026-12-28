use cadria_item_shop::recognition::{
    IconKind, IconMatch, find_general_work_bar_icons, find_tool_icons, verify_work_bar_at,
};
use std::hint::black_box;
use std::time::Instant;

const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;

struct Fixture {
    kind: IconKind,
    pixels: &'static [u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    displayed_width: usize,
}

fn main() {
    let fixtures = [
        Fixture {
            kind: IconKind::Tool,
            pixels: include_bytes!("../assets/tool-icon.bgra"),
            width: 123,
            height: 152,
            x: 180,
            y: 805,
            displayed_width: 123,
        },
        Fixture {
            kind: IconKind::Tool,
            pixels: include_bytes!("../assets/general-work-bar-empty-small.bgra"),
            width: 83,
            height: 103,
            x: 580,
            y: 870,
            displayed_width: 83,
        },
        Fixture {
            kind: IconKind::Tool,
            pixels: include_bytes!("../assets/general-work-bar-empty-compact.bgra"),
            width: 73,
            height: 91,
            x: 1050,
            y: 940,
            displayed_width: 69,
        },
        Fixture {
            kind: IconKind::RobotWorkBarEmpty,
            pixels: include_bytes!("../assets/robot-work-bar-empty.bgra"),
            width: 119,
            height: 150,
            x: 1500,
            y: 100,
            displayed_width: 107,
        },
    ];
    let mut frame = vec![0; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * WIDTH + x) * 4;
            let noise = (((x * 17) ^ (y * 31) ^ ((x / 13) * (y / 11))) & 31) as u8;
            frame[i..i + 4].copy_from_slice(&[35 + noise, 46 + noise, 55 + noise, 255]);
        }
    }
    let mut expected = Vec::new();
    for fixture in &fixtures {
        let width = fixture.displayed_width;
        let height = (width * fixture.height + fixture.width / 2) / fixture.width;
        for dy in 0..height {
            for dx in 0..width {
                let sx = dx as f64 * (fixture.width - 1) as f64 / (width - 1) as f64;
                let sy = dy as f64 * (fixture.height - 1) as f64 / (height - 1) as f64;
                let x0 = sx as usize;
                let y0 = sy as usize;
                let x1 = (x0 + 1).min(fixture.width - 1);
                let y1 = (y0 + 1).min(fixture.height - 1);
                let fx = sx - x0 as f64;
                let fy = sy - y0 as f64;
                let dest = ((fixture.y + dy) * WIDTH + fixture.x + dx) * 4;
                for c in 0..3 {
                    let p = |px, py| f64::from(fixture.pixels[(py * fixture.width + px) * 4 + c]);
                    let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                    let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                    frame[dest + c] = (top * (1.0 - fy) + bottom * fy).round() as u8;
                }
                frame[dest + 3] = 255;
            }
        }
        expected.push(IconMatch {
            kind: fixture.kind,
            x: fixture.x,
            y: fixture.y,
            width,
            height,
        });
    }
    if std::env::args().any(|arg| arg == "--verify") {
        let found = find_tool_icons(&frame, WIDTH, HEIGHT);
        for mark in found {
            let width = mark.width + 6;
            let height = mark.height + 6;
            let mut crop = vec![0; width * height * 4];
            for y in 0..height {
                let source = ((mark.y + y - 3) * WIDTH + mark.x - 3) * 4;
                crop[y * width * 4..(y + 1) * width * 4]
                    .copy_from_slice(&frame[source..source + width * 4]);
            }
            let local = IconMatch { x: 3, y: 3, ..mark };
            for blank in [false, true] {
                if blank {
                    crop.fill(32);
                }
                let start = Instant::now();
                let mut accepted = 0;
                for _ in 0..100 {
                    accepted += usize::from(black_box(verify_work_bar_at(
                        black_box(&crop),
                        width,
                        height,
                        local,
                    )));
                }
                println!(
                    "kind={:?} width={} blank={blank} ms_per_check={:.3} accepted={accepted}/100",
                    mark.kind,
                    mark.width,
                    start.elapsed().as_secs_f64() * 10.0
                );
            }
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--roi") {
        let top = HEIGHT * 70 / 100;
        let crop = &frame[top * WIDTH * 4..];
        for run in 0..7 {
            for full in if run % 2 == 0 {
                [true, false]
            } else {
                [false, true]
            } {
                let start = Instant::now();
                let mut found = if full {
                    black_box(find_general_work_bar_icons(
                        black_box(&frame),
                        WIDTH,
                        HEIGHT,
                    ))
                } else {
                    black_box(find_general_work_bar_icons(
                        black_box(crop),
                        WIDTH,
                        HEIGHT - top,
                    ))
                };
                let elapsed = start.elapsed();
                if !full {
                    for mark in &mut found {
                        mark.y += top;
                    }
                }
                let hits = expected
                    .iter()
                    .filter(|target| {
                        target.kind == IconKind::Tool
                            && found.iter().any(|mark| {
                                mark.kind == target.kind
                                    && mark.x.abs_diff(target.x) <= 5
                                    && mark.y.abs_diff(target.y) <= 5
                                    && mark.width.abs_diff(target.width) <= 8
                            })
                    })
                    .count();
                println!(
                    "run={run} full={full} ms={:.2} hits={hits}/3 false_positives={}",
                    elapsed.as_secs_f64() * 1000.0,
                    found.len().saturating_sub(hits)
                );
            }
        }
        return;
    }
    for run in 0..7 {
        let start = Instant::now();
        let found = black_box(find_tool_icons(black_box(&frame), WIDTH, HEIGHT));
        let elapsed = start.elapsed();
        let hits = expected
            .iter()
            .filter(|target| {
                found.iter().any(|mark| {
                    mark.kind == target.kind
                        && mark.x.abs_diff(target.x) <= 5
                        && mark.y.abs_diff(target.y) <= 5
                        && mark.width.abs_diff(target.width) <= 8
                })
            })
            .count();
        println!(
            "run={run} ms={:.2} hits={hits}/{} false_positives={}",
            elapsed.as_secs_f64() * 1000.0,
            expected.len(),
            found.len().saturating_sub(hits)
        );
        if run == 0 {
            println!("matches={found:?}");
        }
    }
}
