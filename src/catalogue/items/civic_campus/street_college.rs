//! What the university town's five street buildings are built from (#972):
//! the shapes and openings their rules share (`street_college.cga`), read
//! ahead of each building's own, and one palette, so that a street of them
//! is one town.
//!
//! - **Shapes**: a box, an upright drum, a rod from point to point, a plate
//!   and a half disc that face the street.
//! - **The town's signs**: a blue dial with gilt hands (`Dial`), a copper
//!   dome with a gilt point (`Dome`), a white cupola (`Cupola`), and on high
//!   end walls a painted owl or the open book (`street_book.cga`).
//! - **On the roof**: chimneys (`Stack`), white dormers (`Dorm`), a glass
//!   house with its light on at night (`Glas`), an astronomer's dome (`Obs`),
//!   a floor of pale flags behind a coping (`Flat`); and a stair house and a
//!   garden (`street_garden.cga`).
//! - **The end walls**, which show wherever a neighbour is lower: common
//!   brick between corner piers under a white band, and on it the owl, a
//!   chimney breast or scarlet ivy.
//! - **The backs**, which look across the courtyards: ochre or cream
//!   plaster, common brick or what the front is built of.
//! - **Ivy** (`Vine`): cards of leaves laid over one another, each turned a
//!   little, in rows that are as wide as they happen to be.
//! - **Openings**: sashes over stone sills under keyed lintels, an arched
//!   head with a fan of bars (`Arch`), shops behind blue or white joinery
//!   under striped awnings, and the house door in its white porch between
//!   two lanterns.
//!
//! **A world draws all copies of a street building from two seeds**
//! (`terrain::derived::streets`), and a choice made at the head of the rules
//! falls the same way for one seed whatever the fit. So everything that
//! tells two neighbours apart - the kind of house, its brick, its roof, the
//! end walls, the awnings - is a sum over the fit's frontage, depth and
//! storeys, taken by its remainder; the seed only shifts where the sum
//! begins (`Look`). The steps of the sums are chosen so that two copies that
//! differ in one of the three differ in their look.
//!
//! **A record holds 16 KiB of rules**, so [`squeezed`] takes the comments,
//! the needless space and the noughts of fractions out of them where they
//! are compiled in: the files stay readable, and a fifth more building fits.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::finish;
use crate::pds::{Fp, Fp3, SovereignMaterialSettings};

use super::coats::{
    AMBER, COLLEGE, COMMON, CREAM, Coat, OCHRE, PAINT, PLUM, RED, SIDING, WARM, boards, brickwork,
    flags, plaster, sash,
};

/// Whether a space beside this letter keeps two words apart.
const fn of_a_word(letter: u8) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'"' | b'%')
}

/// Whether what is written since `from` is the root rule's name. The space
/// after it stays, for a Berlin copy's lot is sized by rewriting the
/// statement that starts `Lot -->` (`street::sized_by_values`).
const fn names_the_lot(out: &[u8], from: usize, long: usize) -> bool {
    long == from + 3 && out[from] == b'L' && out[from + 1] == b'o' && out[from + 2] == b't'
}

/// Whether the nought at `at` only begins a fraction, as in `0.35`: the
/// grammar reads `.35` too.
const fn begins_a_fraction(rules: &[u8], at: usize) -> bool {
    let apart =
        at == 0 || !(rules[at - 1].is_ascii_alphanumeric() || matches!(rules[at - 1], b'_' | b'.'));
    apart
        && at + 2 < rules.len()
        && rules[at] == b'0'
        && rules[at + 1] == b'.'
        && rules[at + 2].is_ascii_digit()
}

/// `rules` as one line to a statement, without comments, without the space
/// that no two words need between them and without a fraction's nought, and
/// how long that is.
pub(in crate::catalogue::items) const fn squeezed<const N: usize>(rules: &str) -> ([u8; N], usize) {
    let rules = rules.as_bytes();
    let mut out = [0; N];
    let (mut long, mut at, mut from) = (0, 0, 0);
    while at < rules.len() {
        // One line of the file, from its first word on.
        let begins = at;
        while at < rules.len() && rules[at] == b' ' {
            at += 1;
        }
        let comment = at + 1 < rules.len() && rules[at] == b'/' && rules[at + 1] == b'/';
        let mut space = at > begins;
        if !space && !comment && at < rules.len() && rules[at] != b'\n' && long > 0 {
            out[long] = b'\n';
            long += 1;
            from = long;
        }
        while at < rules.len() && rules[at] != b'\n' {
            let letter = rules[at];
            at += 1;
            if comment || begins_a_fraction(rules, at - 1) {
                continue;
            }
            if letter == b' ' {
                space = true;
                continue;
            }
            let apart = long > 0 && of_a_word(out[long - 1]) && of_a_word(letter);
            if space && (apart || names_the_lot(&out, from, long)) {
                out[long] = b' ';
                long += 1;
            }
            space = false;
            out[long] = letter;
            long += 1;
        }
        at += 1;
    }
    (out, long)
}

/// A building's rules: the shared ones, then its own files in turn.
macro_rules! college_rules {
    ($($own:literal),+) => {{
        const FILES: &str = concat!(include_str!("street_college.cga") $(, "\n", include_str!($own))+);
        const RULES: ([u8; FILES.len()], usize) =
            crate::catalogue::items::civic_campus::street_college::squeezed(FILES);
        match std::str::from_utf8(RULES.0.split_at(RULES.1).0) {
            Ok(rules) => rules,
            Err(_) => panic!("the rules are plain text"),
        }
    }};
}
pub(super) use college_rules;

/// The wall of a room behind its glass, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The town's palette: every slot that the shared rules, the five street
/// buildings' own and the halls' name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Lime", Coat::Ashlar),
        ("Stone", Coat::Stone),
        ("White", Coat::White),
        ("Navy", Coat::Blue),
        ("Scarlet", Coat::Wine),
        ("Copper", Coat::Seamed),
        ("Slate", Coat::Slate),
        ("Tile", Coat::Tile),
        ("Gilt", Coat::Gilt),
        ("Iron", Coat::Iron),
        ("Leaf", Coat::Hedge),
        ("Ivy", Coat::Ivy),
        ("Vine", Coat::Creeper),
        ("Conc", Coat::Concrete),
        ("Ruby", Coat::Ruby),
        ("AmberG", Coat::Amber),
        ("Cobalt", Coat::Cobalt),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let bricks = [
        ("Red", brickwork(RED)),
        ("Amber", brickwork(AMBER)),
        ("Plum", brickwork(PLUM)),
        ("End", brickwork(COMMON)),
    ];
    let others = [
        ("Buff", plaster(OCHRE)),
        ("Cream", plaster(CREAM)),
        ("Deck", flags()),
        (
            "Boards",
            SovereignMaterialSettings::from(Coat::Boards(0.14)),
        ),
        ("Siding", boards(SIDING, 0.15)),
        ("Glass", sash(PAINT, [3, 4], 0.07, 0.028)),
        ("ShopGlass", sash(COLLEGE, [2, 1], 0.035, 0.014)),
        ("Rail", sash([0.026, 0.034, 0.040], [12, 1], 0.05, 0.012)),
        ("RoomLit", lit_from_dusk(room(WARM, 1.9))),
        ("RoomDark", finish([0.060, 0.115, 0.165], 0.10, 0.35)),
        ("ShopLit", room([1.0, 0.62, 0.28], 1.5)),
    ];
    coats
        .into_iter()
        .chain(bricks)
        .chain(others)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A squeezed file says what the file said: its statements, one a line,
    /// without the space and the noughts nobody needs.
    #[test]
    fn squeezing_takes_only_what_nobody_reads() {
        const FILE: &str = "// a word\nA(x) --> Size(x, 10.05, 0.25) Mat(\"B\")\n    I(\"C\")\n\nLot --> 40% A(1) | 60% NIL\n";
        const OUT: ([u8; FILE.len()], usize) = squeezed(FILE);
        let text = std::str::from_utf8(&OUT.0[..OUT.1]).expect("plain text");
        assert_eq!(
            text,
            "A(x)-->Size(x,10.05,.25)Mat(\"B\")I(\"C\")\nLot -->40% A(1)|60% NIL"
        );
    }
}
