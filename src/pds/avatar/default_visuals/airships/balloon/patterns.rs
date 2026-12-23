//! What is painted on the balloon's envelope: a picture three metres tall,
//! in the ornament of her owner's world.
//!
//! Four worlds fly balloons at home, and each has its own painter:
//!
//! - [`quilt`], the farm's: barn stars in roundels, a ring of flying geese,
//!   tulips on the skirt.
//! - [`highway`], the roadside's: a sunset band with mesas, a cactus and a
//!   car that tows a caravan round and round her.
//! - [`sunday`], the suburb's: a street of butterfly roofs, box trees and
//!   flamingos, starbursts and a harlequin skirt.
//! - [`fret`], the temple city's: a stepped fret, feathers round the crown,
//!   pyramids with the sun over each.
//!
//! Any other theme borrows the one nearest its mood ([`paint`]), so a guard
//! may build all of them. Her gores stay the livery's: a pattern is laid on
//! them in bands and figures and leaves half the cloth as it is.
//!
//! Heights are the prototype's metres along the skin from her crown; the
//! canvas draws them at her own size.

use std::f32::consts::{PI, TAU};

use bevy::math::{Vec2, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{ThemeArchetype, WearTier};

use super::super::super::craftwork::{Coat, Work, thrift};
use super::super::canvas::{Brush, Canvas, LIFT, hung, ngon};
use super::super::kit::SkyKit;

const fn cloth(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.72)
}

/// Whose painter she has been to.
#[derive(Clone, Copy)]
enum World {
    Farm,
    Roadside,
    Suburb,
    Temple,
}

impl World {
    fn of(kit: &SkyKit) -> Self {
        match (kit.style, kit.mood) {
            (ThemeArchetype::Suburban, _) => Self::Suburb,
            (_, Mood::Agrarian | Mood::Martial | Mood::NorseFey) => Self::Farm,
            (_, Mood::Historic | Mood::Sepulchral | Mood::Regal) => Self::Temple,
            (_, Mood::Coastal | Mood::Neon) => Self::Suburb,
            (_, Mood::Grubby | Mood::Working | Mood::Steam | Mood::Buccaneer) => Self::Roadside,
        }
    }
}

/// Her world's two colours, a strong one and a light one, for all that is
/// hung about her basket.
pub(super) fn pair(kit: &SkyKit) -> [Coat; 2] {
    pair_of(World::of(kit))
}

fn pair_of(world: World) -> [Coat; 2] {
    match world {
        World::Farm => [cloth([0.39, 0.042, 0.027]), cloth([0.86, 0.775, 0.58])],
        World::Roadside => [cloth([0.60, 0.03, 0.04]), cloth([0.84, 0.73, 0.53])],
        World::Suburb => [cloth([0.02, 0.36, 0.38]), cloth([0.92, 0.60, 0.05])],
        World::Temple => [cloth([0.52, 0.045, 0.025]), cloth([0.80, 0.40, 0.06])],
    }
}

/// A pattern under way: its figures, and its smooth bands.
struct Pattern<'a> {
    canvas: &'a Canvas,
    k: f32,
    /// Each stage a drawing: one grammar holds only so much.
    drawn: Vec<Work>,
    bands: Vec<Generator>,
}

impl Pattern<'_> {
    /// A band round her between two heights, on the layer `over`.
    fn band(&mut self, coat: Coat, [from, to]: [f32; 2], over: usize) {
        let k = self.k;
        self.bands.push(
            self.canvas
                .band([from * k, to * k], LIFT[over] * k, None, coat.into()),
        );
    }

    /// A figure standing upright at the corner `turn` of her section and the
    /// height `run`.
    fn brush(&self, turn: f32, run: f32) -> Brush<'_> {
        Brush {
            canvas: self.canvas,
            patch: self.canvas.patch([turn, run * self.k], Vec3::Y),
        }
    }

    /// The outline `[turn, height]` corner by corner, on the layer `over`.
    fn fill(&self, coat: Coat, outline: &[[f32; 2]], over: usize) {
        let k = self.k;
        let outline: Vec<Vec2> = outline.iter().map(|p| Vec2::new(p[0], p[1] * k)).collect();
        self.canvas.paint(coat, &outline, LIFT[over] * k);
    }

    /// What has been painted since the last time, `n` times round her.
    fn round(&mut self, n: usize) {
        let mut figure = Work::new();
        self.canvas.hang(&mut figure);
        let mut stage = Work::new();
        stage.round(&figure, n, 0.0);
        self.drawn.push(stage);
    }
}

/// Everything painted on her envelope: her theme's pattern, and the patches
/// of what has flown a while. `gores` are her own colours, for the patches.
pub(super) fn paint(
    canvas: &Canvas,
    k: f32,
    kit: &SkyKit,
    wear: WearTier,
    gores: [Coat; 4],
    bulb: Coat,
    cap: Coat,
) -> Vec<Generator> {
    let mut p = Pattern {
        canvas,
        k,
        drawn: Vec::new(),
        bands: Vec::new(),
    };
    match World::of(kit) {
        World::Farm => quilt(&mut p),
        World::Temple => fret(&mut p),
        World::Suburb => sunday(&mut p),
        World::Roadside => highway(&mut p, bulb),
    }
    crown(&mut p, World::of(kit), cap);
    let mended = patches(&p, wear, gores);
    p.drawn.push(mended);
    hung(thrift(&p.drawn, 9), p.bands)
}

/// What her crown wears, over the owner's own colour `cap`: it is what the
/// chase camera looks down on.
fn crown(p: &mut Pattern, world: World, cap: Coat) {
    const MILK: Coat = cloth([0.86, 0.775, 0.58]);
    const INK: Coat = cloth([0.05, 0.05, 0.09]);
    let coat = |c: Coat| c.clear_of(cap, if cap.luma() > 0.35 { INK } else { MILK });
    match world {
        // An eight-pointed star of split kites.
        World::Farm => {
            let [a, b] = pair_of(world).map(coat);
            p.fill(a, &[[2.0, 0.03], [3.5, 0.20], [2.0, 0.37]], 1);
            p.fill(b, &[[2.0, 0.03], [2.0, 0.37], [0.5, 0.20]], 1);
            p.round(8);
        }
        // Rays that open outward.
        World::Roadside => {
            let [a, b] = pair_of(world).map(coat);
            for (u, c, from) in [(1.0, a, 0.06), (3.0, b, 0.16)] {
                p.fill(c, &[[u, from], [u + 0.72, 0.375], [u - 0.72, 0.375]], 1);
            }
            p.round(8);
        }
        // A daisy.
        World::Suburb => {
            let [a, b] = [coat(MILK), coat(cloth([0.92, 0.60, 0.05]))];
            let petal = [
                [2.0, 0.09],
                [3.4, 0.22],
                [3.2, 0.32],
                [2.0, 0.37],
                [0.8, 0.32],
                [0.6, 0.22],
            ];
            p.fill(a, &petal, 1);
            p.fill(
                b,
                &[[0.0, 0.004], [4.0, 0.004], [4.0, 0.075], [0.0, 0.075]],
                1,
            );
            p.round(8);
        }
        // The sun's stone: teeth in two rings.
        World::Temple => {
            let [a, b] = pair_of(world).map(coat);
            p.fill(a, &[[0.05, 0.375], [1.95, 0.375], [1.0, 0.24]], 1);
            p.fill(
                b,
                &[[0.1, 0.215], [1.9, 0.215], [1.9, 0.165], [0.1, 0.165]],
                1,
            );
            p.fill(a, &[[0.1, 0.13], [1.9, 0.13], [1.0, 0.03]], 1);
            p.round(16);
        }
    }
}

/// The farm's: a quilt.
fn quilt(p: &mut Pattern) {
    const RED: Coat = cloth([0.39, 0.042, 0.027]);
    const MILK: Coat = cloth([0.86, 0.775, 0.58]);
    const INDIGO: Coat = cloth([0.05, 0.092, 0.245]);
    const GOLD: Coat = cloth([0.79, 0.48, 0.095]);
    /// The height of the stars' middles: her widest.
    const WAIST: f32 = 0.93;
    // A barn star in its roundel.
    let b = p.brush(1.0, WAIST);
    b.fill(MILK, &ngon(16, 0.235, PI / 16.0, [0.0; 2]), 0);
    b.fill(INDIGO, &ngon(16, 0.212, PI / 16.0, [0.0; 2]), 1);
    b.star([GOLD, MILK], [8, 2], [0.198, 0.085], [0.0; 2]);
    p.round(8);
    // A small one between every two.
    let b = p.brush(3.0, WAIST);
    b.star([MILK, GOLD], [4, 0], [0.075, 0.030], [0.0; 2]);
    p.round(8);
    // Flying geese below them.
    p.band(MILK, [1.225, 1.345], 0);
    p.fill(INDIGO, &[[0.04, 1.335], [0.96, 1.335], [0.5, 1.24]], 1);
    p.round(32);
    // A tulip on every gore of the skirt.
    let b = p.brush(1.0, 1.50);
    b.oblong(MILK, [-0.007, -0.13], [0.007, 0.004], 0);
    for s in [-1.0f32, 1.0] {
        let side = |q: [[f32; 2]; 4]| q.map(|[x, y]| [s * x, y]);
        b.fill(
            MILK,
            &[[0.0, -0.10], [s * 0.045, -0.03], [s * 0.035, -0.075]],
            0,
        );
        let petal = side([[0.0, 0.0], [0.045, 0.03], [0.052, 0.085], [0.020, 0.05]]);
        b.fill(MILK, &petal, 0);
    }
    let heart = [[0.0, 0.0], [0.018, 0.045], [0.0, 0.095], [-0.018, 0.045]];
    b.fill(MILK, &heart, 1);
    p.round(16);
    // Saw teeth under the crown.
    p.band(MILK, [0.42, 0.50], 0);
    p.fill(RED, &[[0.0, 0.50], [1.0, 0.50], [1.0, 0.425]], 1);
    p.round(32);
}

/// The roadside's: a holiday at sundown.
fn highway(p: &mut Pattern, bulb: Coat) {
    const CREAM: Coat = cloth([0.84, 0.73, 0.53]);
    const CHERRY: Coat = cloth([0.60, 0.03, 0.04]);
    const MINT: Coat = cloth([0.33, 0.68, 0.55]);
    const SUNSET: Coat = cloth([0.90, 0.24, 0.045]);
    const AMBER: Coat = cloth([0.93, 0.55, 0.07]);
    const DUSK: Coat = cloth([0.055, 0.035, 0.105]);
    const TIN: Coat = Coat::metal([0.72, 0.74, 0.76], 0.30, 0.6);
    /// Where the desert's edge stands, and where the road's middle.
    const LAND: f32 = 1.115;
    const ROAD: f32 = 1.185;
    p.band(CREAM, [0.705, 0.732], 0);
    p.band(CHERRY, [0.73, 0.84], 0);
    p.band(SUNSET, [0.84, 0.95], 0);
    p.band(AMBER, [0.95, 1.12], 0);
    p.band(DUSK, [1.11, 1.25], 1);
    p.band(CREAM, [1.248, 1.275], 0);
    // The sun, half down.
    let b = p.brush(2.0, LAND);
    let sun: Vec<[f32; 2]> = (0..=10)
        .map(|i| {
            let a = PI * i as f32 / 10.0;
            [0.27 * a.cos(), 0.27 * a.sin()]
        })
        .collect();
    b.fill(CREAM, &sun, 1);
    p.round(4);
    // Two mesas and a cactus before it.
    let b = p.brush(6.0, LAND);
    for [x0, x1, x2, x3, h] in [
        [-0.36, -0.27, -0.07, 0.0, 0.19],
        [0.02, 0.06, 0.24, 0.31, 0.12],
    ] {
        let foot = -0.002;
        b.fill(DUSK, &[[x0, foot], [x3, foot], [x2, h], [x1, h]], 2);
    }
    let b = p.brush(3.25, LAND);
    for [x0, y0, x1, y1] in [
        [-0.020, 0.0, 0.020, 0.25],
        [-0.085, 0.095, -0.018, 0.122],
        [-0.085, 0.120, -0.055, 0.19],
        [0.018, 0.060, 0.075, 0.087],
        [0.045, 0.085, 0.075, 0.17],
    ] {
        b.oblong(MINT, [x0, y0], [x1, y1], 2);
    }
    p.round(4);
    // The line down the road.
    p.fill(
        CREAM,
        &[[0.2, 1.175], [0.8, 1.175], [0.8, 1.19], [0.2, 1.19]],
        2,
    );
    p.round(16);
    // A cherry car that tows a tin caravan, once on either side of her.
    let b = p.brush(4.6, ROAD);
    b.fill(
        CHERRY,
        &[[-0.13, -0.02], [0.13, -0.02], [0.125, 0.025], [-0.13, 0.03]],
        3,
    );
    b.fill(
        CREAM,
        &[[-0.10, 0.03], [0.045, 0.027], [0.015, 0.07], [-0.09, 0.07]],
        3,
    );
    const VAN: f32 = 0.30;
    let van = [
        [-0.12, -0.02],
        [0.12, -0.02],
        [0.13, 0.03],
        [0.09, 0.085],
        [-0.09, 0.085],
        [-0.13, 0.03],
    ];
    b.fill(TIN, &van.map(|[x, y]| [x + VAN, y]), 3);
    b.oblong(DUSK, [0.12, -0.008], [0.19, 0.002], 3);
    // Windows and wheels stand on the coach work, a layer past the last.
    let k = p.k;
    let top = |coat: Coat, outline: &[[f32; 2]], over: f32| {
        let placed: Vec<Vec2> = outline
            .iter()
            .map(|q| b.patch.on(q.map(|v| v * k)))
            .collect();
        p.canvas.paint(coat, &placed, (LIFT[3] + over) * k);
    };
    let pane = [[-0.05, 0.02], [0.05, 0.02], [0.05, 0.06], [-0.05, 0.06]];
    top(MINT, &pane.map(|[x, y]| [x + VAN, y]), 0.004);
    for x in [-0.075, 0.08, VAN] {
        top(DUSK, &ngon(8, 0.026, 0.0, [x, -0.022]), 0.004);
        top(CREAM, &ngon(6, 0.010, 0.0, [x, -0.022]), 0.008);
    }
    p.round(2);
    // Signs' starbursts over the sky, a bulb on every long ray.
    let b = p.brush(4.0, 0.545);
    for i in 0..8 {
        let a = PI / 2.0 + TAU * i as f32 / 8.0;
        let (long, t) = (if i % 2 == 0 { 0.13 } else { 0.08 }, 0.011);
        let [dx, dy] = [a.cos(), a.sin()];
        let ray = [[-dy * t, dx * t], [dx * long, dy * long], [dy * t, -dx * t]];
        b.fill(CREAM, &ray, 0);
        if i % 2 == 0 {
            let tip = [0.13 * dx, 0.13 * dy];
            b.fill(bulb, &ngon(6, 0.017, 0.0, tip), 1);
        }
    }
    b.fill(CHERRY, &ngon(8, 0.032, 0.0, [0.0; 2]), 1);
    p.round(8);
    // Three lines of the same sky round the skirt.
    for (i, coat) in [CHERRY, SUNSET, AMBER].into_iter().enumerate() {
        let from = 1.45 + 0.04 * i as f32;
        p.band(coat, [from, from + 0.0405], 0);
    }
}

/// The suburb's: a Sunday in the street.
fn sunday(p: &mut Pattern) {
    const WHITE: Coat = cloth([0.84, 0.81, 0.73]);
    const TANG: Coat = cloth([0.88, 0.20, 0.025]);
    const TURQ: Coat = cloth([0.02, 0.36, 0.38]);
    const LEMON: Coat = cloth([0.92, 0.60, 0.05]);
    const PINK: Coat = cloth([0.88, 0.17, 0.27]);
    const BOX: Coat = cloth([0.09, 0.24, 0.045]);
    const INK: Coat = cloth([0.05, 0.07, 0.08]);
    p.band(WHITE, [0.779, 1.141], 0);
    p.band(TURQ, [1.14, 1.165], 0);
    p.band(TURQ, [0.755, 0.78], 0);
    // A flamingo and a clipped tree.
    let b = p.brush(4.3, 0.965);
    for (coat, over, outline) in [
        (
            PINK,
            1,
            &[
                [-0.10, 0.01],
                [-0.05, -0.035],
                [0.03, -0.035],
                [0.065, 0.01],
                [0.03, 0.05],
                [-0.04, 0.05],
            ][..],
        ),
        (
            PINK,
            1,
            &[[0.045, 0.0], [0.065, 0.01], [0.092, 0.075], [0.072, 0.085]],
        ),
        (
            PINK,
            2,
            &[
                [0.072, 0.075],
                [0.092, 0.075],
                [0.075, 0.135],
                [0.055, 0.125],
            ],
        ),
        (
            PINK,
            1,
            &[
                [0.05, 0.12],
                [0.075, 0.115],
                [0.10, 0.135],
                [0.085, 0.158],
                [0.06, 0.152],
            ],
        ),
        (
            INK,
            2,
            &[[0.095, 0.145], [0.10, 0.13], [0.122, 0.115], [0.118, 0.128]],
        ),
    ] {
        b.fill(coat, outline, over);
    }
    for x in [-0.02, 0.012] {
        b.oblong(TANG, [x - 0.004, -0.165], [x + 0.004, -0.028], 1);
    }
    let b = p.brush(2.95, 1.02);
    b.fill(BOX, &ngon(10, 0.085, 0.0, [0.0; 2]), 1);
    b.oblong(INK, [-0.008, -0.115], [0.008, -0.078], 1);
    p.round(4);
    // The house: a roof like a butterfly's wings.
    let b = p.brush(1.0, 1.10);
    for (coat, over, outline) in [
        (
            TURQ,
            1,
            [[-0.16, 0.0], [0.16, 0.0], [0.16, 0.12], [-0.16, 0.09]],
        ),
        (
            TANG,
            2,
            [
                [-0.21, 0.12],
                [-0.02, 0.085],
                [-0.02, 0.105],
                [-0.21, 0.145],
            ],
        ),
        (
            TANG,
            2,
            [[-0.02, 0.085], [0.21, 0.16], [0.21, 0.185], [-0.02, 0.105]],
        ),
        (
            LEMON,
            2,
            [[0.05, 0.0], [0.10, 0.0], [0.10, 0.085], [0.05, 0.085]],
        ),
        (
            LEMON,
            2,
            [[-0.13, 0.03], [0.0, 0.03], [0.0, 0.08], [-0.13, 0.08]],
        ),
    ] {
        b.fill(coat, &outline, over);
    }
    p.round(4);
    // A starburst between the bird and the next house.
    let b = p.brush(6.2, 0.93);
    for i in 0..12 {
        let a = PI / 2.0 + TAU * i as f32 / 12.0;
        let (long, t) = ([0.10, 0.055, 0.078][i % 3], 0.0065);
        let [dx, dy] = [a.cos(), a.sin()];
        let ray = [[-dy * t, dx * t], [dx * long, dy * long], [dy * t, -dx * t]];
        b.fill([TANG, TURQ, LEMON][i % 3], &ray, 1);
    }
    p.round(4);
    // Harlequin's coat round the skirt.
    for (j, coat) in [TANG, LEMON, TURQ, WHITE].into_iter().enumerate() {
        let u = 0.5 + j as f32;
        let lozenge = [[u, 1.24], [u + 0.42, 1.34], [u, 1.44], [u - 0.42, 1.34]];
        p.fill(coat, &lozenge, 0);
    }
    p.round(8);
    // Bunting under the crown.
    for (j, coat) in [WHITE, TURQ].into_iter().enumerate() {
        let u = 0.5 + j as f32;
        p.fill(coat, &[[u - 0.5, 0.42], [u + 0.5, 0.42], [u, 0.56]], 0);
    }
    p.round(16);
}

/// The temple city's: a stepped fret between feathers and pyramids.
fn fret(p: &mut Pattern) {
    const LIME: Coat = cloth([0.86, 0.74, 0.54]);
    const RED: Coat = cloth([0.52, 0.045, 0.025]);
    const BLUE: Coat = cloth([0.03, 0.33, 0.42]);
    const OCHRE: Coat = cloth([0.80, 0.40, 0.06]);
    const GREEN: Coat = cloth([0.015, 0.27, 0.13]);
    /// One turn of the fret as oblongs `[x0, y0, x1, y1]` on a grid of
    /// twelve by seven: a hook that climbs a stair, and the next one's foot.
    const HOOK: [[f32; 4]; 9] = [
        [0.0, 0.0, 6.0, 1.0],
        [0.0, 1.0, 1.0, 7.0],
        [5.0, 1.0, 6.0, 5.0],
        [2.0, 4.0, 5.0, 5.0],
        [2.0, 2.0, 3.0, 4.0],
        [3.0, 2.0, 4.0, 3.0],
        [10.0, 2.0, 12.0, 3.0],
        [9.0, 3.0, 12.0, 4.0],
        [8.0, 4.0, 12.0, 5.0],
    ];
    const STAIR: [[f32; 4]; 2] = [[7.0, 5.0, 12.0, 6.0], [6.0, 6.0, 12.0, 7.0]];
    const FROM: f32 = 0.815;
    const TALL: f32 = 0.27 / 7.0;
    p.band(LIME, [0.799, 1.101], 0);
    p.band(RED, [0.775, 0.80], 0);
    p.band(RED, [1.10, 1.125], 0);
    let steps = |coat: Coat, all: &[[f32; 4]]| {
        for &[x0, y0, x1, y1] in all {
            let [x0, x1] = [x0, x1].map(|x| x / 3.0);
            let [y0, y1] = [y0, y1].map(|y| FROM + y * TALL);
            p.fill(coat, &[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], 1);
        }
    };
    steps(RED, &HOOK);
    steps(RED, &STAIR);
    steps(OCHRE, &[[2.0, 6.0, 5.0, 7.0]]);
    p.round(8);
    // Feathers round the crown, a long one and a short.
    for (j, (coat, eye, long)) in [(GREEN, OCHRE, 0.30), (RED, BLUE, 0.22)]
        .into_iter()
        .enumerate()
    {
        let u = 0.5 + j as f32;
        let at = |share: f32| 0.40 + long * share;
        p.fill(
            coat,
            &[
                [u - 0.34, 0.40],
                [u + 0.34, 0.40],
                [u + 0.46, at(0.75)],
                [u, at(1.0)],
                [u - 0.46, at(0.75)],
            ],
            0,
        );
        p.fill(
            LIME,
            &[
                [u - 0.05, 0.40],
                [u + 0.05, 0.40],
                [u + 0.03, at(0.80)],
                [u - 0.03, at(0.80)],
            ],
            1,
        );
        p.fill(
            eye,
            &[
                [u, at(0.62)],
                [u + 0.2, at(0.74)],
                [u, at(0.88)],
                [u - 0.2, at(0.74)],
            ],
            1,
        );
    }
    p.round(16);
    // Pyramids on the skirt with the sun over each.
    let b = p.brush(1.0, 1.46);
    for (i, half) in [0.115, 0.080, 0.045].into_iter().enumerate() {
        let foot = -0.11 + 0.045 * i as f32;
        b.oblong(LIME, [-half, foot], [half, foot + 0.047], 0);
    }
    b.fill(OCHRE, &ngon(8, 0.042, PI / 8.0, [0.0, 0.08]), 0);
    p.round(8);
    p.band(RED, [1.575, 1.60], 0);
}

/// The patches of an envelope that has flown a while: a square of another
/// gore's cloth, sewn on a little askew, a few big stitches round it.
fn patches(p: &Pattern, wear: WearTier, gores: [Coat; 4]) -> Work {
    const THREAD: Coat = cloth([0.86, 0.80, 0.66]);
    /// Where each one is sewn, how large and how far askew: on bare cloth
    /// over and under the picture.
    const SEWN: [([f32; 2], [f32; 2], f32); 7] = [
        ([5.0, 1.72], [0.050, 0.060], 0.20),
        ([15.0, 0.64], [0.055, 0.045], -0.30),
        ([21.0, 1.66], [0.055, 0.050], -0.15),
        ([27.0, 1.79], [0.045, 0.055], 0.25),
        ([9.0, 0.63], [0.050, 0.050], 0.15),
        ([13.0, 1.75], [0.050, 0.055], 0.35),
        ([31.0, 0.65], [0.060, 0.045], -0.20),
    ];
    let n = match wear {
        WearTier::Pristine => 0,
        WearTier::Worn => 3,
        WearTier::Battered => 7,
    };
    let mut w = Work::new();
    for (i, ([turn, run], [wide, high], askew)) in SEWN.into_iter().take(n).enumerate() {
        let b = p.brush(turn, run);
        // Another colour than the gore it is sewn to.
        let gore = (turn / 2.0) as usize % 4;
        let coat = (1..4)
            .map(|d| gores[(gore + d + i) % 4])
            .find(|g| (g.luma() - gores[gore].luma()).abs() > 0.06)
            .unwrap_or(THREAD);
        b.patch([coat, THREAD], [wide, high], askew);
    }
    p.canvas.hang(&mut w);
    w
}
