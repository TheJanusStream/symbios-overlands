//! A map of Berlin for a world on one of its squares (#2119): the city's
//! outline, the borough the square lies in, and the square itself. Drawn from
//! what is on board - nothing of a world that nobody has walked into yet is
//! asked of anybody.

use geodata::berlin::{Borough, Coverage};

use super::model::{Picture, Rgb, built, mix, shown};
use crate::seeded::{Blueprint, Quarter};

/// The middle of the city and how much of it is shown across (m).
const MIDDLE: [f64; 2] = [392_800.0, 5_819_300.0];
const ACROSS: f64 = 60_000.0;
/// Samples for each pixel, both ways.
const FINE: usize = 3;

const LAND: Rgb = [0.40, 0.39, 0.35];
const BORDER: Rgb = [0.27, 0.27, 0.25];
const INK: Rgb = [0.03, 0.035, 0.045];
const LIGHT: Rgb = [1.0, 0.93, 0.72];

/// The map for `quarter`, `width` pixels across and two thirds of that high.
pub(super) fn map(quarter: &Quarter, width: usize) -> Picture {
    let height = width * 2 / 3;
    let coverage = Coverage::berlin();
    let home = quarter.borough();
    let theme = Blueprint::Berlin(*quarter).scene().theme;
    let [_, roof] = built(theme);
    let ours = mix(roof, [1.0; 3], 0.12);
    let step = ACROSS / (width * FINE) as f64;
    let at = |x: usize, y: usize| {
        [
            MIDDLE[0] + (x as f64 - (width * FINE) as f64 * 0.5) * step,
            MIDDLE[1] - (y as f64 - (height * FINE) as f64 * 0.5) * step,
        ]
    };
    let within = |[e, n]: [f64; 2]| -> Option<Borough> { coverage.borough_at(e, n) };
    let (e, n) = quarter.square.centre();
    // A square of its true size is a speck: it is marked by one three times
    // as large, and a ring round that.
    let half = f64::from(quarter.square.size_m) * 1.1;
    let colour = |x: usize, y: usize| -> Option<Rgb> {
        let p = at(x, y);
        let off = (p[0] - e).abs().max((p[1] - n).abs());
        if off < half {
            return Some(LIGHT);
        }
        if off < half * 1.45 {
            return Some(INK);
        }
        let here = within(p)?;
        let edge = [[1, 0], [0, 1]].iter().any(|[dx, dy]| {
            within(at(x + dx * FINE, y + dy * FINE)).is_none_or(|next| next != here)
        });
        let ground = if Some(here) == home { ours } else { LAND };
        Some(if edge {
            mix(ground, BORDER, 0.7)
        } else {
            ground
        })
    };
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0f32; 3];
            let mut met = 0.0f32;
            for j in 0..FINE {
                for i in 0..FINE {
                    if let Some(c) = colour(x * FINE + i, y * FINE + j) {
                        (0..3).for_each(|k| sum[k] += c[k]);
                        met += 1.0;
                    }
                }
            }
            rgba.extend(sum.map(|c| shown(c / met.max(1.0))));
            rgba.push((met / (FINE * FINE) as f32 * 255.0 + 0.5) as u8);
        }
    }
    Picture {
        width,
        height,
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The city is on it with free ground round it, its square marked.
    #[test]
    fn the_map_shows_the_city_and_the_square() {
        for borough in Borough::ALL {
            let picture = map(&Quarter::drawn(5, Some(borough)), 120);
            assert_eq!(picture.rgba.len(), 120 * 80 * 4);
            let pixels = picture.rgba.as_chunks::<4>().0;
            let land = pixels.iter().filter(|p| p[3] > 200).count();
            assert!((1_500..7_000).contains(&land), "{borough:?}: {land}");
            let marked = pixels.iter().filter(|p| p[0] > 240 && p[3] == 255).count();
            assert!(marked >= 9, "{borough:?}: {marked}");
        }
    }
}
