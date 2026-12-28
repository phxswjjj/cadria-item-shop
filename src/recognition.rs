const TEMPLATE_WIDTH: usize = 123;
const TEMPLATE_HEIGHT: usize = 152;
const TEMPLATE: &[u8; TEMPLATE_WIDTH * TEMPLATE_HEIGHT * 4] =
    include_bytes!("../assets/tool-icon.bgra");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Tool,
    CollectResourcesExpanded,
    CollectResourcesClosed,
}

impl IconKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tool => "tool-icon.png",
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
        kind: IconKind::Tool,
        width: TEMPLATE_WIDTH,
        height: TEMPLATE_HEIGHT,
        pixels: TEMPLATE,
        widths: &[74, 92, 111, 123, 141, 160, 184, 215, 246],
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
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Find the supplied icons in a top-down, tightly packed BGRA image.
pub fn find_icons(pixels: &[u8], width: usize, height: usize) -> Vec<IconMatch> {
    if width
        .checked_mul(height)
        .and_then(|size| size.checked_mul(4))
        != Some(pixels.len())
    {
        return Vec::new();
    }

    let mut candidates = Vec::new();
    for template in TEMPLATES {
        for &icon_width in template.widths {
            let icon_height = (icon_width * template.height + template.width / 2) / template.width;
            if icon_width > width || icon_height > height {
                continue;
            }
            let coarse = samples(template, icon_width, icon_height, 5, 6);
            let fine = samples(template, icon_width, icon_height, 12, 15);
            let max_x = width - icon_width;
            let max_y = height - icon_height;
            for y in (0..=max_y).step_by(4) {
                for x in (0..=max_x).step_by(4) {
                    if difference(pixels, width, x, y, &coarse, 42) == u32::MAX {
                        continue;
                    }
                    let mut best = None;
                    for yy in y.saturating_sub(2)..=(y + 2).min(max_y) {
                        for xx in x.saturating_sub(2)..=(x + 2).min(max_x) {
                            let score = difference(pixels, width, xx, yy, &fine, 22);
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
    candidates.sort_unstable_by_key(|(score, _)| *score);
    let mut matches = Vec::new();
    for (_, candidate) in candidates {
        if !matches.iter().any(|&found| overlaps(candidate, found)) {
            matches.push(candidate);
            if matches.len() == 32 {
                break;
            }
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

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
            kind: IconKind::Tool,
            x: 13,
            y: 19,
            width: 123,
            height: 152
        }));
        assert!(
            matches.contains(&IconMatch {
                kind: IconKind::Tool,
                x: 225,
                y: 52,
                width: 92,
                height: 114
            }),
            "{matches:?}"
        );
    }

    #[test]
    fn rejects_empty_and_invalid_frames() {
        assert!(find_icons(&vec![24; 420 * 260 * 4], 420, 260).is_empty());
        assert!(find_icons(&[0; 4], usize::MAX, 2).is_empty());
        assert!(find_icons(&[0; 4], 123, 152).is_empty());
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
            kind: IconKind::Tool,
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
        assert_eq!(IconKind::Tool.label(), "tool-icon.png");
        assert_eq!(IconKind::CollectResourcesExpanded.label(), "收資源(展開)");
        assert_eq!(IconKind::CollectResourcesClosed.label(), "收資源(關閉)");
    }
}
