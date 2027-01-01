//! What the yards' pieces are put together with.

use crate::items::util::{bind_walls, carried, id_quat, quat_y, seat, tipped};
use crate::making::wrought::Wrought;
use crate::pds::Generator;

use super::coats::Coat;

/// A drawing in this folder's coats.
pub(super) type Drawing = Wrought<Coat>;

/// `firm` boxes and drums, which stop a walker, and all of `drawn` in one
/// part: one grammar, which the world draws as one mesh to a coat.
pub(super) fn built(mut firm: Vec<Generator>, drawn: &Drawing) -> Vec<Generator> {
    firm.push(drawn.here());
    bind_walls(firm)
}

/// `parts`, drawn round the origin, once and once more at every quarter turn.
pub(super) fn on_four_sides(parts: &[Generator]) -> Vec<Generator> {
    (0..4)
        .flat_map(|side| {
            let turn = quat_y(side as f32 * std::f32::consts::FRAC_PI_2);
            carried(parts.to_vec(), [0.0; 3], turn, 1.0)
        })
        .collect()
}

/// A [`seat`] whose sitters look `turn` radians round from the front.
pub(super) fn seat_turned(at: [f32; 3], places: u32, turn: f32) -> Generator {
    let seat = seat(at, places);
    if turn == 0.0 {
        return tipped(seat, id_quat());
    }
    tipped(seat, quat_y(turn))
}

/// A trunk through `stations`, drawn in lengths that run a little into each
/// other, so that no light falls through a joint where it bends.
pub(super) fn grown(it: &mut Drawing, coat: Coat, stations: &[[f32; 4]]) {
    const LAP: f32 = 0.012;
    for pair in stations.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let on = [0, 1, 2, 3].map(|i| match i {
            3 => b[3],
            _ => b[i] + run[i] / long * LAP,
        });
        it.cane(coat, &[a, on]);
    }
}

/// The outline of an ellipse of `half` across and up round `middle`.
pub(super) fn oval(middle: [f32; 2], half: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
            [middle[0] + half[0] * c, middle[1] + half[1] * s]
        })
        .collect()
}
