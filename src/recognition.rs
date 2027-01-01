const TEMPLATE_WIDTH: usize = 123;
const TEMPLATE_HEIGHT: usize = 152;
const TEMPLATE: &[u8; TEMPLATE_WIDTH * TEMPLATE_HEIGHT * 4] =
    include_bytes!("../assets/tool-icon.bgra");

mod badges;
mod titles;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconKind {
    WorkBarEmpty,
    WorkBarComplete,
    CollectResourceAction,
    Faction,
    Back,
    Close,
    Reconnect,
    Manufacture,
    ShopOrders,
    GoTown,
    ManufactureExecute,
    ManufactureDiamond,
    WarManufacture,
    WarSubmit,
    Submit,
    War,
    Leave,
    GeneralManufacture,
    DeceptionWatch,
    SixfoldPower,

    CollectResourcesExpanded,
    CollectResourcesClosed,
}

impl IconKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::WorkBarEmpty => "作業欄(空)",
            Self::WorkBarComplete => "作業欄(完成)",
            Self::CollectResourceAction => "收取資源",
            Self::Faction => "勢力",
            Self::Back => "返回",
            Self::Close => "關閉",
            Self::Reconnect => "重連",
            Self::Manufacture => "製造",
            Self::ShopOrders => "商鋪訂單",
            Self::GoTown => "GO城鎮",
            Self::ManufactureExecute => "製造(執行)",
            Self::ManufactureDiamond => "製造(鑽石)",
            Self::WarManufacture => "戰爭-製造",
            Self::WarSubmit => "戰爭-提交",
            Self::Submit => "提交",
            Self::War => "戰爭",
            Self::Leave => "離開",
            Self::GeneralManufacture => "一般製造",
            Self::DeceptionWatch => "道具-欺詐懷錶",
            Self::SixfoldPower => "道具-六合之力",

            Self::CollectResourcesExpanded => "收資源(展開)",
            Self::CollectResourcesClosed => "收資源(關閉)",
        }
    }
}

struct Template {
    kind: IconKind,
    width: usize,
    height: usize,
    pixels: &'static [u8],
    widths: &'static [usize],
}

const TEMPLATES: &[Template] = &[
    Template {
        kind: IconKind::WorkBarEmpty,
        width: TEMPLATE_WIDTH,
        height: TEMPLATE_HEIGHT,
        pixels: TEMPLATE,
        widths: &[69, 74, 92, 111, 123, 141, 160, 184, 215, 246],
    },
    Template {
        kind: IconKind::CollectResourcesExpanded,
        width: 61,
        height: 55,
        pixels: include_bytes!("../assets/resource-expanded.bgra"),
        widths: &[37, 46, 55, 61, 70, 79, 92, 107, 122],
    },
    Template {
        kind: IconKind::CollectResourcesClosed,
        width: 64,
        height: 56,
        pixels: include_bytes!("../assets/resource-closed.bgra"),
        widths: &[38, 48, 58, 64, 74, 83, 96, 112, 128],
    },
    Template {
        kind: IconKind::WorkBarEmpty,
        width: 119,
        height: 150,
        pixels: include_bytes!("../assets/robot-work-bar-empty.bgra"),
        widths: &[72, 89, 107, 119, 136, 155, 178, 208, 238],
    },
    Template {
        kind: IconKind::WorkBarEmpty,
        width: 83,
        height: 103,
        pixels: include_bytes!("../assets/general-work-bar-empty-small.bgra"),
        widths: &[50, 62, 69, 75, 83, 95, 108, 124, 145, 166],
    },
    Template {
        kind: IconKind::WorkBarEmpty,
        width: 73,
        height: 91,
        pixels: include_bytes!("../assets/general-work-bar-empty-compact.bgra"),
        widths: &[44, 55, 66, 69, 73, 84, 95, 110, 128, 146],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconMatch {
    pub kind: IconKind,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

struct Sample {
    x: usize,
    y: usize,
    color: [u8; 3],
}

fn samples(
    template: &Template,
    width: usize,
    height: usize,
    columns: usize,
    rows: usize,
) -> Vec<Sample> {
    let mut result = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        for column in 0..columns {
            let x = (2 * column + 1) * template.width / (2 * columns);
            let y = (2 * row + 1) * template.height / (2 * rows);
            let target_x = x * width / template.width;
            let target_y = y * height / template.height;
            let source_x = target_x * template.width / width;
            let source_y = target_y * template.height / height;
            let index = (source_y * template.width + source_x) * 4;
            result.push(Sample {
                x: target_x,
                y: target_y,
                color: [
                    template.pixels[index],
                    template.pixels[index + 1],
                    template.pixels[index + 2],
                ],
            });
        }
    }
    result
}

fn difference(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    samples: &[Sample],
    limit: u32,
) -> u32 {
    let max_error = limit * samples.len() as u32 * 3;
    let mut error = 0;
    for sample in samples {
        let index = ((y + sample.y) * stride + x + sample.x) * 4;
        for channel in 0..3 {
            error += u32::from(pixels[index + channel].abs_diff(sample.color[channel]));
        }
        if error > max_error {
            return u32::MAX;
        }
    }
    error / (samples.len() as u32 * 3)
}

fn overlaps(a: IconMatch, b: IconMatch) -> bool {
    let width = (a.x + a.width)
        .min(b.x + b.width)
        .saturating_sub(a.x.max(b.x));
    let height = (a.y + a.height)
        .min(b.y + b.height)
        .saturating_sub(a.y.max(b.y));
    let intersection = width * height;
    let union = a.width * a.height + b.width * b.height - intersection;
    intersection * 3 > union
}

// Cache gold pixels so the right-edge test can filter a whole row of
// possible work-bar positions with bit operations.
struct GoldRows {
    words: usize,
    bits: Vec<u64>,
}

impl GoldRows {
    fn new(pixels: &[u8], width: usize, height: usize) -> Self {
        let words = width.div_ceil(64) + 3;
        let mut bits = vec![0; words * height];
        for (y, row) in pixels.chunks_exact(width * 4).take(height).enumerate() {
            for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
                if is_gold(pixel) {
                    bits[y * words + x / 64] |= 1 << (x % 64);
                }
            }
        }
        Self { words, bits }
    }

    fn rim_positions(&self, y: usize, word: usize, w: usize) -> u64 {
        let mut positions = 0;
        for percent in [95, 93, 97] {
            let col = w * percent / 100;
            for offset in [col, col.saturating_sub(1), (col + 1).min(w - 1)] {
                let i = y * self.words + word + offset / 64;
                let shift = offset % 64;
                positions |= if shift == 0 {
                    self.bits[i]
                } else {
                    (self.bits[i] >> shift) | (self.bits[i + 1] << (64 - shift))
                };
            }
        }
        positions
    }
}

// Compare the same normalized positions for every template. Bilinear sampling
// avoids favoring a different template merely because its native size is close
// to the displayed size.
fn work_bar_score(
    pixels: &[u8],
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    template: &Template,
) -> u32 {
    let mut error = 0u32;
    let mut nearest_error = 0u32;
    for row in 1..=8 {
        let py = row * (h - 1) / 9;
        let sy = py as f64 * (template.height - 1) as f64 / (h - 1) as f64;
        let y0 = sy as usize;
        let y1 = (y0 + 1).min(template.height - 1);
        let fy = sy - y0 as f64;
        for col in 1..=7 {
            let px = col * (w - 1) / 8;
            let sx = px as f64 * (template.width - 1) as f64 / (w - 1) as f64;
            let x0 = sx as usize;
            let x1 = (x0 + 1).min(template.width - 1);
            let fx = sx - x0 as f64;
            let target = ((y + py) * stride + x + px) * 4;
            let nearest =
                ((py * template.height / h) * template.width + px * template.width / w) * 4;
            for c in 0..3 {
                let p = |xx, yy| f64::from(template.pixels[(yy * template.width + xx) * 4 + c]);
                let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                error += u32::from(
                    pixels[target + c].abs_diff((top * (1.0 - fy) + bottom * fy).round() as u8),
                );
                nearest_error +=
                    u32::from(pixels[target + c].abs_diff(template.pixels[nearest + c]));
            }
        }
    }
    error.min(nearest_error) / 168
}

fn find_work_bars(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    let gold_rows = GoldRows::new(pixels, width, height);
    let mut candidates = Vec::new();
    for template in TEMPLATES
        .iter()
        .filter(|template| template.kind == IconKind::WorkBarEmpty)
    {
        let badge = badges::Badge {
            kind: template.kind,
            width: template.width,
            height: template.height,
            pixels: template.pixels,
            sizes: template.widths,
        };
        for &icon_width in template.widths {
            let icon_height = (icon_width * template.height + template.width / 2) / template.width;
            if icon_width > width || icon_height > height {
                continue;
            }
            let coarse = badges::probes(&badge, icon_width, icon_height, 6, 7);
            let fine = badges::probes(&badge, icon_width, icon_height, 12, 15);
            let exact_fine = samples(template, icon_width, icon_height, 12, 15);
            let max_x = width - icon_width;
            let max_y = height - icon_height;
            for y in (0..=max_y).step_by(4) {
                for word in 0..=max_x / 64 {
                    let mut positions =
                        gold_rows.rim_positions(y + icon_height / 2, word, icon_width)
                            & 0x1111_1111_1111_1111;
                    while positions != 0 {
                        let x = word * 64 + positions.trailing_zeros() as usize;
                        positions &= positions - 1;
                        if x > max_x || badges::score(pixels, width, x, y, &coarse, 48) == u32::MAX
                        {
                            continue;
                        }
                        let mut best = None;
                        for yy in y.saturating_sub(2)..=(y + 2).min(max_y) {
                            for xx in x.saturating_sub(2)..=(x + 2).min(max_x) {
                                let exact = difference(pixels, width, xx, yy, &exact_fine, 22);
                                let score = if exact != u32::MAX {
                                    exact
                                } else {
                                    badges::score(pixels, width, xx, yy, &fine, 18)
                                        .saturating_add(5)
                                };
                                if score != u32::MAX && best.is_none_or(|(old, _, _)| score < old) {
                                    best = Some((score, xx, yy));
                                }
                            }
                        }
                        if let Some((score, x, y)) = best {
                            candidates.push((
                                score,
                                IconMatch {
                                    kind: template.kind,
                                    x,
                                    y,
                                    width: icon_width,
                                    height: icon_height,
                                },
                            ));
                        }
                    }
                }
            }
        }
    }
    candidates.sort_unstable_by_key(|(score, _)| *score);
    let mut matches = Vec::new();
    for (_, mut candidate) in candidates {
        if !matches.iter().any(|&found| overlaps(candidate, found)) {
            let mut best_score = u32::MAX;
            let mut best_geometry = candidate;
            for template in TEMPLATES
                .iter()
                .filter(|template| template.kind == IconKind::WorkBarEmpty)
            {
                for w in candidate.width * 85 / 100..=candidate.width * 115 / 100 {
                    let h = (w * template.height + template.width / 2) / template.width;
                    if w < 2 || h < 2 || w > width || h > height {
                        continue;
                    }
                    let center_y = candidate
                        .y
                        .saturating_add(candidate.height / 2)
                        .saturating_sub(h / 2);
                    let center_x = candidate
                        .x
                        .saturating_add(candidate.width / 2)
                        .saturating_sub(w / 2);
                    for y in center_y.saturating_sub(2)..=center_y.saturating_add(2).min(height - h)
                    {
                        for x in
                            center_x.saturating_sub(2)..=center_x.saturating_add(2).min(width - w)
                        {
                            let score = work_bar_score(pixels, width, x, y, w, h, template);
                            if score < best_score {
                                best_score = score;
                                candidate.kind = template.kind;
                                best_geometry = IconMatch {
                                    kind: template.kind,
                                    x,
                                    y,
                                    width: w,
                                    height: h,
                                };
                            }
                        }
                    }
                }
            }
            if best_geometry.width.abs_diff(candidate.width) > 3
                || best_geometry.x.abs_diff(candidate.x) > 2
                || best_geometry.y.abs_diff(candidate.y) > 2
            {
                candidate = best_geometry;
            }
            matches.push(candidate);
            if matches.len() == 32 {
                break;
            }
        }
    }
    matches
}

fn find_work_bars_with_completion(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    let marks = find_work_bars(pixels, width, height);
    with_completed(pixels, width, height, marks)
}

fn with_completed(
    pixels: &[u8],
    width: usize,
    height: usize,
    mut marks: Vec<IconMatch>,
) -> Vec<IconMatch> {
    for complete in badges::find(pixels, width, height, IconKind::WorkBarComplete) {
        marks.retain(|mark| {
            mark.kind != IconKind::WorkBarEmpty || !badges::belongs_to(*mark, complete)
        });
        marks.push(complete);
    }
    marks
}

/// Find empty work bars using all supported templates.
pub fn find_empty_work_bar_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    find_work_bars(pixels, width, height)
}

/// Find completion badges on a supplied frame or crop.
pub fn find_completed_work_bar_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::WorkBarComplete)
}

/// Search a known completion badge width while the UI scale is stable.
pub fn find_completed_work_bar_icons_at_width(
    pixels: &[u8],
    width: usize,
    height: usize,
    badge_width: usize,
) -> Vec<IconMatch> {
    badges::find_complete_at_width(pixels, width, height, badge_width)
}

/// Whether a completion badge belongs to an empty work bar at this location.
pub fn completion_belongs_to_work_bar(empty: IconMatch, complete: IconMatch) -> bool {
    badges::belongs_to(empty, complete)
}

/// Find resource collection actions on a supplied frame.
pub fn find_collect_resource_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::CollectResourceAction)
}

/// Find the faction banner label on a supplied frame.
pub fn find_faction_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Faction)
}

/// Find the general manufacture emblem in a supplied frame or crop.
pub fn find_general_manufacture_icons(
    pixels: &[u8],
    width: usize,
    height: usize,
) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::GeneralManufacture)
}

/// Find the deception watch title in a supplied frame or crop.
pub fn find_deception_watch_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    titles::find(pixels, width, height)
}

/// Find the Sixfold Power item title in a supplied frame or crop.
pub fn find_sixfold_power_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    titles::find_power(pixels, width, height)
}

/// Find the back button in a supplied frame or crop.
pub fn find_back_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Back)
}

/// Find close buttons in a supplied frame or crop.
pub fn find_close_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Close)
}

/// Find reconnect buttons in a supplied frame or crop.
pub fn find_reconnect_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Reconnect)
}

/// Find manufacture buttons in a supplied frame or crop.
pub fn find_manufacture_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Manufacture)
}

/// Find manufacture buttons when the war heading is present in the supplied region.
pub fn find_war_manufacture_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find_war_manufacture(pixels, width, height)
}

/// Find submit buttons in the war interface.
pub fn find_war_submit_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find_war_submit(pixels, width, height)
}

/// Find submit buttons in a supplied frame or crop.
pub fn find_submit_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Submit)
}

/// Find the war emblem and its action buttons in one region capture.
pub fn find_war_region_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find_war_region(pixels, width, height)
}

/// Find the war faction emblem in a supplied region.
pub fn find_war_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::War)
}

/// Find shop order headings in a supplied frame or crop.
pub fn find_shop_orders_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::ShopOrders)
}

/// Find the town navigation button in a supplied frame or crop.
pub fn find_go_town_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::GoTown)
}

/// Find the manufacture execution button with its keyboard hint.
pub fn find_manufacture_execute_icons(
    pixels: &[u8],
    width: usize,
    height: usize,
) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::ManufactureExecute)
}

/// Find manufacture buttons with a diamond icon.
pub fn find_manufacture_diamond_icons(
    pixels: &[u8],
    width: usize,
    height: usize,
) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::ManufactureDiamond)
}

/// Find leave buttons in a supplied frame or crop.
pub fn find_leave_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    badges::find(pixels, width, height, IconKind::Leave)
}

/// Verify a tracked work bar in a small crop. Coordinates are crop-relative.
pub fn verify_work_bar_at(pixels: &[u8], width: usize, height: usize, previous: IconMatch) -> bool {
    if matches!(
        previous.kind,
        IconKind::DeceptionWatch | IconKind::SixfoldPower
    ) {
        return titles::verify(pixels, width, height, previous);
    }
    if matches!(
        previous.kind,
        IconKind::WorkBarComplete
            | IconKind::CollectResourceAction
            | IconKind::Faction
            | IconKind::Back
            | IconKind::Close
            | IconKind::Reconnect
            | IconKind::Manufacture
            | IconKind::ShopOrders
            | IconKind::GoTown
            | IconKind::ManufactureExecute
            | IconKind::ManufactureDiamond
            | IconKind::WarManufacture
            | IconKind::WarSubmit
            | IconKind::Submit
            | IconKind::War
            | IconKind::Leave
            | IconKind::GeneralManufacture
    ) {
        return badges::verify(pixels, width, height, previous);
    }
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
        || previous.kind != IconKind::WorkBarEmpty
    {
        return false;
    }
    let templates: Vec<_> = TEMPLATES
        .iter()
        .filter(|template| template.kind == IconKind::WorkBarEmpty)
        .map(|template| {
            let badge = badges::Badge {
                kind: template.kind,
                width: template.width,
                height: template.height,
                pixels: template.pixels,
                sizes: template.widths,
            };
            (
                template,
                samples(template, previous.width, previous.height, 12, 15),
                badges::probes(&badge, previous.width, previous.height, 12, 15),
            )
        })
        .collect();
    let classify = |x, y| {
        if !templates.iter().any(|(_, fine, scaled)| {
            difference(pixels, width, x, y, fine, 22) != u32::MAX
                || badges::score(pixels, width, x, y, scaled, 18) != u32::MAX
        }) {
            return None;
        }
        templates
            .iter()
            .map(|(template, _, _)| {
                (
                    work_bar_score(
                        pixels,
                        width,
                        x,
                        y,
                        previous.width,
                        previous.height,
                        template,
                    ),
                    template.kind,
                )
            })
            .min_by_key(|(score, _)| *score)
    };
    let mut best = classify(previous.x, previous.y);
    if best.is_some_and(|(score, _)| score <= 2) {
        return best.is_some_and(|(_, kind)| kind == previous.kind);
    }
    let max_x = width - previous.width;
    let max_y = height - previous.height;
    for y in previous.y.saturating_sub(2)..=previous.y.saturating_add(2).min(max_y) {
        for x in previous.x.saturating_sub(2)..=previous.x.saturating_add(2).min(max_x) {
            if let Some(candidate) = classify(x, y)
                && best.is_none_or(|(score, _)| candidate.0 < score)
            {
                best = Some(candidate);
            }
        }
    }
    best.is_some_and(|(_, kind)| kind == previous.kind)
}

#[derive(Clone, Copy)]
struct ResourceCandidate {
    cx: usize,
    cy: usize,
    width: usize,
    score: u32,
}

// Both resource buttons have the same gold rim. Search for that rim once, then
// compare the arrow against both templates at the refined position and scale.
const RIM_POINTS: [(usize, usize); 8] = [
    (50, 15),
    (50, 85),
    (15, 50),
    (85, 50),
    (25, 25),
    (75, 25),
    (25, 75),
    (75, 75),
];
const RESOURCE_WIDTHS: [usize; 12] = [30, 36, 43, 51, 61, 72, 86, 102, 121, 144, 171, 203];

fn is_gold(pixel: &[u8]) -> bool {
    let (b, g, r) = (
        u16::from(pixel[0]),
        u16::from(pixel[1]),
        u16::from(pixel[2]),
    );
    r >= 150 && g >= 100 && r >= b + 60 && g >= b + 35
}

fn resource_height(width: usize) -> usize {
    (width * 9 + 5) / 10
}

fn rim_score(pixels: &[u8], stride: usize, left: usize, top: usize, width: usize) -> Option<u32> {
    let height = resource_height(width);
    let mut hits = 0;
    for (index, (x, y)) in RIM_POINTS.into_iter().enumerate() {
        let i = ((top + y * height / 100) * stride + left + x * width / 100) * 4;
        hits += u32::from(is_gold(&pixels[i..i + 3]));
        if hits + ((7 - index) as u32) < 7 {
            return None;
        }
    }
    if hits < 7 {
        return None;
    }
    // The button's arrow is grey, unlike the yellow rim.
    let center = ((top + height / 2) * stride + left + width / 2) * 4;
    let p = &pixels[center..center + 3];
    if p[0].abs_diff(p[2]) > 65 || p[1].abs_diff(p[2]) > 60 {
        return None;
    }
    Some(8 - hits)
}

fn resource_score(
    pixels: &[u8],
    stride: usize,
    cx: usize,
    cy: usize,
    width: usize,
    template: &Template,
) -> Option<(u32, IconMatch)> {
    let height = (width * template.height + template.width / 2) / template.width;
    let left = cx.checked_sub(width / 2)?;
    let top = cy.checked_sub(height / 2)?;
    if left.checked_add(width)? > stride || top.checked_add(height)? > pixels.len() / 4 / stride {
        return None;
    }
    let mut error = 0u32;
    let mut count = 0;
    // Ignore the cropped corners and give the arrow more weight than the shared rim.
    for sy in 1..16 {
        for sx in 1..16 {
            let dx = sx as i32 - 8;
            let dy = sy as i32 - 8;
            if dx * dx + dy * dy > 49 {
                continue;
            }
            let tx = sx * template.width / 16;
            let ty = sy * template.height / 16;
            let source = (ty * template.width + tx) * 4;
            let dest = ((top + sy * height / 16) * stride + left + sx * width / 16) * 4;
            let weight = if dx.abs() <= 4 && dy.abs() <= 4 { 3 } else { 1 };
            for channel in 0..3 {
                error +=
                    u32::from(pixels[dest + channel].abs_diff(template.pixels[source + channel]))
                        * weight;
            }
            count += 3 * weight;
        }
    }
    Some((
        error / count,
        IconMatch {
            kind: template.kind,
            x: left,
            y: top,
            width,
            height,
        },
    ))
}

/// Recheck a tracked resource button in a cropped BGRA frame.
/// `previous` is expressed in the crop's coordinates. The button may have
/// switched between expanded and closed since the previous frame.
pub fn classify_resource_at(
    pixels: &[u8],
    width: usize,
    height: usize,
    previous: IconMatch,
) -> Option<IconMatch> {
    if width == 0
        || width.checked_mul(height)?.checked_mul(4)? != pixels.len()
        || previous.width == 0
        || previous.height == 0
        || previous.x.checked_add(previous.width)? > width
        || previous.y.checked_add(previous.height)? > height
    {
        return None;
    }
    let previous_template = match previous.kind {
        IconKind::WorkBarEmpty
        | IconKind::WorkBarComplete
        | IconKind::CollectResourceAction
        | IconKind::Faction
        | IconKind::Back
        | IconKind::Close
        | IconKind::Reconnect
        | IconKind::Manufacture
        | IconKind::ShopOrders
        | IconKind::GoTown
        | IconKind::ManufactureExecute
        | IconKind::ManufactureDiamond
        | IconKind::WarManufacture
        | IconKind::WarSubmit
        | IconKind::Submit
        | IconKind::War
        | IconKind::Leave
        | IconKind::DeceptionWatch
        | IconKind::SixfoldPower
        | IconKind::GeneralManufacture => {
            return None;
        }
        IconKind::CollectResourcesExpanded => &TEMPLATES[1],
        IconKind::CollectResourcesClosed => &TEMPLATES[2],
    };
    let cx = previous.x + previous.width / 2;
    let cy = previous.y + previous.height / 2;
    let target_width = |template: &Template| {
        previous
            .width
            .checked_mul(template.width)?
            .checked_add(previous_template.width / 2)
            .map(|n| n / previous_template.width)
    };
    let classify = |radius: usize| {
        let mut scores: [Option<(u32, IconMatch)>; 2] = [None, None];
        for (i, template) in TEMPLATES[1..3].iter().enumerate() {
            let nominal = target_width(template)?;
            for size in nominal.saturating_sub(radius).max(1)..=nominal.saturating_add(radius) {
                for y in cy.saturating_sub(radius.min(2))..=cy.saturating_add(radius.min(2)) {
                    for x in cx.saturating_sub(radius.min(2))..=cx.saturating_add(radius.min(2)) {
                        if let Some((score, mark)) =
                            resource_score(pixels, width, x, y, size, template)
                            && scores[i].is_none_or(|(best, _)| score < best)
                        {
                            scores[i] = Some((score, mark));
                        }
                    }
                }
            }
        }
        let [(a, ma), (b, mb)] = [scores[0]?, scores[1]?];
        let (score, other, mark) = if a <= b { (a, b, ma) } else { (b, a, mb) };
        (score <= 32 && other.saturating_sub(score) >= 2).then_some(mark)
    };
    // Most frames retain the same button center and scale. Search nearby only
    // when the direct comparison is inconclusive.
    classify(0).or_else(|| classify(2))
}

fn find_resources(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    let mut candidates = Vec::new();
    for size in RESOURCE_WIDTHS {
        let h = resource_height(size);
        if size > width || h > height {
            continue;
        }
        for top in (0..=height - h).step_by(4) {
            for left in (0..=width - size).step_by(4) {
                if rim_score(pixels, width, left, top, size).is_some() {
                    let cx = left + size / 2;
                    let cy = top + h / 2;
                    let score = TEMPLATES[1..3]
                        .iter()
                        .filter_map(|t| {
                            resource_score(pixels, width, cx, cy, size, t).map(|(score, _)| score)
                        })
                        .min();
                    if let Some(score) = score {
                        candidates.push(ResourceCandidate {
                            cx,
                            cy,
                            width: size,
                            score,
                        });
                    }
                }
            }
        }
    }
    candidates.sort_unstable_by_key(|c| c.score);
    let mut seeds: Vec<ResourceCandidate> = Vec::new();
    for candidate in candidates {
        if !seeds.iter().any(|s| {
            s.cx.abs_diff(candidate.cx) < s.width.min(candidate.width) / 3
                && s.cy.abs_diff(candidate.cy) < s.width.min(candidate.width) / 3
        }) {
            seeds.push(candidate);
        }
        if seeds.len() >= 128 {
            break;
        }
    }
    let mut matches = Vec::new();
    for seed in seeds {
        let mut best: Option<(u32, IconMatch, u32)> = None;
        for size in
            (seed.width.saturating_sub(seed.width / 8)..=seed.width + seed.width / 8).step_by(3)
        {
            for cy in seed.cy.saturating_sub(3)..=seed.cy + 3 {
                for cx in seed.cx.saturating_sub(3)..=seed.cx + 3 {
                    let a = resource_score(pixels, width, cx, cy, size, &TEMPLATES[1]);
                    let b = resource_score(pixels, width, cx, cy, size, &TEMPLATES[2]);
                    if let (Some((sa, ma)), Some((sb, mb))) = (a, b) {
                        let (score, mark, other) =
                            if sa <= sb { (sa, ma, sb) } else { (sb, mb, sa) };
                        if best.is_none_or(|(old, _, _)| score < old) {
                            best = Some((score, mark, other));
                        }
                    }
                }
            }
        }
        if let Some((_, mark, _)) = best {
            let cx = mark.x + mark.width / 2;
            let cy = mark.y + mark.height / 2;
            for size in mark.width.saturating_sub(3)..=mark.width + 3 {
                for y in cy.saturating_sub(2)..=cy + 2 {
                    for x in cx.saturating_sub(2)..=cx + 2 {
                        let a = resource_score(pixels, width, x, y, size, &TEMPLATES[1]);
                        let b = resource_score(pixels, width, x, y, size, &TEMPLATES[2]);
                        if let (Some((sa, ma)), Some((sb, mb))) = (a, b) {
                            let (score, mark, other) =
                                if sa <= sb { (sa, ma, sb) } else { (sb, mb, sa) };
                            if best.is_none_or(|(old, _, _)| score < old) {
                                best = Some((score, mark, other));
                            }
                        }
                    }
                }
            }
        }
        if let Some((score, mark, other)) = best
            && score <= 32
            && other.saturating_sub(score) >= 2
            && !matches.iter().any(|&m| overlaps(m, mark))
        {
            matches.push(mark);
        }
    }
    matches
}

fn valid_frame(pixels: &[u8], width: usize, height: usize) -> bool {
    width > 0
        && height > 0
        && width
            .checked_mul(height)
            .and_then(|size| size.checked_mul(4))
            == Some(pixels.len())
}

/// Find empty and completed work bars in a top-down, tightly packed BGRA frame.
pub fn find_work_bar_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    find_work_bars_with_completion(pixels, width, height)
}

/// Find resource icons in a top-down, tightly packed BGRA frame.
/// Coordinates are relative to the supplied frame, including when it is a crop.
pub fn find_resource_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if !valid_frame(pixels, width, height) {
        return Vec::new();
    }
    let mut matches = find_resources(pixels, width, height);
    matches.truncate(32);
    matches
}

/// Find the supplied icons in a top-down, tightly packed BGRA image.
pub fn find_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    let mut matches = find_work_bar_icons(pixels, width, height);
    for mark in find_collect_resource_icons(pixels, width, height)
        .into_iter()
        .chain(find_faction_icons(pixels, width, height))
        .chain(find_general_manufacture_icons(pixels, width, height))
        .chain(find_deception_watch_icons(pixels, width, height))
        .chain(find_sixfold_power_icons(pixels, width, height))
        .chain(find_back_icons(pixels, width, height))
        .chain(find_close_icons(pixels, width, height))
        .chain(find_reconnect_icons(pixels, width, height))
        .chain(find_manufacture_execute_icons(pixels, width, height))
        .chain(find_manufacture_diamond_icons(pixels, width, height))
        .chain(find_war_region_icons(pixels, width, height))
        .chain(find_submit_icons(pixels, width, height))
        .chain(find_leave_icons(pixels, width, height))
        .chain(find_manufacture_icons(pixels, width, height))
        .chain(find_shop_orders_icons(pixels, width, height))
        .chain(find_go_town_icons(pixels, width, height))
    {
        if matches.len() >= 32 {
            break;
        }
        if !matches.iter().any(|&m| overlaps(m, mark)) {
            matches.push(mark);
        }
    }
    for mark in find_resource_icons(pixels, width, height) {
        if matches.len() >= 32 {
            break;
        }
        if !matches.iter().any(|&m| overlaps(m, mark)) {
            matches.push(mark);
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    #[test]
    fn detects_and_keeps_general_work_bars_at_different_pixel_offsets() {
        for template in TEMPLATES
            .iter()
            .filter(|t| t.kind == IconKind::WorkBarEmpty)
        {
            for offset in 0..4 {
                let (width, height) = (280, 230);
                let (left, top) = (19 + offset, 23 + (3 - offset));
                let mut frame = vec![48; width * height * 4];
                for y in 0..template.height {
                    let src = y * template.width * 4;
                    let dst = ((top + y) * width + left) * 4;
                    frame[dst..dst + template.width * 4]
                        .copy_from_slice(&template.pixels[src..src + template.width * 4]);
                }
                let found = find_empty_work_bar_icons(&frame, width, height);
                let mark = found
                    .iter()
                    .find(|m| m.x.abs_diff(left) <= 3 && m.y.abs_diff(top) <= 3)
                    .unwrap_or_else(|| {
                        panic!(
                            "template={} offset={offset} found={found:?}",
                            template.width
                        )
                    });
                assert!(verify_work_bar_at(&frame, width, height, *mark), "{mark:?}");
            }
        }
    }
    use super::*;

    #[test]
    fn verifies_tracked_work_bars_and_rejects_disappearance() {
        for template in TEMPLATES
            .iter()
            .filter(|template| template.kind == IconKind::WorkBarEmpty)
        {
            let width = template.width + 6;
            let height = template.height + 6;
            let mut crop = vec![32; width * height * 4];
            for y in 0..template.height {
                let src = y * template.width * 4;
                let dst = ((y + 3) * width + 3) * 4;
                crop[dst..dst + template.width * 4]
                    .copy_from_slice(&template.pixels[src..src + template.width * 4]);
            }
            let mark = IconMatch {
                kind: template.kind,
                x: 3,
                y: 3,
                width: template.width,
                height: template.height,
            };
            assert!(verify_work_bar_at(&crop, width, height, mark));
            assert!(verify_work_bar_at(
                &crop,
                width,
                height,
                IconMatch { x: 2, y: 4, ..mark }
            ));
            crop.fill(32);
            assert!(!verify_work_bar_at(&crop, width, height, mark));
            assert!(!verify_work_bar_at(
                &crop,
                width,
                height,
                IconMatch {
                    x: usize::MAX,
                    ..mark
                }
            ));
        }
    }

    #[test]
    fn verifies_discovered_work_bars_at_scaled_sizes() {
        for (template, displayed_width) in [
            (&TEMPLATES[0], 123),
            (&TEMPLATES[4], 83),
            (&TEMPLATES[5], 69),
            (&TEMPLATES[3], 107),
        ] {
            let displayed_height =
                (displayed_width * template.height + template.width / 2) / template.width;
            let (width, height) = (320, 240);
            let (left, top) = (31, 37);
            let mut frame = vec![32; width * height * 4];
            for y in 0..displayed_height {
                for x in 0..displayed_width {
                    let sx = x as f64 * (template.width - 1) as f64 / (displayed_width - 1) as f64;
                    let sy =
                        y as f64 * (template.height - 1) as f64 / (displayed_height - 1) as f64;
                    let (x0, y0) = (sx as usize, sy as usize);
                    let (x1, y1) = (
                        (x0 + 1).min(template.width - 1),
                        (y0 + 1).min(template.height - 1),
                    );
                    let (fx, fy) = (sx - x0 as f64, sy - y0 as f64);
                    let dst = ((top + y) * width + left + x) * 4;
                    for c in 0..3 {
                        let p =
                            |xx, yy| f64::from(template.pixels[(yy * template.width + xx) * 4 + c]);
                        let upper = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
                        let lower = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
                        frame[dst + c] = (upper * (1.0 - fy) + lower * fy).round() as u8;
                    }
                }
            }
            let found = find_empty_work_bar_icons(&frame, width, height);
            assert_eq!(found.len(), 1, "{displayed_width}: {found:?}");
            let mark = found[0];
            let crop_width = mark.width + 6;
            let crop_height = mark.height + 6;
            let mut crop = vec![0; crop_width * crop_height * 4];
            for y in 0..crop_height {
                let src = ((mark.y - 3 + y) * width + mark.x - 3) * 4;
                let dst = y * crop_width * 4;
                crop[dst..dst + crop_width * 4].copy_from_slice(&frame[src..src + crop_width * 4]);
            }
            let relative = IconMatch { x: 3, y: 3, ..mark };
            assert!(
                verify_work_bar_at(&crop, crop_width, crop_height, relative),
                "{mark:?}"
            );
            crop.fill(32);
            assert!(!verify_work_bar_at(
                &crop,
                crop_width,
                crop_height,
                relative
            ));
        }
    }

    fn resource_crop(
        template: &Template,
        size: usize,
        cx: usize,
        cy: usize,
    ) -> (Vec<u8>, IconMatch) {
        let (width, height) = (220, 200);
        let h = (size * template.height + template.width / 2) / template.width;
        let left = cx - size / 2;
        let top = cy - h / 2;
        let mut image = vec![32; width * height * 4];
        for y in 0..h {
            for x in 0..size {
                let source =
                    ((y * template.height / h) * template.width + x * template.width / size) * 4;
                let dest = ((top + y) * width + left + x) * 4;
                image[dest..dest + 4].copy_from_slice(&template.pixels[source..source + 4]);
            }
        }
        (
            image,
            IconMatch {
                kind: template.kind,
                x: left,
                y: top,
                width: size,
                height: h,
            },
        )
    }

    #[test]
    fn reclassifies_resource_buttons_in_both_directions_at_multiple_scales() {
        for (old, new) in [
            (&TEMPLATES[1], &TEMPLATES[2]),
            (&TEMPLATES[2], &TEMPLATES[1]),
        ] {
            for old_width in [43, 61, 96] {
                let (_, previous) = resource_crop(old, old_width, 100, 90);
                let new_width = (old_width * new.width + old.width / 2) / old.width;
                let (image, expected) = resource_crop(new, new_width, 101, 89);
                let found = classify_resource_at(&image, 220, 200, previous).unwrap();
                assert_eq!(found.kind, expected.kind);
                assert!(
                    found.x.abs_diff(expected.x) <= 2
                        && found.y.abs_diff(expected.y) <= 2
                        && found.width.abs_diff(expected.width) <= 2,
                    "{found:?} vs {expected:?}"
                );
            }
        }
    }
    #[test]
    fn rejects_missing_invalid_and_non_resource_crops() {
        let (_, previous) = resource_crop(&TEMPLATES[1], 61, 100, 90);
        assert!(classify_resource_at(&vec![32; 220 * 200 * 4], 220, 200, previous).is_none());
        assert!(classify_resource_at(&[0; 4], 220, 200, previous).is_none());
        assert!(classify_resource_at(&[], usize::MAX, 2, previous).is_none());
        let (image, mut tool) = resource_crop(&TEMPLATES[1], 61, 100, 90);
        tool.kind = IconKind::WorkBarEmpty;
        assert!(classify_resource_at(&image, 220, 200, tool).is_none());
        tool.kind = IconKind::CollectResourcesExpanded;
        tool.x = usize::MAX;
        assert!(classify_resource_at(&image, 220, 200, tool).is_none());
    }

    fn scene(positions: &[(usize, usize, usize)]) -> Vec<u8> {
        let mut image = vec![24; 420 * 260 * 4];
        for &(left, top, width) in positions {
            let height = (width * TEMPLATE_HEIGHT + TEMPLATE_WIDTH / 2) / TEMPLATE_WIDTH;
            for y in 0..height {
                for x in 0..width {
                    let src = ((y * TEMPLATE_HEIGHT / height) * TEMPLATE_WIDTH
                        + x * TEMPLATE_WIDTH / width)
                        * 4;
                    let dst = ((top + y) * 420 + left + x) * 4;
                    image[dst..dst + 4].copy_from_slice(&TEMPLATE[src..src + 4]);
                }
            }
        }
        image
    }

    #[test]
    fn finds_multiple_icons_at_different_sizes() {
        let image = scene(&[(13, 19, 123), (225, 52, 92)]);
        let matches = find_icons(&image, 420, 260);
        assert_eq!(matches.len(), 2, "{matches:?}");
        assert!(matches.contains(&IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 13,
            y: 19,
            width: 123,
            height: 152
        }));
        assert!(
            matches.contains(&IconMatch {
                kind: IconKind::WorkBarEmpty,
                x: 225,
                y: 52,
                width: 92,
                height: 114
            }),
            "{matches:?}"
        );
    }

    #[test]
    fn distinguishes_scaled_work_bars() {
        for (template, sizes) in [
            (&TEMPLATES[0], [92, 123, 160]),
            (&TEMPLATES[3], [89, 119, 155]),
        ] {
            for width in sizes {
                let height = (width * template.height + template.width / 2) / template.width;
                let (frame_width, frame_height, left, top) = (300, 260, 33, 35);
                let mut frame = vec![32; frame_width * frame_height * 4];
                for y in 0..height {
                    for x in 0..width {
                        let src = ((y * template.height / height) * template.width
                            + x * template.width / width)
                            * 4;
                        let dest = ((top + y) * frame_width + left + x) * 4;
                        frame[dest..dest + 4].copy_from_slice(&template.pixels[src..src + 4]);
                    }
                }
                let found = find_work_bar_icons(&frame, frame_width, frame_height);
                assert_eq!(found.len(), 1, "{width}: {found:?}");
                assert_eq!(found[0].kind, template.kind, "{width}: {found:?}");
            }
        }
    }

    #[test]
    fn recognizes_small_general_work_bar_with_other_work_bars() {
        let small = &TEMPLATES[4];
        let found = find_work_bar_icons(small.pixels, small.width, small.height);
        assert_eq!(
            found,
            vec![IconMatch {
                kind: IconKind::WorkBarEmpty,
                x: 0,
                y: 0,
                width: small.width,
                height: small.height,
            }]
        );

        let (width, height) = (500, 240);
        let mut frame = vec![32; width * height * 4];
        let placements = [
            (&TEMPLATES[0], 15, 25),
            (small, 165, 33),
            (&TEMPLATES[3], 310, 28),
        ];
        for (template, left, top) in placements {
            for y in 0..template.height {
                let src = y * template.width * 4;
                let dest = ((top + y) * width + left) * 4;
                frame[dest..dest + template.width * 4]
                    .copy_from_slice(&template.pixels[src..src + template.width * 4]);
            }
        }
        let found = find_work_bar_icons(&frame, width, height);
        assert_eq!(found.len(), 3, "{found:?}");
        for (template, left, top) in placements {
            assert!(
                found.iter().any(|mark| mark.kind == template.kind
                    && mark.x.abs_diff(left) <= 2
                    && mark.y.abs_diff(top) <= 2
                    && mark.width.abs_diff(template.width) <= 2),
                "{found:?}"
            );
        }
    }

    #[test]
    fn recognizes_compact_general_work_bar_in_screenshots() {
        let compact = &TEMPLATES[5];
        assert_eq!(
            find_work_bar_icons(compact.pixels, compact.width, compact.height),
            vec![IconMatch {
                kind: IconKind::WorkBarEmpty,
                x: 0,
                y: 0,
                width: 73,
                height: 91,
            }]
        );

        for (left, top) in [(32, 32), (33, 35), (35, 34), (36, 36)] {
            let (width, height) = (240, 240);
            let mut frame = vec![32; width * height * 4];
            for y in 0..compact.height {
                let src = y * compact.width * 4;
                let dst = ((top + y) * width + left) * 4;
                frame[dst..dst + compact.width * 4]
                    .copy_from_slice(&compact.pixels[src..src + compact.width * 4]);
            }
            let found = find_work_bar_icons(&frame, width, height);
            assert_eq!(found.len(), 1, "{left},{top}: {found:?}");
            assert_eq!(found[0].kind, IconKind::WorkBarEmpty);
            assert!(found[0].x.abs_diff(left) <= 2 && found[0].y.abs_diff(top) <= 2);
        }
    }

    #[test]
    fn recognizes_all_empty_work_bar_variants_at_scale() {
        let (width, height) = (580, 260);
        let placements = [
            (&TEMPLATES[0], 123, 12, 18),
            (&TEMPLATES[4], 83, 160, 28),
            (&TEMPLATES[5], 73, 275, 39),
            (&TEMPLATES[3], 119, 410, 25),
        ];
        let mut frame = vec![32; width * height * 4];
        for (template, size, left, top) in placements {
            let h = (size * template.height + template.width / 2) / template.width;
            for y in 0..h {
                for x in 0..size {
                    let src = ((y * template.height / h) * template.width
                        + x * template.width / size)
                        * 4;
                    let dst = ((top + y) * width + left + x) * 4;
                    frame[dst..dst + 4].copy_from_slice(&template.pixels[src..src + 4]);
                }
            }
        }
        let found = find_work_bar_icons(&frame, width, height);
        assert_eq!(found.len(), placements.len(), "{found:?}");
        for (template, size, left, top) in placements {
            assert!(
                found.iter().any(|mark| mark.kind == template.kind
                    && mark.x.abs_diff(left) <= 2
                    && mark.y.abs_diff(top) <= 2
                    && mark.width.abs_diff(size) <= 2),
                "{found:?}"
            );
        }
    }

    #[test]
    fn rejects_empty_and_invalid_frames() {
        assert!(find_icons(&vec![24; 420 * 260 * 4], 420, 260).is_empty());
        assert!(find_icons(&[0; 4], usize::MAX, 2).is_empty());
        assert!(find_icons(&[0; 4], 123, 152).is_empty());
        for (pixels, width, height) in [
            (&[0; 4][..], 123, 152),
            (&[][..], usize::MAX, 2),
            (&[][..], 0, 4),
        ] {
            assert!(find_work_bar_icons(pixels, width, height).is_empty());
            assert!(find_resource_icons(pixels, width, height).is_empty());
        }
    }

    #[test]
    fn scans_tool_and_resource_frames_independently_with_crop_relative_coordinates() {
        let mut image = scene(&[(13, 19, 123)]);
        for (template, left, top) in [(&TEMPLATES[1], 225, 52), (&TEMPLATES[2], 325, 110)] {
            for y in 0..template.height {
                let source = y * template.width * 4;
                let dest = ((top + y) * 420 + left) * 4;
                image[dest..dest + template.width * 4]
                    .copy_from_slice(&template.pixels[source..source + template.width * 4]);
            }
        }
        let tools = find_work_bar_icons(&image, 420, 260);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].kind, IconKind::WorkBarEmpty);
        assert_eq!((tools[0].x, tools[0].y), (13, 19));

        let mut crop = Vec::new();
        for y in 40..250 {
            let start = (y * 420 + 200) * 4;
            crop.extend_from_slice(&image[start..start + 210 * 4]);
        }
        let resources = find_resource_icons(&crop, 210, 210);
        assert_eq!(resources.len(), 2, "{resources:?}");
        assert!(resources.contains(&IconMatch {
            kind: IconKind::CollectResourcesExpanded,
            x: 25,
            y: 12,
            width: 61,
            height: 55,
        }));
        assert!(resources.contains(&IconMatch {
            kind: IconKind::CollectResourcesClosed,
            x: 125,
            y: 70,
            width: 64,
            height: 56,
        }));
        let mut tool_crop = Vec::new();
        for y in 0..190 {
            let start = y * 420 * 4;
            tool_crop.extend_from_slice(&image[start..start + 160 * 4]);
        }
        assert!(find_resource_icons(&tool_crop, 160, 190).is_empty());
    }

    #[test]
    fn finds_an_interpolated_icon_with_slight_brightness_change() {
        let mut image = vec![32; 420 * 260 * 4];
        let (left, top, width, height) = (17, 11, 141, 174);
        for y in 0..height {
            for x in 0..width {
                let sx = x as f64 * (TEMPLATE_WIDTH - 1) as f64 / (width - 1) as f64;
                let sy = y as f64 * (TEMPLATE_HEIGHT - 1) as f64 / (height - 1) as f64;
                let x0 = sx as usize;
                let y0 = sy as usize;
                let x1 = (x0 + 1).min(TEMPLATE_WIDTH - 1);
                let y1 = (y0 + 1).min(TEMPLATE_HEIGHT - 1);
                let fx = sx - x0 as f64;
                let fy = sy - y0 as f64;
                let dest = ((top + y) * 420 + left + x) * 4;
                for channel in 0..3 {
                    let pixel =
                        |px, py| f64::from(TEMPLATE[(py * TEMPLATE_WIDTH + px) * 4 + channel]);
                    let upper = pixel(x0, y0) * (1.0 - fx) + pixel(x1, y0) * fx;
                    let lower = pixel(x0, y1) * (1.0 - fx) + pixel(x1, y1) * fx;
                    image[dest + channel] =
                        ((upper * (1.0 - fy) + lower * fy) + 5.0).round().min(255.0) as u8;
                }
            }
        }
        let matches = find_icons(&image, 420, 260);
        assert!(
            matches.iter().any(|found| found.x.abs_diff(left) <= 2
                && found.y.abs_diff(top) <= 2
                && found.width.abs_diff(width) <= 2),
            "{matches:?}"
        );
    }

    #[test]
    fn identifies_resource_and_tool_icons_with_distinct_labels() {
        let mut image = scene(&[(13, 19, 123)]);
        for (template, left, top) in [(&TEMPLATES[1], 225, 52), (&TEMPLATES[2], 325, 110)] {
            for y in 0..template.height {
                let source = y * template.width * 4;
                let dest = ((top + y) * 420 + left) * 4;
                image[dest..dest + template.width * 4]
                    .copy_from_slice(&template.pixels[source..source + template.width * 4]);
            }
        }
        let matches = find_icons(&image, 420, 260);
        assert_eq!(matches.len(), 3, "{matches:?}");
        assert!(matches.contains(&IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 13,
            y: 19,
            width: 123,
            height: 152,
        }));
        assert!(matches.contains(&IconMatch {
            kind: IconKind::CollectResourcesExpanded,
            x: 225,
            y: 52,
            width: 61,
            height: 55,
        }));
        assert!(matches.contains(&IconMatch {
            kind: IconKind::CollectResourcesClosed,
            x: 325,
            y: 110,
            width: 64,
            height: 56,
        }));
        assert_eq!(IconKind::WorkBarEmpty.label(), "作業欄(空)");
        assert_eq!(IconKind::CollectResourcesExpanded.label(), "收資源(展開)");
        assert_eq!(IconKind::CollectResourcesClosed.label(), "收資源(關閉)");
    }

    #[test]
    fn identifies_both_resource_arrows_at_intermediate_sizes() {
        let (width, height) = (600, 180);
        let mut image = vec![32; width * height * 4];
        let mut expected = Vec::new();
        for (template, size, left, top) in [
            (&TEMPLATES[1], 52, 13, 17),
            (&TEMPLATES[2], 68, 120, 30),
            (&TEMPLATES[1], 87, 250, 41),
            (&TEMPLATES[2], 96, 420, 50),
        ] {
            let h = (size * template.height + template.width / 2) / template.width;
            for y in 0..h {
                for x in 0..size {
                    let src = ((y * template.height / h) * template.width
                        + x * template.width / size)
                        * 4;
                    let dest = ((top + y) * width + left + x) * 4;
                    image[dest..dest + 4].copy_from_slice(&template.pixels[src..src + 4]);
                }
            }
            expected.push((template.kind, left, top, size));
        }
        let matches = find_icons(&image, width, height);
        assert_eq!(matches.len(), expected.len(), "{matches:?}");
        for (kind, x, y, size) in expected {
            assert!(
                matches.iter().any(|m| m.kind == kind
                    && m.x.abs_diff(x) <= 3
                    && m.y.abs_diff(y) <= 3
                    && m.width.abs_diff(size) <= 6),
                "{matches:?}"
            );
        }
    }

    #[test]
    fn rejects_a_gold_button_without_a_resource_arrow() {
        let template = &TEMPLATES[1];
        let (width, height) = (220, 160);
        let mut image = vec![32; width * height * 4];
        for y in 0..template.height {
            for x in 0..template.width {
                let src = (y * template.width + x) * 4;
                let dest = ((30 + y) * width + 40 + x) * 4;
                let color = if (15..46).contains(&x) && (13..42).contains(&y) {
                    [20, 215, 255, 255]
                } else {
                    template.pixels[src..src + 4].try_into().unwrap()
                };
                image[dest..dest + 4].copy_from_slice(&color);
            }
        }
        assert!(find_icons(&image, width, height).is_empty());
    }
}
