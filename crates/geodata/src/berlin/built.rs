//! Where in Berlin houses stand: the share of every 250 m cell under
//! buildings (`built_table.rs`, generated), so that a seeded square is drawn
//! where there is a city to walk through, and its visitor looks at it.
//!
//! All of it is counted in whole square metres, so every platform and the
//! second reading in `tools/place_check.py` come to the same number.

use std::sync::OnceLock;

use super::built_table::ROWS;
use super::coverage_table::{CELL_M, COLS, ORIGIN_E, ORIGIN_N};

/// The middle of a step of the table, in hundredths of the ground.
const STEPS: [u8; 6] = [0, 5, 12, 21, 32, 48];

/// How much of Berlin's ground is built on, cell by cell.
#[derive(Debug)]
pub struct Built {
    /// Hundredths per cell, row-major from the south-west.
    cells: Vec<u8>,
}

impl Built {
    /// The map, decoded once.
    pub fn berlin() -> &'static Built {
        static BUILT: OnceLock<Built> = OnceLock::new();
        BUILT.get_or_init(|| Built {
            cells: ROWS.iter().flat_map(|row| cells_of(row)).collect(),
        })
    }

    /// The share of the ground under buildings, in hundredths, over the
    /// square reaching `reach` metres each way from `(e, n)`.
    pub fn share(&self, e: i32, n: i32, reach: i32) -> u32 {
        let mut sum = 0;
        self.over(e, n, reach, |built, area, _| sum += built * area);
        let side = i64::from(reach.max(1)) * 2;
        (sum / (side * side)) as u32
    }

    /// Which way most of the houses within `reach` metres of `(e, n)` stand:
    /// a step of length one to the east and to the north. `None` where they
    /// stand all round, or there are none.
    pub fn most_stand(&self, e: i32, n: i32, reach: i32) -> Option<[f64; 2]> {
        let (mut sum, mut east, mut north) = (0, 0, 0);
        self.over(e, n, reach, |built, area, [to_east, to_north]| {
            sum += built * area;
            east += built * area * to_east;
            north += built * area * to_north;
        });
        if sum == 0 {
            return None;
        }
        // Twice the way to the middle of all the houses, for `over` counts
        // in half metres.
        let [east, north] = [east, north].map(|way| way as f64 / sum as f64);
        let off = (east * east + north * north).sqrt();
        (off > f64::from(reach) * 2.0 * ALL_ROUND).then_some([east / off, north / off])
    }

    /// Every cell under the square reaching `reach` metres each way from
    /// `(e, n)`: its hundredths, how many square metres of it the square
    /// covers, and twice the way from the square's middle to theirs.
    fn over(&self, e: i32, n: i32, reach: i32, mut each: impl FnMut(i64, i64, [i64; 2])) {
        let cell = i64::from(CELL_M);
        let reach = i64::from(reach.max(1));
        let (e, n) = (
            i64::from(e) - i64::from(ORIGIN_E),
            i64::from(n) - i64::from(ORIGIN_N),
        );
        let cells = |at: i64| (at - reach).div_euclid(cell)..=(at + reach - 1).div_euclid(cell);
        // The part of cell `k` between the two ends round `at`: its length,
        // and twice its middle from `at`.
        let part = |k: i64, at: i64| {
            let from = (k * cell).max(at - reach);
            let to = ((k + 1) * cell).min(at + reach);
            (to - from, from + to - 2 * at)
        };
        for row in cells(n).filter(|r| (0..ROWS.len() as i64).contains(r)) {
            for col in cells(e).filter(|c| (0..COLS as i64).contains(c)) {
                let ((wide, to_east), (high, to_north)) = (part(col, e), part(row, n));
                let built = self.cells[row as usize * COLS + col as usize];
                each(i64::from(built), wide * high, [to_east, to_north]);
            }
        }
    }
}

/// Up to this share of the reach the middle of all the houses may lie off:
/// then they stand all round.
const ALL_ROUND: f64 = 0.12;

/// One row's cells in hundredths.
///
/// # Panics
///
/// On a malformed row. The table is generated and checked in, and a test
/// decodes it, so this cannot reach a build.
fn cells_of(row: &str) -> Vec<u8> {
    let mut cells = Vec::with_capacity(COLS);
    let mut chars = row.chars().peekable();
    while let Some(symbol) = chars.next() {
        let step = match symbol {
            '.' => 0,
            'a'..='e' => symbol as usize - 'a' as usize + 1,
            _ => panic!("built row {row:?}: symbol {symbol:?}"),
        };
        let mut count = 0;
        while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
            count = count * 10 + digit as usize;
            chars.next();
        }
        cells.extend(std::iter::repeat_n(STEPS[step], count.max(1)));
    }
    assert_eq!(cells.len(), COLS, "built row {row:?} width");
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map knows the city from its woods and its airfield, by places
    /// anybody can look up.
    #[test]
    fn it_knows_houses_from_woods() {
        let built = Built::berlin();
        let share = |e, n| built.share(e, n, 250);
        // Hermannplatz and the Kollwitzplatz; the Grunewald, the Tempelhofer
        // Feld and the Mueggelsee.
        for (name, e, n) in [
            ("Hermannplatz", 393_300, 5_816_300),
            ("Kollwitzplatz", 392_900, 5_821_800),
        ] {
            assert!(share(e, n) >= 25, "{name}: {}", share(e, n));
        }
        for (name, e, n) in [
            ("Grunewald", 379_000, 5_815_000),
            ("Tempelhofer Feld", 391_300, 5_815_100),
            ("Mueggelsee", 407_800, 5_810_900),
        ] {
            assert!(share(e, n) <= 4, "{name}: {}", share(e, n));
        }
        assert_eq!(
            built.share(ORIGIN_E - 5_000, ORIGIN_N, 250),
            0,
            "off the map"
        );
    }

    /// At the field's eastern edge the houses of Neukoelln stand to the
    /// east; round a square amid the city they stand on every side.
    #[test]
    fn it_says_where_most_houses_stand() {
        let built = Built::berlin();
        let [east, north] = built.most_stand(392_200, 5_815_000, 400).expect("one side");
        assert!(east > 0.8, "{east} {north}");
        assert!((east * east + north * north - 1.0).abs() < 1e-9);
        assert_eq!(built.most_stand(392_900, 5_821_800, 250), None);
        assert_eq!(built.most_stand(379_000, 5_815_000, 250), None);
    }
}
