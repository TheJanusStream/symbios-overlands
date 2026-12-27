//! The climb: up to the highest place there is, before the light on it goes
//! out.

use super::kit::*;
use super::*;
use crate::making::light::{Lamp, lit};
use crate::making::{id_quat, prim, sphere};
use crate::pds::play::ZoneRole;
use crate::pds::rules::RuleSound;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::{Fp, Fp3};

/// How much higher the top is than the foot, at the least (m).
const RISE: f32 = 13.0;

/// How long the way up is (m).
const LONG: (f32, f32) = (90.0, 330.0);

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    let probe = field.probe;
    // The top: a place to find where one lies high, or any level ground.
    let mut best: Option<(f32, [f32; 2], Option<&'static str>)> = None;
    let mut look = |at: [f32; 2], name: Option<&'static str>| {
        let Some(far) = field.walked.far(&field.reached, at) else {
            return;
        };
        if !(LONG.0..=620.0).contains(&far) {
            return;
        }
        let high = probe.height_between(at) - probe.height_between(field.home);
        let score = high + if name.is_some() { 12.0 } else { 0.0 } - far * 0.02;
        if best.is_none_or(|(kept, ..)| score > kept) {
            best = Some((score, at, name));
        }
    };
    for place in field.places.iter().filter(|place| place.floor.is_none()) {
        look(place.door, Some(place.name));
    }
    for at in field.walked.points() {
        let ground = || probe.footprint(at, 5.0);
        if field.walked.under(at) == Under::Land
            && probe.prominence(at) > 4.0
            && ground().relief < 2.0
        {
            look(at, None);
        }
    }
    let (_, top, name) = best?;
    let way = field.walked.way(&field.reached, top);
    // Its foot: the lowest point of the last of the way, as far down as is
    // still a climb.
    let whole = length(&way);
    let high = probe.height_between(top);
    let foot = field
        .spots(&way, (whole - LONG.1).max(14.0), 8.0)
        .into_iter()
        .map(|(at, run)| (at, run, probe.height_between(at)))
        .filter(|&(at, ..)| apart(at, top) > 45.0)
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let (start, run, low) = foot;
    if high - low < RISE {
        return None;
    }
    let (up, far) = field.way(start, top)?;
    if far < LONG.0 {
        return None;
    }
    table.call(&[
        "Up Before Dark",
        "The Last Light",
        "The Goat's Way",
        "Race the Lamp",
        "Head for Heights",
    ]);
    let title = table.title.clone();
    let clock = seconds(far);
    let told = match name {
        Some(name) => format!("Get up to \"{name}\" before its light goes out."),
        None => "Get up to the top before its light goes out.".to_string(),
    };
    table.announce(
        field,
        along(&way, 14.0).0,
        &told,
        &format!(
            "Follow the flags {} to the green gate: {clock} seconds from there.",
            field.side(along(&way, 24.0).0)
        ),
    )?;
    // Flags from the town to the gate, and up from there.
    let coats = table.coats;
    let flag = table.make("flag", 0.6, made::pennant(&coats));
    let beside = |at: [f32; 2], run: [f32; 2]| [at[0] - run[1] * 1.9, at[1] + run[0] * 1.9];
    let mut flags: Vec<[f32; 2]> = Vec::new();
    for (line, from) in [(&way, 16.0), (&up, 22.0)] {
        for (at, run) in field.spots(line, from, 30.0) {
            let at = beside(at, run);
            let clear = flags
                .iter()
                .chain([&start, &top])
                .all(|&p| apart(p, at) > 9.0);
            if clear {
                flags.push(at);
                table.stand(&flag, at, run, None);
            }
        }
    }
    let gate = table.gate("start", ZoneRole::Start, 1);
    table.stand(&gate, start, run, None);
    table.wear(field, start, run);
    let end = field
        .spots(&up, 0.0, 8.0)
        .last()
        .map_or(run, |&(_, run)| run);
    let finish = table.gate("finish", ZoneRole::Finish, 1);
    table.stand(&finish, top, end, None);
    table.wear(field, top, end);
    // The light over it, and what is there when one makes it.
    let mut lamp = lit(
        prim(
            sphere(
                0.8,
                3,
                SovereignMaterialSettings {
                    base_color: Fp3(coats.glow),
                    emission_color: Fp3(coats.glow),
                    emission_strength: Fp(4.0),
                    ..Default::default()
                },
            ),
            [0.0, 8.0, 0.0],
            id_quat(),
        ),
        Lamp::Beacon { over: 8.0 },
    );
    lamp.children.push(prize::shaft(&coats));
    let mut hung = made::nothing(&coats);
    hung.children.push(lamp);
    let light = table.make("light", 0.5, hung);
    let by = field.room_by(top, 2.0, 8.0, 18.0)?;
    let back = unit([top[0] - by[0], top[1] - by[1]]);
    table.stand(&light, by, back, None);
    let prize = prize::make(table);
    table.stand(&prize, by, back, None);
    table.when(began(), vec![hide(&prize)]);
    table.when(
        started(&title),
        vec![
            hide(&prize),
            show(&light),
            start_timer("The light", clock),
            sound(RuleSound::Gong),
            say("Up! The light is burning down."),
        ],
    );
    table.when(
        ran_out("The light"),
        vec![
            stop_run(),
            hide(&light),
            sound(RuleSound::Buzz),
            say("The light went out. The green gate lights it again."),
        ],
    );
    table.when(
        finished(&title),
        vec![
            stop_timer("The light"),
            show(&prize),
            sound(RuleSound::Fanfare),
            say("You made it, and the light with you. Look round!"),
        ],
    );
    Some(())
}
