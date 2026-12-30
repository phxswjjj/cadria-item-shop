use cadria_item_shop::recognition::{IconKind, find_work_bar_icons, verify_work_bar_at};

fn main() {
    let templates = [
        (
            123,
            152,
            include_bytes!("../assets/tool-icon.bgra").as_slice(),
        ),
        (
            83,
            103,
            include_bytes!("../assets/general-work-bar-empty-small.bgra").as_slice(),
        ),
        (
            73,
            91,
            include_bytes!("../assets/general-work-bar-empty-compact.bgra").as_slice(),
        ),
    ];
    let mut failed = 0;
    let mut total = 0;
    for (tw, th, template) in templates {
        for size in [
            44, 50, 55, 60, 66, 69, 70, 73, 75, 80, 83, 90, 95, 100, 110, 119, 123, 130, 145,
        ] {
            for linear in [false, true] {
                total += 1;
                let h = (size * th + tw / 2) / tw;
                let (width, height) = (320, 270);
                let (left, top) = (21 + size % 4, 25 + size % 4);
                let mut frame = vec![48; width * height * 4];
                for y in 0..h {
                    for x in 0..size {
                        let dest = ((top + y) * width + left + x) * 4;
                        if linear {
                            let sx = x as f64 * (tw - 1) as f64 / (size - 1) as f64;
                            let sy = y as f64 * (th - 1) as f64 / (h - 1) as f64;
                            let x0 = sx as usize;
                            let y0 = sy as usize;
                            let x1 = (x0 + 1).min(tw - 1);
                            let y1 = (y0 + 1).min(th - 1);
                            let fx = sx - x0 as f64;
                            let fy = sy - y0 as f64;
                            for c in 0..3 {
                                let p = |xx, yy| f64::from(template[(yy * tw + xx) * 4 + c]);
                                let a = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                                let b = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                                frame[dest + c] = (a * (1.0 - fy) + b * fy).round() as u8;
                            }
                        } else {
                            let source = ((y * th / h) * tw + x * tw / size) * 4;
                            frame[dest..dest + 4].copy_from_slice(&template[source..source + 4]);
                        }
                    }
                }
                let found = find_work_bar_icons(&frame, width, height);
                let detected = found.iter().any(|m| {
                    m.kind == IconKind::WorkBarEmpty
                        && m.x.abs_diff(left) <= 6
                        && m.y.abs_diff(top) <= 6
                        && m.width.abs_diff(size) <= size / 8
                });
                let verified = found.iter().any(|mark| {
                    mark.kind == IconKind::WorkBarEmpty
                        && verify_work_bar_at(&frame, width, height, *mark)
                });
                if !detected || !verified {
                    failed += 1;
                    println!(
                        "template={tw} size={size} linear={linear} detected={detected} verified={verified} found={found:?}"
                    );
                }
            }
        }
    }
    println!("failed={failed}/{total}");
}
