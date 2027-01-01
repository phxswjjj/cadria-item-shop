use super::{IconKind, IconMatch, valid_frame};

pub(super) struct Badge {
    pub(super) kind: IconKind,
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) pixels: &'static [u8],
    pub(super) sizes: &'static [usize],
}

const COMPLETE: Badge = Badge {
    kind: IconKind::WorkBarComplete,
    width: 82,
    height: 30,
    pixels: include_bytes!("../../assets/general-work-bar-complete.bgra"),
    sizes: &[49, 58, 68, 76, 82, 91, 103, 123, 148],
};
const COLLECT: Badge = Badge {
    kind: IconKind::CollectResourceAction,
    width: 110,
    height: 99,
    pixels: include_bytes!("../../assets/collect-resource-action.bgra"),
    sizes: &[66, 78, 92, 102, 110, 122, 138, 150, 165, 182, 198],
};
const FACTION: Badge = Badge {
    kind: IconKind::Faction,
    width: 135,
    height: 115,
    pixels: include_bytes!("../../assets/faction.bgra"),
    sizes: &[81, 95, 108, 121, 135, 150, 169, 189, 216, 243],
};
const GENERAL_MANUFACTURE: Badge = Badge {
    kind: IconKind::GeneralManufacture,
    width: 157,
    height: 133,
    pixels: include_bytes!("../../assets/general-manufacture.bgra"),
    sizes: &[94, 110, 126, 141, 157, 176, 196, 220, 251, 283],
};
const BACK: Badge = Badge {
    kind: IconKind::Back,
    width: 108,
    height: 106,
    pixels: include_bytes!("../../assets/back.bgra"),
    sizes: &[65, 78, 90, 99, 108, 120, 135, 151, 173, 194],
};
const CLOSE: Badge = Badge {
    kind: IconKind::Close,
    width: 104,
    height: 106,
    pixels: include_bytes!("../../assets/close.bgra"),
    sizes: &[62, 73, 83, 94, 104, 116, 130, 146, 166, 187],
};
const RECONNECT: Badge = Badge {
    kind: IconKind::Reconnect,
    width: 195,
    height: 89,
    pixels: include_bytes!("../../assets/reconnect.bgra"),
    sizes: &[117, 137, 156, 176, 195, 218, 244, 273, 312],
};
const MANUFACTURE: Badge = Badge {
    kind: IconKind::Manufacture,
    width: 158,
    height: 57,
    pixels: include_bytes!("../../assets/manufacture.bgra"),
    sizes: &[95, 111, 126, 142, 158, 176, 198, 221, 253, 285],
};
const WAR_HEADING: Badge = Badge {
    kind: IconKind::WarManufacture,
    width: 100,
    height: 49,
    pixels: include_bytes!("../../assets/war-heading.bgra"),
    sizes: &[60, 72, 82, 92, 100, 112, 125, 142, 160],
};
const WAR_HEADING_ALT: Badge = Badge {
    kind: IconKind::WarManufacture,
    width: 100,
    height: 49,
    pixels: include_bytes!("../../assets/war-heading-alt.bgra"),
    sizes: &[60, 72, 82, 92, 100, 112, 125, 142, 160],
};
const WAR: Badge = Badge {
    kind: IconKind::War,
    width: 189,
    height: 135,
    pixels: include_bytes!("../../assets/war.bgra"),
    sizes: &[113, 132, 151, 170, 189, 212, 236, 265, 302, 340],
};
const WAR_MANUFACTURE: Badge = Badge {
    kind: IconKind::WarManufacture,
    width: 144,
    height: 54,
    pixels: include_bytes!("../../assets/war-manufacture.bgra"),
    sizes: &[86, 101, 115, 130, 144, 161, 180, 202, 230, 260],
};
const WAR_SUBMIT: Badge = Badge {
    kind: IconKind::WarSubmit,
    width: 144,
    height: 54,
    pixels: include_bytes!("../../assets/war-submit.bgra"),
    sizes: &[86, 101, 115, 130, 144, 161, 180, 202, 230, 260],
};
const SUBMIT: Badge = Badge {
    kind: IconKind::Submit,
    width: 161,
    height: 62,
    pixels: include_bytes!("../../assets/submit.bgra"),
    sizes: &[97, 113, 129, 145, 161, 180, 202, 228, 260],
};
const SHOP_ORDERS: Badge = Badge {
    kind: IconKind::ShopOrders,
    width: 157,
    height: 48,
    pixels: include_bytes!("../../assets/shop-orders.bgra"),
    sizes: &[94, 110, 126, 142, 157, 176, 196, 224, 251, 283],
};
const GO_TOWN: Badge = Badge {
    kind: IconKind::GoTown,
    width: 112,
    height: 121,
    pixels: include_bytes!("../../assets/go-town.bgra"),
    sizes: &[67, 79, 90, 101, 112, 125, 140, 157, 179, 202],
};
const MANUFACTURE_EXECUTE: Badge = Badge {
    kind: IconKind::ManufactureExecute,
    width: 156,
    height: 68,
    pixels: include_bytes!("../../assets/manufacture-execute.bgra"),
    sizes: &[94, 110, 125, 140, 156, 174, 195, 218, 250],
};
const MANUFACTURE_DIAMOND: Badge = Badge {
    kind: IconKind::ManufactureDiamond,
    width: 156,
    height: 76,
    pixels: include_bytes!("../../assets/manufacture-diamond.bgra"),
    sizes: &[94, 110, 125, 140, 156, 174, 195, 218, 250],
};
const LEAVE: Badge = Badge {
    kind: IconKind::Leave,
    width: 191,
    height: 75,
    pixels: include_bytes!("../../assets/leave.bgra"),
    sizes: &[115, 134, 153, 172, 191, 213, 239, 267, 305],
};

impl Badge {
    fn height(&self, width: usize) -> usize {
        (width * self.height + self.width / 2) / self.width
    }

    fn mark(&self, x: usize, y: usize, width: usize) -> IconMatch {
        IconMatch {
            kind: self.kind,
            x,
            y,
            width,
            height: self.height(width),
        }
    }
}

pub(super) struct Probe {
    x: usize,
    y: usize,
    linear: [u8; 3],
    nearest: [u8; 3],
}

// Prepare scaled samples once per size, outside the screen search.
pub(super) fn probes(
    badge: &Badge,
    width: usize,
    height: usize,
    columns: usize,
    rows: usize,
) -> Vec<Probe> {
    let mut result = Vec::with_capacity(columns * rows);
    let spread = if badge.kind == IconKind::ManufactureExecute {
        0.98
    } else if badge.kind == IconKind::WorkBarEmpty {
        0.96
    } else {
        0.8
    };
    let margin = (1.0 - spread) / 2.0;
    for row in 0..rows {
        let y = ((row * 2 + 1) as f64 / (rows * 2) as f64 * spread + margin) * (height - 1) as f64;
        let y = y.round() as usize;
        let sy = y as f64 * (badge.height - 1) as f64 / (height - 1) as f64;
        let y0 = sy as usize;
        let y1 = (y0 + 1).min(badge.height - 1);
        let fy = sy - y0 as f64;
        for col in 0..columns {
            let x = ((col * 2 + 1) as f64 / (columns * 2) as f64 * spread + margin)
                * (width - 1) as f64;
            let x = x.round() as usize;
            let sx = x as f64 * (badge.width - 1) as f64 / (width - 1) as f64;
            let x0 = sx as usize;
            let x1 = (x0 + 1).min(badge.width - 1);
            let fx = sx - x0 as f64;
            let mut linear = [0; 3];
            let mut nearest = [0; 3];
            for c in 0..3 {
                let p = |xx, yy| f64::from(badge.pixels[(yy * badge.width + xx) * 4 + c]);
                let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                linear[c] = (top * (1.0 - fy) + bottom * fy).round() as u8;
                nearest[c] = badge.pixels
                    [((y * badge.height / height) * badge.width + x * badge.width / width) * 4 + c];
            }
            result.push(Probe {
                x,
                y,
                linear,
                nearest,
            });
        }
    }
    result
}

pub(super) fn score(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    probes: &[Probe],
    limit: u32,
) -> u32 {
    let mut linear = 0u32;
    let mut nearest = 0u32;
    let count = (probes.len() * 3) as u32;
    for probe in probes {
        let i = ((y + probe.y) * stride + x + probe.x) * 4;
        for c in 0..3 {
            linear += u32::from(pixels[i + c].abs_diff(probe.linear[c]));
            nearest += u32::from(pixels[i + c].abs_diff(probe.nearest[c]));
        }
        if linear > limit * count && nearest > limit * count {
            return u32::MAX;
        }
    }
    linear.min(nearest) / count
}

// The button background is shared by other actions. Check the central text
// separately so a gold button with another label does not pass on color alone.
fn manufacture_text_probes(width: usize, height: usize) -> Vec<Probe> {
    probes(&MANUFACTURE, width, height, 40, 16)
        .into_iter()
        .filter(|p| {
            (30..=70).contains(&(p.x * 100 / width)) && (15..=85).contains(&(p.y * 100 / height))
        })
        .collect()
}

// Check the keyboard hint to distinguish the execution button.
fn execution_hint_probes(width: usize, height: usize) -> Vec<Probe> {
    probes(&MANUFACTURE_EXECUTE, width, height, 40, 20)
        .into_iter()
        .filter(|p| p.x * 100 / width >= 80 && p.y * 100 / height <= 40)
        .collect()
}

fn diamond_text_probes(width: usize, height: usize) -> Vec<Probe> {
    probes(&MANUFACTURE_DIAMOND, width, height, 40, 20)
        .into_iter()
        .filter(|p| {
            (48..=88).contains(&(p.x * 100 / width)) && (20..=80).contains(&(p.y * 100 / height))
        })
        .collect()
}

// The blue gem distinguishes this button from other gold manufacture buttons.
fn has_diamond(pixels: &[u8], stride: usize, x: usize, y: usize, w: usize, h: usize) -> bool {
    let mut blue = 0usize;
    let mut total = 0usize;
    for dy in h * 15 / 100..h * 80 / 100 {
        for dx in w * 10 / 100..w * 45 / 100 {
            let p = ((y + dy) * stride + x + dx) * 4;
            let (b, g, r) = (pixels[p], pixels[p + 1], pixels[p + 2]);
            blue += usize::from(b > r.saturating_add(20) && b > 130 && b.saturating_add(15) >= g);
            total += 1;
        }
    }
    total > 0 && blue * 5 >= total
}

// Red dialog buttons share a background. Compare the white glyphs separately.
fn is_label_white(pixel: &[u8]) -> bool {
    let (b, g, r) = (pixel[0], pixel[1], pixel[2]);
    r > 190 && g > 170 && b > 150 && r.max(g).max(b) - r.min(g).min(b) < 70
}

fn close_cross_similarity(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
) -> u32 {
    let cross = |p: &[u8]| {
        p[2] > 210 && p[1] > 45 && p[1] < 175 && p[0] < 75 && p[2] > p[1].saturating_add(60)
    };
    let (mut expected, mut actual, mut shared) = (0u32, 0u32, 0u32);
    for dy in h * 20 / 100..h * 80 / 100 {
        for dx in w * 20 / 100..w * 80 / 100 {
            let src = ((dy * CLOSE.height / h) * CLOSE.width + dx * CLOSE.width / w) * 4;
            let dst = ((y + dy) * stride + x + dx) * 4;
            let a = cross(&CLOSE.pixels[src..src + 3]);
            let b = cross(&pixels[dst..dst + 3]);
            expected += u32::from(a);
            actual += u32::from(b);
            shared += u32::from(a && b);
        }
    }
    200 * shared / (expected + actual).max(1)
}

fn label_glyph_similarity(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    badge: &Badge,
) -> u32 {
    let mut expected = [0u32; 2];
    let mut actual = 0u32;
    let mut shared = [0u32; 2];
    let (left, top, right, bottom) = match badge.kind {
        IconKind::Leave => (58, 18, 134, 65),
        IconKind::War => (25, 48, 165, 115),
        IconKind::Submit => (35, 10, 126, 52),
        _ => (55, 20, 140, 70),
    };
    for py in top * h / badge.height..bottom * h / badge.height {
        for px in left * w / badge.width..right * w / badge.width {
            let target = ((y + py) * stride + x + px) * 4;
            let b = is_label_white(&pixels[target..target + 3]);
            actual += u32::from(b);
            let positions = [
                (px * badge.width / w, py * badge.height / h),
                (
                    (px * (badge.width - 1) + (w - 1) / 2) / (w - 1),
                    (py * (badge.height - 1) + (h - 1) / 2) / (h - 1),
                ),
            ];
            for (i, (sx, sy)) in positions.into_iter().enumerate() {
                let source = (sy * badge.width + sx) * 4;
                let a = is_label_white(&badge.pixels[source..source + 3]);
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

// The quantity after 提交 changes. Compare only the two characters, allowing
// their position to shift as the suffix changes width.
fn submit_glyph_similarity(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
) -> u32 {
    let mut best = 0;
    for shift in std::iter::once(0).chain((-20i32..=20).step_by(2).filter(|&s| s != 0)) {
        let (mut expected, mut actual, mut shared) = (0u32, 0u32, 0u32);
        for sy in 12..43 {
            for sx in 32..81 {
                let tx = ((sx as i32 + shift) * w as i32 / WAR_SUBMIT.width as i32) as usize;
                let ty = sy * h / WAR_SUBMIT.height;
                if tx >= w || ty >= h {
                    continue;
                }
                let source = (sy * WAR_SUBMIT.width + sx) * 4;
                let dest = ((y + ty) * stride + x + tx) * 4;
                let a = is_label_white(&WAR_SUBMIT.pixels[source..source + 3]);
                let b = is_label_white(&pixels[dest..dest + 3]);
                expected += u32::from(a);
                actual += u32::from(b);
                shared += u32::from(a && b);
            }
        }
        best = best.max(200 * shared / (expected + actual).max(1));
        if best >= 95 {
            break;
        }
    }
    best
}

// Reject most screen positions using a few widely spaced samples.
fn contrast_pair(probes: &[Probe]) -> (usize, usize, u16) {
    let mut best = (0, 0, 0);
    for (a, first) in probes.iter().enumerate() {
        for (b, second) in probes.iter().enumerate().skip(a + 1) {
            let contrast = (0..3)
                .map(|c| u16::from(first.linear[c].abs_diff(second.linear[c])))
                .sum();
            if contrast > best.2 {
                best = (a, b, contrast);
            }
        }
    }
    best
}

fn may_match(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    probes: &[Probe],
    pair: (usize, usize, u16),
) -> bool {
    let a = &probes[pair.0];
    let b = &probes[pair.1];
    let ia = ((y + a.y) * stride + x + a.x) * 4;
    let ib = ((y + b.y) * stride + x + b.x) * 4;
    let contrast: u16 = (0..3)
        .map(|c| u16::from(pixels[ia + c].abs_diff(pixels[ib + c])))
        .sum();
    if contrast < pair.2 * 2 / 5 {
        return false;
    }
    let mut hits = 0;
    for index in [1, 5, 8, 12, 15, 18, 22] {
        let probe = &probes[index];
        let i = ((y + probe.y) * stride + x + probe.x) * 4;
        let mut linear = 0u16;
        let mut nearest = 0u16;
        for c in 0..3 {
            linear += u16::from(pixels[i + c].abs_diff(probe.linear[c]));
            nearest += u16::from(pixels[i + c].abs_diff(probe.nearest[c]));
        }
        hits += usize::from(linear.min(nearest) <= 165);
        if hits >= 4 {
            return true;
        }
    }
    false
}

fn find_badge(pixels: &[u8], width: usize, height: usize, badge: &Badge) -> Vec<IconMatch> {
    // Collect cheap candidates first. Refining every overlapping grid position
    // repeats the same work many times on bright game interfaces.
    let mut seeds = Vec::new();
    for &size in badge.sizes {
        let h = badge.height(size);
        if size > width || h > height {
            continue;
        }
        let coarse = probes(badge, size, h, 6, 4);
        let fine = probes(badge, size, h, 16, 8);
        let pair = contrast_pair(&coarse);
        let step = if badge.kind == IconKind::ShopOrders {
            2
        } else {
            3
        };
        for y in (0..=height - h).step_by(step) {
            for x in (0..=width - size).step_by(step) {
                // The collect button can sit over different dialog artwork. Its
                // highest-contrast template pair may fall on that changing edge.
                if !matches!(
                    badge.kind,
                    IconKind::ShopOrders | IconKind::CollectResourceAction | IconKind::WarSubmit
                ) && !may_match(pixels, width, x, y, &coarse, pair)
                {
                    continue;
                }
                let coarse_limit = match badge.kind {
                    IconKind::CollectResourceAction => 40,
                    IconKind::WarSubmit => 50,
                    _ => 65,
                };
                if score(pixels, width, x, y, &coarse, coarse_limit) == u32::MAX {
                    continue;
                }
                // Rank nearby pixel-aligned matches before suppressing overlaps.
                // Coarse samples alone can favor a neighboring scale.
                let mut error = u32::MAX;
                for yy in y.saturating_sub(1)..=y.saturating_add(1).min(height - h) {
                    for xx in x.saturating_sub(1)..=x.saturating_add(1).min(width - size) {
                        error = error.min(score(pixels, width, xx, yy, &fine, 20));
                    }
                }
                if error != u32::MAX {
                    seeds.push((error, x, y, size, h));
                }
            }
        }
    }
    seeds.sort_unstable_by_key(|seed| seed.0);
    let mut found: Vec<(u32, IconMatch)> = Vec::new();
    for (_, x, y, size, h) in seeds {
        let cx = x + size / 2;
        let cy = y + h / 2;
        if found.iter().any(|(_, m)| {
            cx.abs_diff(m.x + m.width / 2) < size.min(m.width) / 3
                && cy.abs_diff(m.y + m.height / 2) < h.min(m.height) / 3
        }) {
            continue;
        }
        let mut best = None;
        for w in (size.saturating_sub(6).max(2)..=size + 6).step_by(2) {
            let rh = badge.height(w);
            if w > width || rh > height || rh < 2 {
                continue;
            }
            let fine = probes(badge, w, rh, 16, 8);
            let text = (badge.kind == IconKind::Manufacture
                || std::ptr::eq(badge, &WAR_MANUFACTURE))
            .then(|| manufacture_text_probes(w, rh));
            let hint =
                (badge.kind == IconKind::ManufactureExecute).then(|| execution_hint_probes(w, rh));
            let diamond_text =
                (badge.kind == IconKind::ManufactureDiamond).then(|| diamond_text_probes(w, rh));
            let left = cx.saturating_sub(w / 2);
            let top = cy.saturating_sub(rh / 2);
            for yy in top.saturating_sub(3)..=top.saturating_add(3).min(height - rh) {
                for xx in left.saturating_sub(3)..=left.saturating_add(3).min(width - w) {
                    let error = score(pixels, width, xx, yy, &fine, 20);
                    if text
                        .as_ref()
                        .is_some_and(|text| score(pixels, width, xx, yy, text, 24) == u32::MAX)
                    {
                        continue;
                    }
                    if hint
                        .as_ref()
                        .is_some_and(|hint| score(pixels, width, xx, yy, hint, 24) == u32::MAX)
                    {
                        continue;
                    }
                    if diamond_text
                        .as_ref()
                        .is_some_and(|text| score(pixels, width, xx, yy, text, 24) == u32::MAX)
                    {
                        continue;
                    }
                    if error != u32::MAX
                        && best.is_none_or(|(old, _, _, _)| error < old)
                        && (badge.kind != IconKind::ManufactureDiamond
                            || has_diamond(pixels, width, xx, yy, w, rh))
                        && (badge.kind != IconKind::Manufacture
                            || !has_diamond(pixels, width, xx, yy, w, rh))
                        && (badge.kind != IconKind::Close
                            || close_cross_similarity(pixels, width, xx, yy, w, rh) >= 70)
                        && (badge.kind != IconKind::WarSubmit
                            || submit_glyph_similarity(pixels, width, xx, yy, w, rh) >= 70)
                        && (badge.kind != IconKind::Submit
                            || label_glyph_similarity(pixels, width, xx, yy, w, rh, badge) >= 80)
                        && (!matches!(
                            badge.kind,
                            IconKind::Leave | IconKind::Reconnect | IconKind::War
                        ) || label_glyph_similarity(pixels, width, xx, yy, w, rh, badge) >= 70)
                    {
                        best = Some((error, xx, yy, w));
                    }
                }
            }
        }
        if let Some((error, xx, yy, w)) = best {
            found.push((error, badge.mark(xx, yy, w)));
        }
    }
    found.sort_unstable_by_key(|(error, _)| *error);
    found.truncate(32);
    found.into_iter().map(|(_, mark)| mark).collect()
}

// Stable text and outline pixels in the supplied completion badge. These
// reject most positions before the more detailed comparison.
const COMPLETE_ANCHORS: [(usize, usize); 8] = [
    (25, 7),
    (50, 15),
    (67, 10),
    (33, 8),
    (21, 25),
    (37, 10),
    (42, 25),
    (62, 10),
];

// Cache the first four anchor color tests as bit rows. Six matching anchors
// require at least two of these four, at every supported scale.
struct CompletionRows {
    words: usize,
    masks: [Vec<u64>; 4],
}

impl CompletionRows {
    fn new(pixels: &[u8], width: usize, height: usize) -> Self {
        let words = width.div_ceil(64) + 3;
        let colors = COMPLETE_ANCHORS[..4]
            .iter()
            .map(|&(x, y)| {
                let p = (y * COMPLETE.width + x) * 4;
                [
                    COMPLETE.pixels[p],
                    COMPLETE.pixels[p + 1],
                    COMPLETE.pixels[p + 2],
                ]
            })
            .collect::<Vec<_>>();
        let mut masks = std::array::from_fn(|_| vec![0; words * height]);
        for (y, row) in pixels.chunks_exact(width * 4).take(height).enumerate() {
            for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
                for (i, color) in colors.iter().enumerate() {
                    let error: u16 = (0..3).map(|c| u16::from(pixel[c].abs_diff(color[c]))).sum();
                    if error <= 90 {
                        masks[i][y * words + x / 64] |= 1 << (x % 64);
                    }
                }
            }
        }
        Self { words, masks }
    }

    fn shifted(&self, anchor: usize, y: usize, word: usize, offset: usize) -> u64 {
        let i = y * self.words + word + offset / 64;
        let shift = offset % 64;
        if shift == 0 {
            self.masks[anchor][i]
        } else {
            (self.masks[anchor][i] >> shift) | (self.masks[anchor][i + 1] << (64 - shift))
        }
    }
}

fn find_complete_sizes(
    pixels: &[u8],
    width: usize,
    height: usize,
    sizes: impl IntoIterator<Item = usize>,
) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    let rows = CompletionRows::new(pixels, width, height);
    let mut candidates = Vec::new();
    for size in sizes {
        if !(49..=148).contains(&size) {
            continue;
        }
        let h = COMPLETE.height(size);
        if size > width || h > height {
            continue;
        }
        let anchors: Vec<_> = COMPLETE_ANCHORS
            .iter()
            .map(|&(sx, sy)| {
                let x = (sx * (size - 1) + 40) / 81;
                let y = (sy * (h - 1) + 14) / 29;
                let source = (sy * COMPLETE.width + sx) * 4;
                (
                    x,
                    y,
                    [
                        COMPLETE.pixels[source],
                        COMPLETE.pixels[source + 1],
                        COMPLETE.pixels[source + 2],
                    ],
                )
            })
            .collect();
        let fine = probes(&COMPLETE, size, h, 16, 8);
        for y in 0..=height - h {
            for word in 0..=(width - size) / 64 {
                let [a, b, c, d] = std::array::from_fn(|i| {
                    let (dx, dy, _) = anchors[i];
                    rows.shifted(i, y + dy, word, dx)
                });
                let mut positions = (a & b) | (c & d) | ((a | b) & (c | d));
                while positions != 0 {
                    let x = word * 64 + positions.trailing_zeros() as usize;
                    positions &= positions - 1;
                    if x > width - size {
                        continue;
                    }
                    let mut hits = 0;
                    for (i, &(dx, dy, color)) in anchors.iter().enumerate() {
                        let p = ((y + dy) * width + x + dx) * 4;
                        let error: u16 = (0..3)
                            .map(|c| u16::from(pixels[p + c].abs_diff(color[c])))
                            .sum();
                        hits += usize::from(error <= 90);
                        if hits + anchors.len() - i - 1 < 6 {
                            break;
                        }
                    }
                    if hits < 6 {
                        continue;
                    }
                    let error = score(pixels, width, x, y, &fine, 20);
                    if error != u32::MAX {
                        candidates.push((error, COMPLETE.mark(x, y, size)));
                    }
                }
            }
        }
    }
    candidates.sort_unstable_by_key(|(error, _)| *error);
    let mut found: Vec<IconMatch> = Vec::new();
    for (_, mark) in candidates {
        if !found.iter().any(|other| super::overlaps(*other, mark)) {
            found.push(mark);
            if found.len() == 32 {
                break;
            }
        }
    }
    found
}

fn find_complete(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    let native = find_complete_sizes(pixels, width, height, [82]);
    if !native.is_empty() {
        return native;
    }
    find_complete_sizes(
        pixels,
        width,
        height,
        (49..=148).step_by(2).filter(|&w| w != 82),
    )
}

pub(super) fn find_complete_at_width(
    pixels: &[u8],
    width: usize,
    height: usize,
    size: usize,
) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    find_complete_sizes(pixels, width, height, [size])
}
pub(super) fn find(pixels: &[u8], width: usize, height: usize, kind: IconKind) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    if kind == IconKind::WorkBarComplete {
        return find_complete(pixels, width, height);
    }
    let badge = match kind {
        IconKind::CollectResourceAction => &COLLECT,
        IconKind::Faction => &FACTION,
        IconKind::GeneralManufacture => &GENERAL_MANUFACTURE,
        IconKind::Back => &BACK,
        IconKind::Close => &CLOSE,
        IconKind::Reconnect => &RECONNECT,
        IconKind::War => &WAR,
        IconKind::WarSubmit => &WAR_SUBMIT,
        IconKind::Submit => &SUBMIT,
        IconKind::Manufacture => &MANUFACTURE,
        IconKind::ShopOrders => &SHOP_ORDERS,
        IconKind::GoTown => &GO_TOWN,
        IconKind::ManufactureExecute => &MANUFACTURE_EXECUTE,
        IconKind::ManufactureDiamond => &MANUFACTURE_DIAMOND,
        IconKind::Leave => &LEAVE,
        _ => return Vec::new(),
    };
    find_badge(pixels, width, height, badge)
}

pub(super) fn find_war_manufacture(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) || !has_war_context(pixels, width, height) {
        return Vec::new();
    }
    find_badge(pixels, width, height, &WAR_MANUFACTURE)
}

pub(super) fn find_war_submit(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) || !has_war_context(pixels, width, height) {
        return Vec::new();
    }
    find_badge(pixels, width, height, &WAR_SUBMIT)
}

fn has_war_context(pixels: &[u8], width: usize, height: usize) -> bool {
    !find_badge(pixels, width, height, &WAR).is_empty()
        || !find_badge(pixels, width, height, &WAR_HEADING).is_empty()
        || !find_badge(pixels, width, height, &WAR_HEADING_ALT).is_empty()
}

pub(super) fn find_war_region(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    let mut marks = find_badge(pixels, width, height, &WAR);
    if !marks.is_empty()
        || !find_badge(pixels, width, height, &WAR_HEADING).is_empty()
        || !find_badge(pixels, width, height, &WAR_HEADING_ALT).is_empty()
    {
        marks.extend(find_badge(pixels, width, height, &WAR_MANUFACTURE));
        marks.extend(find_badge(pixels, width, height, &WAR_SUBMIT));
    }
    marks
}

pub(super) fn verify(pixels: &[u8], width: usize, height: usize, previous: IconMatch) -> bool {
    if !valid_frame(pixels, width, height)
        || previous.width < 2
        || previous.height < 2
        || previous
            .x
            .checked_add(previous.width)
            .is_none_or(|x| x > width)
        || previous
            .y
            .checked_add(previous.height)
            .is_none_or(|y| y > height)
    {
        return false;
    }
    let badge = match previous.kind {
        IconKind::WorkBarComplete => &COMPLETE,
        IconKind::CollectResourceAction => &COLLECT,
        IconKind::Faction => &FACTION,
        IconKind::GeneralManufacture => &GENERAL_MANUFACTURE,
        IconKind::Back => &BACK,
        IconKind::Close => &CLOSE,
        IconKind::Reconnect => &RECONNECT,
        IconKind::Manufacture => &MANUFACTURE,
        IconKind::WarManufacture => &WAR_MANUFACTURE,
        IconKind::War => &WAR,
        IconKind::WarSubmit => &WAR_SUBMIT,
        IconKind::Submit => &SUBMIT,
        IconKind::ShopOrders => &SHOP_ORDERS,
        IconKind::GoTown => &GO_TOWN,
        IconKind::ManufactureExecute => &MANUFACTURE_EXECUTE,
        IconKind::ManufactureDiamond => &MANUFACTURE_DIAMOND,
        IconKind::Leave => &LEAVE,
        _ => return false,
    };
    let fine = probes(badge, previous.width, previous.height, 16, 8);
    let text = matches!(
        previous.kind,
        IconKind::Manufacture | IconKind::WarManufacture
    )
    .then(|| manufacture_text_probes(previous.width, previous.height));
    let hint = (previous.kind == IconKind::ManufactureExecute)
        .then(|| execution_hint_probes(previous.width, previous.height));
    let diamond_text = (previous.kind == IconKind::ManufactureDiamond)
        .then(|| diamond_text_probes(previous.width, previous.height));
    for y in
        previous.y.saturating_sub(2)..=previous.y.saturating_add(2).min(height - previous.height)
    {
        for x in
            previous.x.saturating_sub(2)..=previous.x.saturating_add(2).min(width - previous.width)
        {
            if score(pixels, width, x, y, &fine, 20) != u32::MAX
                && (previous.kind != IconKind::ManufactureDiamond
                    || has_diamond(pixels, width, x, y, previous.width, previous.height))
                && (previous.kind != IconKind::Manufacture
                    || !has_diamond(pixels, width, x, y, previous.width, previous.height))
                && (previous.kind != IconKind::Close
                    || close_cross_similarity(pixels, width, x, y, previous.width, previous.height)
                        >= 70)
                && (previous.kind != IconKind::WarSubmit
                    || submit_glyph_similarity(
                        pixels,
                        width,
                        x,
                        y,
                        previous.width,
                        previous.height,
                    ) >= 70)
                && (previous.kind != IconKind::Submit
                    || label_glyph_similarity(
                        pixels,
                        width,
                        x,
                        y,
                        previous.width,
                        previous.height,
                        badge,
                    ) >= 80)
                && text
                    .as_ref()
                    .is_none_or(|text| score(pixels, width, x, y, text, 24) != u32::MAX)
                && hint
                    .as_ref()
                    .is_none_or(|hint| score(pixels, width, x, y, hint, 24) != u32::MAX)
                && diamond_text
                    .as_ref()
                    .is_none_or(|text| score(pixels, width, x, y, text, 24) != u32::MAX)
                && (!matches!(
                    previous.kind,
                    IconKind::Leave | IconKind::Reconnect | IconKind::War
                ) || label_glyph_similarity(
                    pixels,
                    width,
                    x,
                    y,
                    previous.width,
                    previous.height,
                    badge,
                ) >= 70)
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn belongs_to(empty: IconMatch, complete: IconMatch) -> bool {
    let cx = complete.x + complete.width / 2;
    let cy = complete.y + complete.height / 2;
    cx >= empty.x
        && cx <= empty.x + empty.width
        && cy >= empty.y + empty.height * 2 / 3
        && cy <= empty.y + empty.height + empty.height / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_all_completed_bars_in_reported_row() {
        let frame = include_bytes!("../../tests/fixtures/completed-work-bars-reported.bgra");
        let found = find_complete(frame, 1120, 100);
        assert_eq!(found.len(), 4, "{found:?}");
        for x in [168usize, 306, 582, 720] {
            assert!(
                found
                    .iter()
                    .any(|m| m.x.abs_diff(x) <= 3 && m.y.abs_diff(44) <= 3),
                "missing x={x}: {found:?}"
            );
        }
    }

    #[test]
    fn general_manufacture_is_distinct_from_other_labels() {
        for badge in [&FACTION, &MANUFACTURE, &MANUFACTURE_EXECUTE] {
            let found = find(
                badge.pixels,
                badge.width,
                badge.height,
                IconKind::GeneralManufacture,
            );
            assert!(found.is_empty(), "{:?}: {found:?}", badge.kind);
        }
    }

    #[test]
    fn does_not_mark_cancel_as_leave_in_reported_screen() {
        let frame = include_bytes!("../../tests/fixtures/cancel-not-leave.bgra");
        let found = find(frame, 240, 110, IconKind::Leave);
        assert!(found.is_empty(), "{found:?}");
        let previous = IconMatch {
            kind: IconKind::Leave,
            x: 6,
            y: 8,
            width: 225,
            height: 88,
        };
        assert!(!verify(frame, 240, 110, previous));
    }

    #[test]
    fn leave_button_requires_its_label() {
        let found = find(LEAVE.pixels, 191, 75, IconKind::Leave);
        assert_eq!(found, vec![LEAVE.mark(0, 0, 191)]);
        assert!(verify(LEAVE.pixels, 191, 75, found[0]));
        let mut blank = LEAVE.pixels.to_vec();
        for y in 0..75 {
            for x in 60..132 {
                let dest = (y * 191 + x) * 4;
                let source = (y * 191 + 45) * 4;
                blank.copy_within(source..source + 4, dest);
            }
        }
        assert!(!verify(&blank, 191, 75, found[0]));
        assert!(find(&blank, 191, 75, IconKind::Leave).is_empty());
    }

    #[test]
    fn close_button_requires_the_orange_cross() {
        let found = find(CLOSE.pixels, 104, 106, IconKind::Close);
        assert_eq!(found, vec![CLOSE.mark(0, 0, 104)]);
        assert!(verify(CLOSE.pixels, 104, 106, found[0]));
        let mut without_cross = CLOSE.pixels.to_vec();
        for y in 25..85 {
            for x in 25..80 {
                let p = (y * 104 + x) * 4;
                without_cross[p..p + 3].copy_from_slice(&[45, 85, 125]);
            }
        }
        assert!(!verify(&without_cross, 104, 106, found[0]));
        assert!(find(&without_cross, 104, 106, IconKind::Close).is_empty());
        assert!(find(BACK.pixels, 108, 106, IconKind::Close).is_empty());
    }

    #[test]
    fn reconnect_requires_its_text() {
        let found = find(RECONNECT.pixels, 195, 89, IconKind::Reconnect);
        assert_eq!(found, vec![RECONNECT.mark(0, 0, 195)]);
        assert!(verify(RECONNECT.pixels, 195, 89, found[0]));
        let mut blank = RECONNECT.pixels.to_vec();
        for y in 20..70 {
            for x in 55..140 {
                let dest = (y * 195 + x) * 4;
                let source = (y * 195 + 150) * 4;
                blank.copy_within(source..source + 4, dest);
            }
        }
        assert!(!verify(&blank, 195, 89, found[0]));
        assert!(find(&blank, 195, 89, IconKind::Reconnect).is_empty());
    }

    #[test]
    fn recognizes_war_manufacture_in_reported_image() {
        let frame = include_bytes!("../../tests/fixtures/war-manufacture-screen.bgra");
        let found = find_war_manufacture(frame, 838, 73);
        assert!(
            found
                .iter()
                .any(|m| m.x.abs_diff(340) <= 4 && m.y.abs_diff(1) <= 3),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|m| m.x.abs_diff(683) <= 4 && m.y.abs_diff(1) <= 3),
            "{found:?}"
        );
        assert!(found.iter().all(|&m| verify(frame, 838, 73, m)));
        assert!(find_war_manufacture(WAR_MANUFACTURE.pixels, 144, 54).is_empty());
    }

    #[test]
    fn recognizes_war_emblem_and_rejects_other_faction_emblems() {
        let found = find(WAR.pixels, 189, 135, IconKind::War);
        assert_eq!(found, vec![WAR.mark(0, 0, 189)]);
        assert!(verify(WAR.pixels, 189, 135, found[0]));
        assert!(find(FACTION.pixels, 135, 115, IconKind::War).is_empty());
        assert!(find(GENERAL_MANUFACTURE.pixels, 157, 133, IconKind::War).is_empty());
    }

    #[test]
    fn recognizes_war_submit_in_reported_image() {
        let frame = include_bytes!("../../tests/fixtures/war-submit-screen.bgra");
        let found = find_war_submit(frame, 838, 74);
        assert!(
            found
                .iter()
                .any(|m| m.x.abs_diff(342) <= 4 && m.y.abs_diff(4) <= 3),
            "{found:?}"
        );
        assert!(found.iter().all(|&m| verify(frame, 838, 74, m)));
        assert!(find_war_submit(WAR_SUBMIT.pixels, 144, 54).is_empty());
        assert!(submit_glyph_similarity(RECONNECT.pixels, 195, 0, 0, 195, 89) < 70);
        assert!(
            find_war_region(frame, 838, 74)
                .iter()
                .any(|m| m.kind == IconKind::WarSubmit)
        );
    }

    #[test]
    fn war_region_uses_emblem_for_both_actions() {
        let (width, height) = (700, 300);
        let mut frame = vec![32; width * height * 4];
        for (badge, x, y) in [
            (&WAR, 5, 5),
            (&WAR_MANUFACTURE, 250, 120),
            (&WAR_SUBMIT, 450, 120),
        ] {
            for row in 0..badge.height {
                let dst = ((y + row) * width + x) * 4;
                let src = row * badge.width * 4;
                frame[dst..dst + badge.width * 4]
                    .copy_from_slice(&badge.pixels[src..src + badge.width * 4]);
            }
        }
        let found = find_war_region(&frame, width, height);
        for kind in [IconKind::War, IconKind::WarManufacture, IconKind::WarSubmit] {
            assert!(found.iter().any(|m| m.kind == kind), "{kind:?}: {found:?}");
        }
    }

    #[test]
    fn submit_ignores_changing_quantity() {
        let mut frame = WAR_SUBMIT.pixels.to_vec();
        for y in 12..43 {
            for x in 83..116 {
                let dest = (y * 144 + x) * 4;
                let source = (y * 144 + 124) * 4;
                frame.copy_within(source..source + 4, dest);
            }
        }
        assert!(submit_glyph_similarity(&frame, 144, 0, 0, 144, 54) >= 70);
        assert!(verify(&frame, 144, 54, WAR_SUBMIT.mark(0, 0, 144)));
    }

    #[test]
    fn submit_button_is_distinct_from_war_quantity_button() {
        let found = find(SUBMIT.pixels, 161, 62, IconKind::Submit);
        assert_eq!(found, vec![SUBMIT.mark(0, 0, 161)]);
        assert!(verify(SUBMIT.pixels, 161, 62, found[0]));
        assert!(find(WAR_SUBMIT.pixels, 144, 54, IconKind::Submit).is_empty());
        assert!(find(RECONNECT.pixels, 195, 89, IconKind::Submit).is_empty());
        let mut blank = SUBMIT.pixels.to_vec();
        for y in 10..52 {
            for x in 35..126 {
                let dest = (y * 161 + x) * 4;
                let source = (y * 161 + 140) * 4;
                blank.copy_within(source..source + 4, dest);
            }
        }
        assert!(!verify(&blank, 161, 62, found[0]));
        assert!(find(&blank, 161, 62, IconKind::Submit).is_empty());
    }

    #[test]
    fn submit_button_survives_resizing() {
        for size in [129, 180, 228] {
            let h = SUBMIT.height(size);
            let (width, height) = (290, 130);
            let mut frame = vec![32; width * height * 4];
            for y in 0..h {
                for x in 0..size {
                    let src =
                        ((y * SUBMIT.height / h) * SUBMIT.width + x * SUBMIT.width / size) * 4;
                    let dest = ((y + 12) * width + x + 19) * 4;
                    frame[dest..dest + 4].copy_from_slice(&SUBMIT.pixels[src..src + 4]);
                }
            }
            let found = find(&frame, width, height, IconKind::Submit);
            assert!(
                found.iter().any(|m| m.x.abs_diff(19) <= 3
                    && m.y.abs_diff(12) <= 3
                    && m.width.abs_diff(size) <= 6),
                "size={size}: {found:?}"
            );
        }
    }

    #[test]
    fn reconnect_survives_resizing() {
        for w in [137, 176, 218, 244] {
            let h = RECONNECT.height(w);
            let (width, height) = (330, 160);
            let mut frame = vec![32; width * height * 4];
            for y in 0..h {
                for x in 0..w {
                    let src = ((y * RECONNECT.height / h) * RECONNECT.width
                        + x * RECONNECT.width / w)
                        * 4;
                    let dst = ((y + 15) * width + x + 20) * 4;
                    frame[dst..dst + 4].copy_from_slice(&RECONNECT.pixels[src..src + 4]);
                }
            }
            let found = find(&frame, width, height, IconKind::Reconnect);
            assert!(
                found.iter().any(|m| m.x.abs_diff(20) <= 3
                    && m.y.abs_diff(15) <= 3
                    && m.width.abs_diff(w) <= 6),
                "width={w}: {found:?}"
            );
        }
    }

    #[test]
    fn recognizes_close_in_game_screenshot() {
        let frame = include_bytes!("../../tests/fixtures/close-screen.bgra");
        let found = find(frame, 130, 125, IconKind::Close);
        assert!(!found.is_empty(), "{found:?}");
        assert!(verify(frame, 130, 125, found[0]));
    }

    #[test]
    fn diamond_button_is_distinct_from_regular_manufacture() {
        let found = find(
            MANUFACTURE_DIAMOND.pixels,
            156,
            76,
            IconKind::ManufactureDiamond,
        );
        assert_eq!(found, vec![MANUFACTURE_DIAMOND.mark(0, 0, 156)]);
        assert!(verify(MANUFACTURE_DIAMOND.pixels, 156, 76, found[0]));
        assert!(find(MANUFACTURE_DIAMOND.pixels, 156, 76, IconKind::Manufacture).is_empty());
        assert!(find(MANUFACTURE.pixels, 158, 57, IconKind::ManufactureDiamond).is_empty());
        let mut without_gem = MANUFACTURE_DIAMOND.pixels.to_vec();
        for y in 0..76 {
            for x in 0..72 {
                let p = (y * 156 + x) * 4;
                without_gem[p..p + 3].copy_from_slice(&[20, 160, 240]);
            }
        }
        assert!(!verify(&without_gem, 156, 76, found[0]));
        assert!(find(&without_gem, 156, 76, IconKind::ManufactureDiamond).is_empty());
        let mut without_text = MANUFACTURE_DIAMOND.pixels.to_vec();
        for y in 19..62 {
            for x in 76..140 {
                let p = (y * 156 + x) * 4;
                let source = (y * 156 + 145) * 4;
                without_text.copy_within(source..source + 4, p);
            }
        }
        assert!(!verify(&without_text, 156, 76, found[0]));
        assert!(find(&without_text, 156, 76, IconKind::ManufactureDiamond).is_empty());
    }

    #[test]
    fn diamond_button_survives_resizing() {
        for size in [125, 174, 218] {
            let h = MANUFACTURE_DIAMOND.height(size);
            let (width, height) = (300, 140);
            let mut frame = vec![32; width * height * 4];
            for y in 0..h {
                for x in 0..size {
                    let src = ((y * 76 / h) * 156 + x * 156 / size) * 4;
                    let dst = ((y + 15) * width + x + 20) * 4;
                    frame[dst..dst + 4].copy_from_slice(&MANUFACTURE_DIAMOND.pixels[src..src + 4]);
                }
            }
            let found = find(&frame, width, height, IconKind::ManufactureDiamond);
            assert!(
                found.iter().any(|m| m.x.abs_diff(20) <= 3
                    && m.y.abs_diff(15) <= 3
                    && m.width.abs_diff(size) <= 6),
                "size={size}: {found:?}"
            );
        }
    }

    #[test]
    fn leave_label_survives_bilinear_scaling() {
        for w in [115, 153, 213, 267] {
            let h = LEAVE.height(w);
            let mut scaled = vec![0; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let sx = x as f64 * (LEAVE.width - 1) as f64 / (w - 1) as f64;
                    let sy = y as f64 * (LEAVE.height - 1) as f64 / (h - 1) as f64;
                    let x0 = sx as usize;
                    let y0 = sy as usize;
                    let x1 = (x0 + 1).min(LEAVE.width - 1);
                    let y1 = (y0 + 1).min(LEAVE.height - 1);
                    let fx = sx - x0 as f64;
                    let fy = sy - y0 as f64;
                    for c in 0..4 {
                        let p = |xx, yy| f64::from(LEAVE.pixels[(yy * LEAVE.width + xx) * 4 + c]);
                        let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                        let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                        scaled[(y * w + x) * 4 + c] =
                            (top * (1.0 - fy) + bottom * fy).round() as u8;
                    }
                }
            }
            let score = label_glyph_similarity(&scaled, w, 0, 0, w, h, &LEAVE);
            assert!(score >= 70, "width={w} score={score}");
            assert!(verify(&scaled, w, h, LEAVE.mark(0, 0, w)));
        }
    }

    #[test]
    fn detects_collect_resource_in_reported_game_screen() {
        let frame = include_bytes!("../../tests/fixtures/collect-resource-screen.bgra");
        let found = find(frame, 145, 130, IconKind::CollectResourceAction);
        assert!(
            found.iter().any(|m| m.x.abs_diff(15) <= 8
                && m.y.abs_diff(17) <= 8
                && m.width.abs_diff(110) <= 12),
            "{found:?}"
        );
        for mark in found {
            assert!(verify(frame, 145, 130, mark), "{mark:?}");
            let left = mark.x.saturating_sub(3);
            let top = mark.y.saturating_sub(3);
            let right = (mark.x + mark.width + 3).min(145);
            let bottom = (mark.y + mark.height + 3).min(130);
            let mut patch = Vec::new();
            for y in top..bottom {
                patch.extend_from_slice(&frame[(y * 145 + left) * 4..(y * 145 + right) * 4]);
            }
            let local = IconMatch {
                x: mark.x - left,
                y: mark.y - top,
                ..mark
            };
            assert!(
                verify(&patch, right - left, bottom - top, local),
                "{local:?}"
            );
        }
    }

    #[test]
    fn detects_collect_resource_in_latest_game_screen() {
        let frame = include_bytes!("../../tests/fixtures/collect-resource-regression.bgra");
        let found = find(frame, 145, 130, IconKind::CollectResourceAction);
        assert!(
            found.iter().any(|m| m.x.abs_diff(15) <= 8
                && m.y.abs_diff(12) <= 8
                && m.width.abs_diff(110) <= 12),
            "{found:?}"
        );
        assert!(
            found.iter().all(|&mark| verify(frame, 145, 130, mark)),
            "{found:?}"
        );
    }

    #[test]
    fn collect_resource_survives_scan_grid_offsets() {
        let crop = include_bytes!("../../tests/fixtures/collect-resource-regression.bgra");
        for dy in 0..3 {
            for dx in 0..3 {
                let (width, height) = (160, 145);
                let mut frame = vec![32; width * height * 4];
                for y in 0..130 {
                    let dest = ((y + dy) * width + dx) * 4;
                    frame[dest..dest + 145 * 4]
                        .copy_from_slice(&crop[y * 145 * 4..(y + 1) * 145 * 4]);
                }
                let found = find(&frame, width, height, IconKind::CollectResourceAction);
                assert!(
                    found
                        .iter()
                        .any(|m| m.x.abs_diff(15 + dx) <= 3 && m.y.abs_diff(11 + dy) <= 3),
                    "offset=({dx},{dy}): {found:?}"
                );
            }
        }
    }

    #[test]
    fn execution_requires_the_keyboard_hint() {
        let frame = MANUFACTURE_EXECUTE.pixels;
        let found = find(frame, 156, 68, IconKind::ManufactureExecute);
        assert_eq!(found, vec![MANUFACTURE_EXECUTE.mark(0, 0, 156)]);
        assert!(verify(frame, 156, 68, found[0]));
        let combined = crate::recognition::find_icons(frame, 156, 68);
        assert!(
            combined
                .iter()
                .any(|m| m.kind == IconKind::ManufactureExecute),
            "{combined:?}"
        );
        assert!(
            !combined.iter().any(|m| m.kind == IconKind::Manufacture),
            "{combined:?}"
        );
        let mut without_hint = frame.to_vec();
        for y in 0..28 {
            for x in 124..156 {
                let dest = (y * 156 + x) * 4;
                let source = (y * 156 + 120) * 4;
                without_hint.copy_within(source..source + 4, dest);
            }
        }
        assert!(!verify(&without_hint, 156, 68, found[0]));
        assert!(find(&without_hint, 156, 68, IconKind::ManufactureExecute).is_empty());
    }

    #[test]
    fn recognizes_shop_orders_and_rejects_an_empty_heading() {
        let found = find(SHOP_ORDERS.pixels, 157, 48, IconKind::ShopOrders);
        assert_eq!(found, vec![SHOP_ORDERS.mark(0, 0, 157)]);
        assert!(verify(SHOP_ORDERS.pixels, 157, 48, found[0]));
        let mut blank = SHOP_ORDERS.pixels.to_vec();
        for y in 0..48 {
            for x in 0..157 {
                let dest = (y * 157 + x) * 4;
                let source = (y * 157 + 1) * 4;
                blank.copy_within(source..source + 4, dest);
            }
        }
        assert!(find(&blank, 157, 48, IconKind::ShopOrders).is_empty());
        assert!(!verify(&blank, 157, 48, found[0]));
    }

    #[test]
    fn recognizes_manufacture_text_in_game_screen_and_rejects_blank_buttons() {
        let frame = include_bytes!("../../tests/fixtures/manufacture-screen.bgra");
        let found = find(frame, 175, 70, IconKind::Manufacture);
        assert!(
            found
                .iter()
                .any(|m| (m.x..m.x + m.width).contains(&88) && (m.y..m.y + m.height).contains(&35)),
            "{found:?}"
        );
        for mark in found {
            assert!(verify(frame, 175, 70, mark));
        }
        let mut blank = MANUFACTURE.pixels.to_vec();
        for y in 0..MANUFACTURE.height {
            for x in 48..110 {
                let dest = (y * MANUFACTURE.width + x) * 4;
                let source = (y * MANUFACTURE.width + 30) * 4;
                blank.copy_within(source..source + 4, dest);
            }
        }
        assert!(find(&blank, 158, 57, IconKind::Manufacture).is_empty());
        assert!(!verify(&blank, 158, 57, MANUFACTURE.mark(0, 0, 158)));
    }

    #[test]
    fn detects_back_and_faction_in_game_screen_crops() {
        for (frame, width, height, kind, center_x, center_y) in [
            (
                &include_bytes!("../../tests/fixtures/back-screen.bgra")[..],
                220,
                200,
                IconKind::Back,
                85,
                110,
            ),
            (
                &include_bytes!("../../tests/fixtures/faction-screen.bgra")[..],
                195,
                160,
                IconKind::Faction,
                100,
                80,
            ),
        ] {
            let found = find(frame, width, height, kind);
            assert!(
                found
                    .iter()
                    .any(|m| (m.x..m.x + m.width).contains(&center_x)
                        && (m.y..m.y + m.height).contains(&center_y)),
                "{kind:?}: {found:?}"
            );
            for mark in found {
                assert!(verify(frame, width, height, mark), "{mark:?}");
            }
        }
    }

    #[test]
    fn detects_completed_labels_in_game_screen() {
        let frame = include_bytes!("../../tests/fixtures/completed-work-bars-screen.bgra");
        let found = find(frame, 753, 124, IconKind::WorkBarComplete);
        assert_eq!(found.len(), 3, "{found:?}");
        for x in [16, 108, 201] {
            assert!(
                found
                    .iter()
                    .any(|mark| mark.x.abs_diff(x) <= 2 && mark.y.abs_diff(89) <= 2),
                "{found:?}"
            );
        }
        for mark in found {
            assert!(verify(frame, 753, 124, mark), "{mark:?}");
            // Match the small screen capture used by the Windows overlay.
            let left = mark.x.saturating_sub(3);
            let top = mark.y.saturating_sub(3);
            let right = (mark.x + mark.width + 3).min(753);
            let bottom = (mark.y + mark.height + 3).min(124);
            let crop_width = right - left;
            let mut crop = Vec::new();
            for y in top..bottom {
                crop.extend_from_slice(&frame[(y * 753 + left) * 4..(y * 753 + right) * 4]);
            }
            let local = IconMatch {
                x: mark.x - left,
                y: mark.y - top,
                ..mark
            };
            assert!(verify(&crop, crop_width, bottom - top, local), "{local:?}");
        }
    }

    #[test]
    fn detects_badges_at_multiple_scales_and_removes_disappeared_marks() {
        for (badge, sizes) in [
            (&COMPLETE, [49, 72, 87, 103, 123]),
            (&COLLECT, [66, 96, 117, 150, 165]),
            (&FACTION, [81, 108, 135, 169, 189]),
            (&GENERAL_MANUFACTURE, [94, 126, 157, 196, 251]),
            (&BACK, [65, 90, 108, 135, 173]),
            (&MANUFACTURE, [95, 126, 158, 198, 253]),
            (&SHOP_ORDERS, [94, 126, 157, 196, 251]),
            (&GO_TOWN, [67, 90, 112, 140, 179]),
            (&MANUFACTURE_EXECUTE, [94, 125, 156, 195, 218]),
            (&LEAVE, [115, 153, 191, 239, 267]),
        ] {
            for size in sizes {
                let (width, height) = (300, 260);
                let mut frame = vec![32; width * height * 4];
                let expected = badge.mark(31, 17, size);
                for y in 0..expected.height {
                    for x in 0..size {
                        let source = ((y * badge.height / expected.height) * badge.width
                            + x * badge.width / size)
                            * 4;
                        let dest = ((expected.y + y) * width + expected.x + x) * 4;
                        frame[dest..dest + 4].copy_from_slice(&badge.pixels[source..source + 4]);
                    }
                }
                let found = find(&frame, width, height, badge.kind);
                let detected = found.iter().find(|m| {
                    m.x.abs_diff(expected.x) <= 3
                        && m.y.abs_diff(expected.y) <= 3
                        && m.width.abs_diff(size) <= 6
                });
                assert!(
                    detected.is_some(),
                    "{:?} size={size} found={found:?}",
                    badge.kind
                );
                assert!(verify(&frame, width, height, *detected.unwrap()));
                frame.fill(32);
                assert!(!verify(&frame, width, height, expected));
                assert!(find(&frame, width, height, badge.kind).is_empty());
            }
        }
    }

    #[test]
    fn completion_replaces_only_the_nearby_empty_work_bar() {
        let empty = IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 20,
            y: 10,
            width: 100,
            height: 125,
        };
        assert!(belongs_to(empty, COMPLETE.mark(30, 115, 82)));
        assert!(!belongs_to(empty, COMPLETE.mark(180, 115, 82)));
        assert!(!belongs_to(empty, COMPLETE.mark(30, 20, 82)));
    }

    #[test]
    fn recognizes_resampled_badges_without_confusing_their_labels() {
        for badge in [&COMPLETE, &COLLECT] {
            let (width, height) = (300, 200);
            let target = badge.mark(
                41,
                29,
                if badge.kind == IconKind::WorkBarComplete {
                    87
                } else {
                    117
                },
            );
            let mut frame = vec![32; width * height * 4];
            for y in 0..target.height {
                for x in 0..target.width {
                    let sx = x as f64 * (badge.width - 1) as f64 / (target.width - 1) as f64;
                    let sy = y as f64 * (badge.height - 1) as f64 / (target.height - 1) as f64;
                    let x0 = sx as usize;
                    let y0 = sy as usize;
                    let x1 = (x0 + 1).min(badge.width - 1);
                    let y1 = (y0 + 1).min(badge.height - 1);
                    let fx = sx - x0 as f64;
                    let fy = sy - y0 as f64;
                    let dest = ((target.y + y) * width + target.x + x) * 4;
                    for c in 0..3 {
                        let p = |xx, yy| f64::from(badge.pixels[(yy * badge.width + xx) * 4 + c]);
                        let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                        let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                        frame[dest + c] =
                            ((top * (1.0 - fy) + bottom * fy).round() as u8).saturating_add(2);
                    }
                }
            }
            let found = find(&frame, width, height, badge.kind);
            assert!(
                found
                    .iter()
                    .any(|m| m.x.abs_diff(target.x) <= 4 && m.y.abs_diff(target.y) <= 4),
                "{:?}: {found:?}",
                badge.kind
            );
            let other = if badge.kind == IconKind::WorkBarComplete {
                IconKind::CollectResourceAction
            } else {
                IconKind::WorkBarComplete
            };
            assert!(find(&frame, width, height, other).is_empty());
        }
    }
}
