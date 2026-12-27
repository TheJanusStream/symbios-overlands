//! The riddle of the lights: four bowls round the town, each with a word on
//! it, to be lit in the right order - and the order is written at a place out
//! in the land.

use super::kit::*;
use super::*;
use crate::pds::rules::RuleSound;

/// How far out a bowl stands, and how far two of them lie apart (m).
const OUT: (f32, f32) = (26.0, 230.0);
const APART: f32 = 30.0;

/// The words of four bowls, whose order nobody guesses.
const WORDS: [[&str; 4]; 5] = [
    ["Sun", "Moon", "Star", "Sea"],
    ["Fox", "Owl", "Hare", "Stag"],
    ["Bread", "Salt", "Wine", "Honey"],
    ["Rook", "Queen", "Bishop", "Knight"],
    ["Rose", "Thorn", "Root", "Leaf"],
];

const COLOURS: [[f32; 3]; 4] = [
    [1.0, 0.62, 0.12],
    [0.25, 0.6, 1.0],
    [1.0, 0.22, 0.2],
    [0.3, 1.0, 0.45],
];

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    let told_at = field
        .places
        .iter()
        .filter(|place| place.far <= 560.0)
        .min_by(|a, b| (a.far - 260.0).abs().total_cmp(&(b.far - 260.0).abs()))?
        .clone();
    // Beside the ways one takes anyway.
    let mut open: Vec<[f32; 2]> = Vec::new();
    for street in &field.town.streets {
        let long = length(&street.line);
        for k in 0..=(long / 12.0) as usize {
            let (at, run) = along(&street.line, k as f32 * 12.0);
            for side in [6.0_f32, -6.0] {
                let p = [at[0] - run[1] * side, at[1] + run[0] * side];
                let ground = field.probe.footprint(p, 3.0);
                let far = field.walked.far(&field.reached, p);
                if field.walked.under(p) == Under::Land
                    && ground.relief < 1.6
                    && ground.above_water > 0.5
                    && far.is_some_and(|far| (OUT.0..=OUT.1).contains(&far))
                {
                    open.push(p);
                }
            }
        }
    }
    let mut stood: Vec<[f32; 2]> = Vec::new();
    while stood.len() < 4 {
        let off = |p: [f32; 2]| {
            let nearest = stood.iter().map(|&q| apart(p, q)).fold(f32::MAX, f32::min);
            // Not at the ends of the world: they are to be seen from each
            // other, about.
            nearest.min(90.0) - apart(p, field.home) * 0.12
        };
        let next = open
            .iter()
            .copied()
            .filter(|&p| stood.iter().all(|&q| apart(p, q) >= APART))
            .max_by(|a, b| off(*a).total_cmp(&off(*b)))?;
        stood.push(next);
    }
    let words = table.roll.pick(&WORDS);
    // Which bowl has which word, and in which order they are lit.
    let mut order: Vec<usize> = vec![0, 1, 2, 3];
    for k in (1..4).rev() {
        order.swap(k, table.roll.count(0, k));
    }
    table.call(&[
        "The Four Lamps",
        "The Keeper's Riddle",
        "In the Right Order",
        "The Old Signal",
    ]);
    let title = table.title.clone();
    let told = "Light the four lamps in the right order.";
    table.announce(
        field,
        stood[0],
        told,
        &format!(
            "The order is written at \"{}\". Its trail begins {}.",
            told_at.name,
            field.side(along(&field.walked.way(&field.reached, told_at.door), 30.0).0)
        ),
    )?;
    let coats = table.coats;
    let mut areas = Vec::new();
    let mut flames = Vec::new();
    for (k, &at) in stood.iter().enumerate() {
        let n = k + 1;
        let back = unit([field.home[0] - at[0], field.home[1] - at[1]]);
        let bowl = table.make(&format!("lamp_{n}"), 1.0, made::bowl(words[k], &coats));
        table.stand(&bowl, at, back, None);
        let area = table.area(&format!("by_lamp_{n}"), 5.0, Vec::new());
        table.stand(&area, at, back, None);
        let flame = table.make(&format!("fire_{n}"), 0.5, made::blaze(COLOURS[k], &coats));
        table.stand(&flame, at, back, None);
        areas.push(area);
        flames.push(flame);
    }
    // The order, beside the board that is there.
    let said = format!(
        "First the {},\nthen the {},\nafter that the {},\nand the {} last.",
        words[order[0]], words[order[1]], words[order[2]], words[order[3]]
    );
    let hint = table.make("order", 1.0, made::board(&said, [1.7, 0.9], &coats));
    let [bx, bz] = told_at.back;
    let at = [
        told_at.at[0] + bz * 2.7 - bx * 0.6,
        told_at.at[1] - bx * 2.7 - bz * 0.6,
    ];
    table.stand(&hint, at, told_at.back, told_at.floor);
    let (prize, again) = prize::home(field, table)?;
    let dark = || flames.iter().map(hide);
    table.when(
        began(),
        dark().chain([hide(&prize), hide(&again)]).collect(),
    );
    // Its flame first: a wrong step puts all of them out after it.
    for (area, flame) in areas.iter().zip(&flames) {
        table.when(entered(area), vec![show(flame), sound(RuleSound::Chime)]);
    }
    let right: Vec<_> = order.iter().map(|&k| &areas[k]).collect();
    table.or_wrong(
        in_order(&right),
        vec![
            show(&prize),
            show(&again),
            sound(RuleSound::Fanfare),
            say("That is the order! Look what the four lamps have called."),
        ],
        dark()
            .chain([
                sound(RuleSound::Buzz),
                say("All dark again: that was not the order. Begin with the first."),
            ])
            .collect(),
    );
    table.when(entered(&again), vec![start_over(&title)]);
    Some(())
}
