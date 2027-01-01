use super::{IconKind, IconMatch, overlaps, valid_frame};

struct Title {
    kind: IconKind,
    width: usize,
    height: usize,
    pixels: &'static [u8],
    sizes: &'static [usize],
    anchors: &'static [(usize, usize)],
}

const WATCH: Title = Title {
    kind: IconKind::DeceptionWatch,
    width: 82,
    height: 22,
    pixels: include_bytes!("../../assets/deception-watch-title.bgra"),
    sizes: &[49, 58, 66, 74, 82, 92, 105, 120, 139],
    anchors: &[
        (5, 7),
        (31, 15),
        (46, 6),
        (62, 15),
        (13, 7),
        (44, 17),
        (23, 8),
        (57, 6),
    ],
};
const POWER: Title = Title {
    kind: IconKind::SixfoldPower,
    width: 70,
    height: 24,
    pixels: include_bytes!("../../assets/power-title.bgra"),
    sizes: &[42, 50, 56, 63, 70, 78, 89, 102, 119],
    anchors: &[
        (8, 12),
        (12, 18),
        (22, 13),
        (29, 13),
        (43, 11),
        (46, 13),
        (58, 12),
        (65, 13),
    ],
};

fn white(pixel: &[u8]) -> bool {
    pixel[2] > 180 && pixel[1] > 170 && pixel[0] > 155
}

fn six_of_eight([a, b, c, d, e, f, g, h]: [u64; 8]) -> u64 {
    let first_two = (a & b) | (c & d) | ((a | b) & (c | d));
    let last_two = (e & f) | (g & h) | ((e | f) & (g | h));
    let first_three = (a & b & (c | d)) | (c & d & (a | b));
    let last_three = (e & f & (g | h)) | (g & h & (e | f));
    (first_two & e & f & g & h) | (first_three & last_three) | (a & b & c & d & last_two)
}

// One bit per white pixel. Shifted rows let us reject 64 possible title
// positions at once before inspecting individual anchors.
struct WhiteRows {
    words: usize,
    bits: Vec<u64>,
}

impl WhiteRows {
    fn new(pixels: &[u8], width: usize, height: usize) -> Self {
        // Padding permits shifted reads at the right edge of a row.
        let words = width.div_ceil(64) + 3;
        let mut bits = vec![0; words * height];
        for (y, row) in pixels.chunks_exact(width * 4).take(height).enumerate() {
            for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
                if white(pixel) {
                    bits[y * words + x / 64] |= 1 << (x % 64);
                }
            }
        }
        Self { words, bits }
    }

    fn shifted(&self, y: usize, word: usize, offset: usize) -> u64 {
        let i = y * self.words + word + offset / 64;
        let shift = offset % 64;
        if shift == 0 {
            self.bits[i]
        } else {
            (self.bits[i] >> shift) | (self.bits[i + 1] << (64 - shift))
        }
    }
}

fn height(title: &Title, width: usize) -> usize {
    (width * title.height + title.width / 2) / title.width
}

// Sample both letters and their surrounding background before comparing every pixel.
type Point = (usize, usize);

fn probes(title: &Title, w: usize, h: usize) -> (Vec<Point>, Vec<Point>) {
    let mut letters = Vec::new();
    let mut background = Vec::new();
    for row in 0..6 {
        for col in 0..20 {
            let dx = (col * 2 + 1) * w / 40;
            let dy = (row * 2 + 1) * h / 12;
            let sx = dx * title.width / w;
            let sy = dy * title.height / h;
            let p = (sy * title.width + sx) * 4;
            let point = (dx, dy);
            if white(&title.pixels[p..p + 3]) {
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
fn similarity(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    title: &Title,
) -> u32 {
    let mut expected = [0u32; 2];
    let mut actual = 0u32;
    let mut shared = [0u32; 2];
    for py in 0..h {
        for px in 0..w {
            let target = ((y + py) * stride + x + px) * 4;
            let b = white(&pixels[target..target + 3]);
            actual += u32::from(b);
            let positions = [
                (px * title.width / w, py * title.height / h),
                (
                    (px * (title.width - 1) + (w - 1) / 2) / (w - 1),
                    (py * (title.height - 1) + (h - 1) / 2) / (h - 1),
                ),
            ];
            for (i, (sx, sy)) in positions.into_iter().enumerate() {
                let source = (sy * title.width + sx) * 4;
                let a = white(&title.pixels[source..source + 3]);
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
    find_title(pixels, stride, rows, &WATCH)
}

pub(super) fn find_power(pixels: &[u8], stride: usize, rows: usize) -> Vec<IconMatch> {
    find_title(pixels, stride, rows, &POWER)
}

fn find_title(pixels: &[u8], stride: usize, rows: usize, title: &Title) -> Vec<IconMatch> {
    if !valid_frame(pixels, stride, rows) {
        return Vec::new();
    }
    let white_rows = WhiteRows::new(pixels, stride, rows);
    let mut candidates = Vec::new();
    for &w in title.sizes {
        let h = height(title, w);
        if w > stride || h > rows {
            continue;
        }
        let anchors: Vec<_> = title
            .anchors
            .iter()
            .map(|&(sx, sy)| {
                (
                    (sx * (w - 1) + (title.width - 1) / 2) / (title.width - 1),
                    (sy * (h - 1) + (title.height - 1) / 2) / (title.height - 1),
                )
            })
            .collect();
        let (letters, background) = probes(title, w, h);
        for y in 0..=rows - h {
            for word in 0..=(stride - w) / 64 {
                let anchor_bits = std::array::from_fn(|i| {
                    let (dx, dy) = anchors[i];
                    white_rows.shifted(y + dy, word, dx)
                });
                let mut positions = six_of_eight(anchor_bits);
                while positions != 0 {
                    let x = word * 64 + positions.trailing_zeros() as usize;
                    positions &= positions - 1;
                    if x > stride - w {
                        continue;
                    }
                    if !passes_probes(pixels, stride, x, y, &letters, &background) {
                        continue;
                    }
                    let score = similarity(pixels, stride, x, y, w, h, title);
                    if score >= 72 {
                        candidates.push((
                            score,
                            IconMatch {
                                kind: title.kind,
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
    let title = if mark.kind == IconKind::SixfoldPower {
        &POWER
    } else {
        &WATCH
    };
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
            if similarity(pixels, width, x, y, mark.width, mark.height, title) >= 72 {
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
    fn six_anchor_filter_matches_all_combinations() {
        for pattern in 0u32..256 {
            let bits = std::array::from_fn(|i| if pattern & (1 << i) != 0 { u64::MAX } else { 0 });
            assert_eq!(six_of_eight(bits) != 0, pattern.count_ones() >= 6);
        }
    }

    #[test]
    fn shifted_white_rows_preserve_pixel_positions_across_words() {
        let (width, height) = (137usize, 3usize);
        let mut pixels = vec![0; width * height * 4];
        for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if i % 7 == 0 || i % 11 == 0 {
                pixel[..3].fill(255);
            }
        }
        let rows = WhiteRows::new(&pixels, width, height);
        for y in 0..height {
            for offset in [0, 1, 63, 64, 65, 110] {
                for word in 0..width.div_ceil(64) {
                    let bits = rows.shifted(y, word, offset);
                    for bit in 0..64 {
                        let x = word * 64 + bit + offset;
                        let expected = x < width && white(&pixels[(y * width + x) * 4..][..3]);
                        assert_eq!(bits & (1 << bit) != 0, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn recognizes_title_and_rejects_missing_text() {
        let found = find(WATCH.pixels, WATCH.width, WATCH.height);
        assert!(
            found
                .iter()
                .any(|m| m.x == 0 && m.y == 0 && m.width == WATCH.width),
            "{found:?}"
        );
        assert!(verify(WATCH.pixels, WATCH.width, WATCH.height, found[0]));
        assert!(!verify(
            &vec![32; WATCH.width * WATCH.height * 4],
            WATCH.width,
            WATCH.height,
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

    #[test]
    fn recognizes_power_in_reported_game_screen() {
        let frame = include_bytes!("../../tests/fixtures/power-item-screen.bgra");
        let found = find_power(frame, 340, 125);
        assert!(
            found
                .iter()
                .any(|m| m.x.abs_diff(155) <= 3 && m.y.abs_diff(10) <= 3),
            "{found:?}"
        );
        assert!(found.iter().all(|&m| verify(frame, 340, 125, m)));
        assert!(find_power(WATCH.pixels, WATCH.width, WATCH.height).is_empty());
        assert!(find(frame, 340, 125).is_empty());
        assert!(
            find(WATCH.pixels, WATCH.width, WATCH.height)
                .iter()
                .all(|m| m.kind == IconKind::DeceptionWatch)
        );
    }

    #[test]
    fn power_title_survives_resizing_and_disappears() {
        for w in [56, 78, 102] {
            let h = height(&POWER, w);
            let (width, rows) = (170, 70);
            let mut frame = vec![32; width * rows * 4];
            for y in 0..h {
                for x in 0..w {
                    let src = ((y * POWER.height / h) * POWER.width + x * POWER.width / w) * 4;
                    let dest = ((y + 12) * width + x + 19) * 4;
                    frame[dest..dest + 4].copy_from_slice(&POWER.pixels[src..src + 4]);
                }
            }
            let found = find_power(&frame, width, rows);
            assert!(
                found.iter().any(|m| m.x.abs_diff(19) <= 3
                    && m.y.abs_diff(12) <= 3
                    && m.width.abs_diff(w) <= 3),
                "width={w}: {found:?}"
            );
            assert!(verify(&frame, width, rows, found[0]));
            frame.fill(32);
            assert!(!verify(&frame, width, rows, found[0]));
        }
    }
}
