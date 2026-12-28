use cadria_item_shop::recognition::{IconKind, IconMatch, find_icons};
use std::hint::black_box;
use std::time::Instant;

const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;

struct Fixture {
    kind: IconKind,
    pixels: &'static [u8],
    width: usize,
    height: usize,
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        kind: IconKind::CollectResourcesExpanded,
        pixels: include_bytes!("../assets/resource-expanded.bgra"),
        width: 61,
        height: 55,
    },
    Fixture {
        kind: IconKind::CollectResourcesClosed,
        pixels: include_bytes!("../assets/resource-closed.bgra"),
        width: 64,
        height: 56,
    },
];

fn scene() -> (Vec<u8>, Vec<IconMatch>) {
    let mut pixels = vec![0; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * WIDTH + x) * 4;
            let noise = (((x * 17) ^ (y * 31) ^ ((x / 13) * (y / 11))) & 31) as u8;
            pixels[i..i + 4].copy_from_slice(&[35 + noise, 46 + noise, 55 + noise, 255]);
        }
    }
    let mut expected = Vec::new();
    for (index, (fixture, width, x, y)) in [
        (&FIXTURES[0], 52, 110, 130),
        (&FIXTURES[1], 68, 400, 260),
        (&FIXTURES[0], 87, 900, 450),
        (&FIXTURES[1], 96, 1400, 720),
    ]
    .into_iter()
    .enumerate()
    {
        let height = (width * fixture.height + fixture.width / 2) / fixture.width;
        for dy in 0..height {
            for dx in 0..width {
                // Bilinear scaling with a small brightness change simulates a resized UI icon.
                let sx = dx as f64 * (fixture.width - 1) as f64 / (width - 1) as f64;
                let sy = dy as f64 * (fixture.height - 1) as f64 / (height - 1) as f64;
                let x0 = sx as usize;
                let y0 = sy as usize;
                let x1 = (x0 + 1).min(fixture.width - 1);
                let y1 = (y0 + 1).min(fixture.height - 1);
                let fx = sx - x0 as f64;
                let fy = sy - y0 as f64;
                let dest = ((y + dy) * WIDTH + x + dx) * 4;
                for c in 0..3 {
                    let p = |px, py| f64::from(fixture.pixels[(py * fixture.width + px) * 4 + c]);
                    let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                    let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                    pixels[dest + c] = (top * (1.0 - fy) + bottom * fy + (index % 2) as f64 * 3.0)
                        .round()
                        .min(255.0) as u8;
                }
                pixels[dest + 3] = 255;
            }
        }
        expected.push(IconMatch {
            kind: fixture.kind,
            x,
            y,
            width,
            height,
        });
    }
    (pixels, expected)
}

fn main() {
    let (pixels, expected) = scene();
    for run in 0..6 {
        let start = Instant::now();
        let found = black_box(find_icons(black_box(&pixels), WIDTH, HEIGHT));
        let elapsed = start.elapsed();
        let mut used = vec![false; found.len()];
        let mut hits = 0;
        for target in &expected {
            if let Some((i, _)) = found.iter().enumerate().find(|(i, mark)| {
                !used[*i]
                    && mark.kind == target.kind
                    && mark.x.abs_diff(target.x) <= 5
                    && mark.y.abs_diff(target.y) <= 5
                    && mark.width.abs_diff(target.width) <= 8
            }) {
                used[i] = true;
                hits += 1;
            }
        }
        println!(
            "run={run} ms={:.2} hits={hits}/{} false_positives={} misses={}",
            elapsed.as_secs_f64() * 1000.0,
            expected.len(),
            found.len() - hits,
            expected.len() - hits
        );
        if run == 0 {
            println!("matches={found:?}");
        }
    }
}
