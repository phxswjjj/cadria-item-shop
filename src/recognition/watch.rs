use super::{IconKind, IconMatch, overlaps, valid_frame};

const WIDTH: usize = 82;
const HEIGHT: usize = 22;
const TITLE: &[u8; WIDTH * HEIGHT * 4] = include_bytes!("../../assets/deception-watch-title.bgra");
const SIZES: [usize; 9] = [49, 58, 66, 74, 82, 92, 105, 120, 139];
const ANCHORS: [(usize, usize); 8] = [
    (5, 7),
    (31, 15),
    (46, 6),
    (62, 15),
    (13, 7),
    (44, 17),
    (23, 8),
    (57, 6),
];

fn white(pixel: &[u8]) -> bool {
    pixel[2] > 180 && pixel[1] > 170 && pixel[0] > 155
}

fn height(width: usize) -> usize {
    (width * HEIGHT + WIDTH / 2) / WIDTH
}

// Sample both letters and their surrounding background before comparing every pixel.
type Point = (usize, usize);

fn probes(w: usize, h: usize) -> (Vec<Point>, Vec<Point>) {
    let mut letters = Vec::new();
    let mut background = Vec::new();
    for row in 0..6 {
        for col in 0..20 {
            let sx = (col * 2 + 1) * (WIDTH - 1) / 40;
            let sy = (row * 2 + 1) * (HEIGHT - 1) / 12;
            let p = (sy * WIDTH + sx) * 4;
            let point = (sx * (w - 1) / (WIDTH - 1), sy * (h - 1) / (HEIGHT - 1));
            if white(&TITLE[p..p + 3]) {
                letters.push(point);
            } else {
                background.push(point);
            }
        }
    }
    (letters, background)
}

fn passes_probes(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    letters: &[Point],
    background: &[Point],
) -> bool {
    let is_white = |&(dx, dy): &Point| {
        let p = ((y + dy) * stride + x + dx) * 4;
        white(&pixels[p..p + 3])
    };
    background.iter().filter(|p| is_white(p)).count() * 5 <= background.len()
        && letters.iter().filter(|p| is_white(p)).count() * 5 >= letters.len() * 3
}

// Compare the text shape at the displayed scale. The resource counts and
// item level beside the title can change independently.
fn similarity(pixels: &[u8], stride: usize, x: usize, y: usize, w: usize, h: usize) -> u32 {
    let mut expected = [0u32; 2];
    let mut actual = 0u32;
    let mut shared = [0u32; 2];
    for py in 0..h {
        for px in 0..w {
            let target = ((y + py) * stride + x + px) * 4;
            let b = white(&pixels[target..target + 3]);
            actual += u32::from(b);
            let positions = [
                (px * WIDTH / w, py * HEIGHT / h),
                (
                    (px * (WIDTH - 1) + (w - 1) / 2) / (w - 1),
                    (py * (HEIGHT - 1) + (h - 1) / 2) / (h - 1),
                ),
            ];
            for (i, (sx, sy)) in positions.into_iter().enumerate() {
                let source = (sy * WIDTH + sx) * 4;
                let a = white(&TITLE[source..source + 3]);
                expected[i] += u32::from(a);
                shared[i] += u32::from(a && b);
            }
        }
    }
    (0..2)
        .map(|i| 200 * shared[i] / (expected[i] + actual).max(1))
        .max()
        .unwrap_or(0)
}

pub(super) fn find(pixels: &[u8], stride: usize, rows: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, stride, rows) {
        return Vec::new();
    }
    let mut candidates = Vec::new();
    for w in SIZES {
        let h = height(w);
        if w > stride || h > rows {
            continue;
        }
        let anchors: Vec<_> = ANCHORS
            .iter()
            .map(|&(sx, sy)| {
                (
                    (sx * (w - 1) + (WIDTH - 1) / 2) / (WIDTH - 1),
                    (sy * (h - 1) + (HEIGHT - 1) / 2) / (HEIGHT - 1),
                )
            })
            .collect();
        let (letters, background) = probes(w, h);
        for y in 0..=rows - h {
            for x in 0..=stride - w {
                let mut hits = 0;
                for (i, &(dx, dy)) in anchors.iter().enumerate() {
                    let p = ((y + dy) * stride + x + dx) * 4;
                    hits += usize::from(white(&pixels[p..p + 3]));
                    if hits + anchors.len() - i - 1 < 6 {
                        break;
                    }
                }
                if hits < 6 || !passes_probes(pixels, stride, x, y, &letters, &background) {
                    continue;
                }
                let score = similarity(pixels, stride, x, y, w, h);
                if score >= 72 {
                    candidates.push((
                        score,
                        IconMatch {
                            kind: IconKind::DeceptionWatch,
                            x,
                            y,
                            width: w,
                            height: h,
                        },
                    ));
                }
            }
        }
    }
    candidates.sort_unstable_by_key(|(score, _)| std::cmp::Reverse(*score));
    let mut found = Vec::new();
    for (_, mark) in candidates {
        if !found.iter().any(|&other| overlaps(other, mark)) {
            found.push(mark);
            if found.len() == 32 {
                break;
            }
        }
    }
    found
}

pub(super) fn verify(pixels: &[u8], width: usize, height: usize, mark: IconMatch) -> bool {
    if !valid_frame(pixels, width, height)
        || mark.width < 2
        || mark.height < 2
        || mark.x.checked_add(mark.width).is_none_or(|v| v > width)
        || mark.y.checked_add(mark.height).is_none_or(|v| v > height)
    {
        return false;
    }
    for y in mark.y.saturating_sub(2)..=mark.y.saturating_add(2).min(height - mark.height) {
        for x in mark.x.saturating_sub(2)..=mark.x.saturating_add(2).min(width - mark.width) {
            if similarity(pixels, width, x, y, mark.width, mark.height) >= 72 {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_title_and_rejects_missing_text() {
        let found = find(TITLE, WIDTH, HEIGHT);
        assert!(
            found
                .iter()
                .any(|m| m.x == 0 && m.y == 0 && m.width == WIDTH),
            "{found:?}"
        );
        assert!(verify(TITLE, WIDTH, HEIGHT, found[0]));
        assert!(!verify(
            &vec![32; WIDTH * HEIGHT * 4],
            WIDTH,
            HEIGHT,
            found[0]
        ));
    }

    #[test]
    fn recognizes_watch_in_reported_game_screen() {
        let frame = include_bytes!("../../tests/fixtures/deception-watch-screen.bgra");
        let found = find(frame, 90, 32);
        assert!(!found.is_empty(), "{found:?}");
        assert!(verify(frame, 90, 32, found[0]));
    }
}
