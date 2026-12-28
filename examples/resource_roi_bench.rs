use cadria_item_shop::recognition::{
    IconKind, IconMatch, classify_resource_at, find_resource_icons,
};
use std::hint::black_box;
use std::time::Instant;

const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;
const LEFT: usize = 1248;
const REGION_WIDTH: usize = WIDTH - LEFT;
const REGION_HEIGHT: usize = 378;

struct Fixture {
    kind: IconKind,
    pixels: &'static [u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
}

fn main() {
    let mut frame = vec![0; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * WIDTH + x) * 4;
            let noise = (((x * 17) ^ (y * 31)) & 31) as u8;
            frame[i..i + 4].copy_from_slice(&[35 + noise, 46 + noise, 55 + noise, 255]);
        }
    }
    let icons = [
        Fixture {
            kind: IconKind::CollectResourcesExpanded,
            pixels: include_bytes!("../assets/resource-expanded.bgra"),
            width: 61,
            height: 55,
            x: 1600,
            y: 90,
        },
        Fixture {
            kind: IconKind::CollectResourcesClosed,
            pixels: include_bytes!("../assets/resource-closed.bgra"),
            width: 64,
            height: 56,
            x: 1800,
            y: 250,
        },
    ];
    for icon in &icons {
        for y in 0..icon.height {
            let dest = ((icon.y + y) * WIDTH + icon.x) * 4;
            let src = y * icon.width * 4;
            frame[dest..dest + icon.width * 4]
                .copy_from_slice(&icon.pixels[src..src + icon.width * 4]);
        }
    }
    let mut region = Vec::with_capacity(REGION_WIDTH * REGION_HEIGHT * 4);
    for y in 0..REGION_HEIGHT {
        let start = (y * WIDTH + LEFT) * 4;
        region.extend_from_slice(&frame[start..start + REGION_WIDTH * 4]);
    }
    for run in 0..7 {
        for full in if run % 2 == 0 {
            [true, false]
        } else {
            [false, true]
        } {
            let start = Instant::now();
            let found: Vec<IconMatch> = if full {
                black_box(find_resource_icons(black_box(&frame), WIDTH, HEIGHT))
            } else {
                black_box(find_resource_icons(
                    black_box(&region),
                    REGION_WIDTH,
                    REGION_HEIGHT,
                ))
            };
            let elapsed = start.elapsed();
            let hits = icons
                .iter()
                .filter(|icon| {
                    found.iter().any(|m| {
                        m.kind == icon.kind
                            && (m.x + if full { 0 } else { LEFT }).abs_diff(icon.x) <= 4
                            && m.y.abs_diff(icon.y) <= 4
                    })
                })
                .count();
            println!(
                "run={run} full={full} ms={:.2} hits={hits}/{} false_positives={}",
                elapsed.as_secs_f64() * 1000.0,
                icons.len(),
                found.len().saturating_sub(hits)
            );
        }
    }

    const PATCH: usize = 100;
    let patches: Vec<Vec<u8>> = icons
        .iter()
        .map(|icon| {
            let mut patch = [35, 46, 55, 255].repeat(PATCH * PATCH);
            let left = PATCH / 2 - icon.width / 2;
            let top = PATCH / 2 - icon.height / 2;
            for y in 0..icon.height {
                let dest = ((top + y) * PATCH + left) * 4;
                let src = y * icon.width * 4;
                patch[dest..dest + icon.width * 4]
                    .copy_from_slice(&icon.pixels[src..src + icon.width * 4]);
            }
            patch
        })
        .collect();
    for run in 0..7 {
        let mut previous = IconMatch {
            kind: icons[0].kind,
            x: PATCH / 2 - icons[0].width / 2,
            y: PATCH / 2 - icons[0].height / 2,
            width: icons[0].width,
            height: icons[0].height,
        };
        let start = Instant::now();
        let mut correct = 0;
        for step in 0..1000 {
            let index = (step + 1) % 2;
            if let Some(found) =
                classify_resource_at(black_box(&patches[index]), PATCH, PATCH, previous)
            {
                correct += usize::from(found.kind == icons[index].kind);
                previous = found;
            }
        }
        println!(
            "switch_run={run} us_per_switch={:.2} correct={correct}/1000",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}
