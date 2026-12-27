//! A valley: mountains in a bow round its head, lower arms down both sides, a
//! hill over the place, and a river that runs past it to a lake at the open
//! end.

use super::winding::Mount;
use super::{Draft, Land, Quiet};
use crate::seeded::LandKind;

pub(super) fn compose(mut d: Draft) -> Land {
    let [hx, hz] = d.needs.place;
    let head = d.drama(75.0, 165.0) * d.roll.between(0.88, 1.12);
    // The arms are lower, and never both the same.
    let (near, far) = (d.roll.between(0.28, 0.5), d.roll.between(0.5, 0.78));
    let water = d.roll.side();
    let depth = d.roll.between(300.0, 360.0);

    // The bow round the head, its line never straight.
    let mut bow = Vec::new();
    for k in 0..7 {
        let turn = (k as f32 / 6.0 - 0.5) * d.roll.between(1.9, 2.2);
        let out = depth + d.roll.near(20.0, 34.0);
        bow.push([out * 1.12 * libm::sinf(turn), 20.0 - out * libm::cosf(turn)]);
    }
    let sides = d.roll.between(165.0, 205.0);
    let width = d.roll.between(36.0, 58.0);
    d.hill(&bow, width, sides, head);
    // Two or three summits stand out of it.
    for k in 0..d.roll.count(2, 3) {
        let [x, z] = bow[1 + k * 2];
        let (wide, up) = (d.roll.between(90.0, 130.0), d.roll.between(0.22, 0.42));
        d.hill(&[[x * 1.05, z * 1.05]], 12.0, wide, head * up);
    }
    // The arms, from the bow's ends towards the visitor: the river's side
    // lower, and shorter.
    for (side, share, end) in [(water, near, 90.0), (-water, far, 230.0)] {
        let x = d.roll.between(330.0, 385.0);
        let arm = [
            [side * x, -40.0],
            [side * (x + d.roll.near(10.0, 25.0)), 60.0],
            [side * (x + 40.0), 60.0 + end],
        ];
        let wide = d.roll.between(130.0, 170.0);
        d.hill(&arm, 34.0, wide, head * share);
    }

    // Low hills on what is left of the plain.
    d.rolling(7, hx.max(hz) + 40.0);

    // The river comes out of the bow and passes the place on one side.
    let bank = water * (hx + d.roll.between(38.0, 58.0));
    let river = [
        [
            water * d.roll.between(150.0, 200.0),
            -d.roll.between(150.0, 190.0),
        ],
        [water * d.roll.between(130.0, 170.0), -110.0],
        [bank + water * d.roll.between(0.0, 26.0), -60.0],
        [bank, 40.0],
        [bank - water * d.roll.between(-10.0, 24.0), 150.0],
        [water * d.roll.between(60.0, 120.0), 300.0],
    ];
    let wide = d.roll.between(14.0, 24.0);
    d.stream(&river, wide, wide + 22.0);
    // And ends in a lake at the open end.
    let lake = [
        [water * d.roll.between(60.0, 130.0), 385.0],
        [-water * d.roll.between(30.0, 120.0), 430.0],
    ];
    let (broad, deep) = (d.roll.between(170.0, 260.0), d.roll.between(9.0, 14.0));
    d.bay(&lake, broad, 110.0, deep);

    // The hill over the place, a little to the side the river is not on.
    let aside = -water * d.roll.between(10.0, 60.0);
    let up = d.drama(20.0, 46.0);
    let over = d.roll.between(5.0, 8.0);
    let out = up * d.roll.between(0.95, 1.25) + 26.0;
    let mut mount = Mount {
        foot: over,
        up,
        stretch: 0.0,
        sides: out,
        out,
        street: 12.0,
        lined: false,
        side: -water,
    };
    let at = [aside, -(hz + mount.before(d.room()))];
    let perched = d.needs.perched;
    if perched {
        d.mount(at, &mut mount);
    }
    // The place's ground, then the way up from it.
    let seat = d.terrace([0.0, 0.0], [hx, hz], over, 60.0);
    let perches = if perched {
        vec![d.wind_up([0.0, 0.0], at, &mount, 0.0).0]
    } else {
        Vec::new()
    };
    let height = d.roll.between(16.0, 24.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.0, 2.8),
        sea: height * d.roll.between(0.2, 0.28),
    };
    d.done(
        LandKind::Valley,
        quiet,
        height + head * 1.25,
        vec![seat],
        perches,
    )
}
