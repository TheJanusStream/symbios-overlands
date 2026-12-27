//! What is strange about a world (#2118): how far its slider from everyday
//! to strange puts things from where one expects them.
//!
//! What comes in is drawn by the world's seed, and at which point of the
//! slider it does as well, each thing apart from the others: whoever moves
//! the slider up meets one thing after another, and none of them changes
//! into something else. Under the middle nothing is strange but what its
//! kinds are together.

use std::borrow::Cow;

use super::palette::RoomPalette;
use crate::pds::{Fp3, Generator, SovereignTextureConfig};
use crate::room::land::Roll;
use crate::room::town::Town;
use crate::seeded::oklch::{oklch_to_srgb, srgb_to_oklch};
use crate::seeded::{Aspect, Recipe, ThemeArchetype};

/// The dice of what is strange, apart from the place's and the climate's.
const STRANGE_SALT: u64 = 0x57A6_2118_0D0D_0001;

/// Where on the slider the colours begin to turn.
const COLOURS: f32 = 0.5;

/// Between which points of the slider each of the others comes in.
const GIANT: (f32, f32) = (0.55, 0.8);
const GUESTS: (f32, f32) = (0.6, 0.8);
const LANDMARK: (f32, f32) = (0.82, 0.96);

/// The hues plants turn to (OkLCH, degrees), how vivid each may be - a blue
/// wood as vivid as a green one is a sign, not a wood - and what it is called.
const LEAVES: [(f32, f32, &str); 6] = [
    (12.0, 0.1, "rose"),
    (52.0, 0.1, "copper"),
    (82.0, 0.095, "golden"),
    (195.0, 0.08, "teal"),
    (262.0, 0.08, "blue"),
    (312.0, 0.095, "violet"),
];

/// And the sky and the water.
const SKIES: [f32; 5] = [15.0, 62.0, 150.0, 190.0, 312.0];

/// How much more chroma a pale leaf of another colour has.
const VIVID: f32 = 0.035;

/// What is strange about one world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strangeness {
    /// Another people who built a quarter of the place, of another age than
    /// its own.
    pub guests: Option<ThemeArchetype>,
    /// Whether the landmark is theirs too.
    pub led_by_guests: bool,
    /// One of the place's small things, by its slug, as tall as a house.
    pub giant: Option<&'static str>,
    /// How far the colours of its plants, its sky and its water are turned,
    /// `0..1`.
    pub colours: f32,
    leaves: (f32, f32, &'static str),
    sky: f32,
}

impl Strangeness {
    pub fn of(recipe: &Recipe) -> Self {
        let strange = recipe.sliders.strange;
        let mut place = Roll::new(recipe.seed_of(Aspect::Place) ^ STRANGE_SALT);
        let mut climate = Roll::new(recipe.seed_of(Aspect::Climate) ^ STRANGE_SALT);
        let mut comes = |(from, to): (f32, f32)| strange > place.between(from, to);
        let (giant, guests, landmark) = (comes(GIANT), comes(GUESTS), comes(LANDMARK));
        let small = place.pick(giants(recipe.theme));
        let others: Vec<ThemeArchetype> = ThemeArchetype::ALL
            .into_iter()
            .filter(|&other| age(other) != age(recipe.theme))
            .collect();
        let other = place.pick(&others);
        let turned = ((strange - COLOURS) / (1.0 - COLOURS)).clamp(0.0, 1.0);
        Self {
            guests: guests.then_some(other),
            led_by_guests: guests && landmark,
            giant: giant.then_some(small),
            colours: turned * turned * (3.0 - 2.0 * turned),
            leaves: climate.pick(&LEAVES),
            sky: climate.pick(&SKIES),
        }
    }

    /// Whose landmark leads a place of `theme`.
    pub fn leader(&self, theme: ThemeArchetype) -> ThemeArchetype {
        self.guests.filter(|_| self.led_by_guests).unwrap_or(theme)
    }

    /// Turns the colours of a world's `palette`: its grass, its sky and what
    /// that lies on. The sun, the earth and the rock stay what they are: a
    /// strange sky is one over ground one knows.
    pub fn colour(&self, palette: &mut RoomPalette) {
        if self.colours <= 0.0 {
            return;
        }
        let p = palette;
        p.grass_dry_lch = self.leaf_lch(p.grass_dry_lch);
        p.grass_dry = self.leaf(p.grass_dry);
        p.grass_moist = self.leaf(p.grass_moist);
        p.sky_color = self.air(p.sky_color, 0.85);
        p.fog_color = self.air4(p.fog_color, 0.75);
        p.fog_extinction = self.air(p.fog_extinction, 0.6);
        p.fog_inscattering = self.air(p.fog_inscattering, 0.5);
        p.cloud_shadow = self.air(p.cloud_shadow, 0.6);
        p.water_shallow = self.air4(p.water_shallow, 0.7);
        p.water_deep = self.air4(p.water_deep, 0.7);
        p.water_scatter = self.air(p.water_scatter, 0.7);
    }

    /// Turns what is leaf of `plant`, and leaves its wood and its blossoms.
    pub fn colour_leaves(&self, plant: &mut Generator) {
        if self.colours <= 0.0 {
            return;
        }
        let turn = |colour: &mut Fp3| colour.0 = self.leaf(colour.0);
        for material in crate::pds::material_finish::node_materials_mut(&mut plant.kind) {
            use SovereignTextureConfig as T;
            match &mut material.texture {
                T::Leaf(leaf) => {
                    turn(&mut leaf.color_base);
                    turn(&mut leaf.color_edge);
                }
                T::Twig(twig) => {
                    turn(&mut twig.leaf.color_base);
                    turn(&mut twig.leaf.color_edge);
                }
                T::Needle(needle) => {
                    turn(&mut needle.color_base);
                    turn(&mut needle.color_tip);
                }
                T::Broadleaf(leaf) => {
                    turn(&mut leaf.color_base);
                    turn(&mut leaf.color_edge);
                }
                T::Frond(frond) => {
                    turn(&mut frond.color_base);
                    turn(&mut frond.color_edge);
                }
                T::Reed(reed) => {
                    turn(&mut reed.color_base);
                    turn(&mut reed.color_tip);
                }
                T::Moss(moss) => {
                    turn(&mut moss.color_deep);
                    turn(&mut moss.color_tip);
                }
                T::LeafSprite(sprite) => {
                    turn(&mut sprite.leaf.color_base);
                    turn(&mut sprite.leaf.color_edge);
                }
                _ => continue,
            }
            turn(&mut material.base_color);
        }
        for child in &mut plant.children {
            self.colour_leaves(child);
        }
    }

    /// The colour a plant of `rgb` has. As light as it was, so that leaves
    /// keep their shadows.
    pub fn leaf(&self, rgb: [f32; 3]) -> [f32; 3] {
        if self.colours <= 0.0 {
            return rgb;
        }
        oklch_to_srgb(self.leaf_lch(srgb_to_oklch(rgb)))
    }

    fn leaf_lch(&self, [l, c, h]: [f32; 3]) -> [f32; 3] {
        let (hue, most, _) = self.leaves;
        let vivid = (c + VIVID).min(most);
        [
            l,
            c + (vivid - c) * self.colours,
            super::exotic::nudge_hue(h, hue, self.colours),
        ]
    }

    /// The colour of the sky and of what lies under it, where it is `rgb` in
    /// another world, `share` of the way.
    pub fn air(&self, rgb: [f32; 3], share: f32) -> [f32; 3] {
        turned(rgb, self.sky, self.colours * share, 0.05 * share)
    }

    fn air4(&self, [r, g, b, a]: [f32; 4], share: f32) -> [f32; 4] {
        let [r, g, b] = self.air([r, g, b], share);
        [r, g, b, a]
    }

    /// What one says of it beside the kinds of the world: nothing of most.
    pub fn words(&self, town: &Town) -> Option<String> {
        let mut said: Vec<Cow<str>> = Vec::new();
        if let Some(guests) = self.guests {
            let quarter = quarter(town).is_some();
            let whose = super::words::of(guests);
            match (quarter, self.led_by_guests) {
                (true, true) => said.push(format!("{whose} landmark and quarter").into()),
                (true, false) => said.push(format!("{whose} quarter").into()),
                (false, true) => said.push(format!("{whose} landmark").into()),
                (false, false) => {}
            }
        }
        if self.colours > 0.3 {
            said.push(format!("{} leaves", self.leaves.2).into());
        }
        (!said.is_empty()).then(|| format!("With {}", said.join(" and ")))
    }
}

/// The plots of `town` another people built on: the quarter of it nearest to
/// one of its corners, and of those the kind of house that most of them are.
/// A place of a few houses has no quarters.
pub fn quarter(town: &Town) -> Option<(crate::catalogue::StreetKind, Vec<usize>)> {
    /// The fewest houses of a quarter, and of the place round it.
    const FEWEST: usize = 4;
    let far = |i: usize| town.plots[i].lot.frame.at;
    let middle = town.landmark.frame.at;
    // Where the visitor sees it: of the houses nearer the arrival than the
    // landmark is, the one furthest off the way between them.
    let way = crate::room::land::unit([
        middle[0] - town.arrival.at[0],
        middle[1] - town.arrival.at[1],
    ]);
    let seen = |i: usize| {
        let at = far(i);
        let d = [at[0] - town.arrival.at[0], at[1] - town.arrival.at[1]];
        let (ahead, off) = (
            d[0] * way[0] + d[1] * way[1],
            (d[0] * way[1] - d[1] * way[0]).abs(),
        );
        off - (ahead - 70.0).abs() * 0.5
    };
    let corner = (0..town.plots.len()).max_by(|&a, &b| seen(a).total_cmp(&seen(b)))?;
    let mut near: Vec<usize> = (0..town.plots.len()).collect();
    near.sort_by(|&a, &b| {
        let off = |i| crate::room::land::apart(far(i), far(corner));
        off(a).total_cmp(&off(b)).then(a.cmp(&b))
    });
    near.truncate((town.plots.len() * 2).div_ceil(5));
    let count = |kind| near.iter().filter(|&&i| town.plots[i].kind == kind).count();
    let kind = crate::catalogue::StreetKind::ALL
        .into_iter()
        .max_by_key(|&kind| count(kind))?;
    near.retain(|&i| town.plots[i].kind == kind);
    (near.len() >= FEWEST && town.plots.len() >= near.len() + FEWEST).then_some((kind, near))
}

/// The age a people is of: guests come from another.
fn age(theme: ThemeArchetype) -> u8 {
    use ThemeArchetype as T;
    match theme {
        T::AncientClassical
        | T::Medieval
        | T::Nordic
        | T::FeudalJapan
        | T::Mesoamerican
        | T::Fantasy
        | T::GothicHorror
        | T::Pirate => 0,
        T::ModernCity
        | T::Suburban
        | T::RuralFarmland
        | T::IndustrialPark
        | T::CoastalResort
        | T::Roadside
        | T::CivicCampus
        | T::SportsRec
        | T::WildWest => 1,
        T::Cyberpunk
        | T::Steampunk
        | T::Solarpunk
        | T::SpaceOutpost
        | T::AlienOrganic
        | T::AlienMonolithic
        | T::PostApoc => 2,
    }
}

/// The small things of a theme one knows at a glance, however large, none of
/// which has to hang.
fn giants(theme: ThemeArchetype) -> &'static [&'static str] {
    use ThemeArchetype as T;
    match theme {
        T::AncientClassical => &["urn", "statue"],
        T::Medieval => &["lantern", "barrel_stack"],
        T::Nordic => &["runestone", "totem_pole"],
        T::FeudalJapan => &["bonsai", "stone_lantern"],
        T::Mesoamerican => &["idol", "calendar_stone"],
        T::ModernCity => &["traffic_cone", "pelican_bicycle"],
        T::Suburban => &["mailbox", "traffic_cone"],
        T::RuralFarmland => &["scarecrow", "beehive"],
        T::IndustrialPark => &["traffic_cone", "gear_pile"],
        T::CoastalResort => &["beach_umbrella", "deck_chair"],
        T::Roadside => &["vending_machine", "traffic_cone"],
        T::CivicCampus => &["bench", "statue"],
        T::SportsRec => &["goalpost", "bench"],
        T::Cyberpunk => &["vending_machine", "neon_kiosk"],
        T::Steampunk => &["gear_pile", "gas_lamp"],
        T::Solarpunk => &["planter", "beehive"],
        T::SpaceOutpost => &["rover", "cargo_crate"],
        T::Fantasy => &["glow_mushroom", "lantern"],
        T::GothicHorror => &["gargoyle", "gravestone"],
        T::AlienOrganic => &["egg_sac", "glow_mushroom"],
        T::AlienMonolithic => &["floating_cube", "light_disc"],
        T::PostApoc => &["tire_stack", "traffic_cone"],
        T::WildWest => &["wagon", "scarecrow"],
        T::Pirate => &["barrel_stack", "lantern"],
    }
}

fn turned(rgb: [f32; 3], hue: f32, share: f32, vivid: f32) -> [f32; 3] {
    if share <= 0.0 {
        return rgb;
    }
    let [l, c, h] = srgb_to_oklch(rgb);
    let h = super::exotic::nudge_hue(h, hue, share);
    oklch_to_srgb([l, c + vivid * share, h])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seed: u64, strange: f32) -> Strangeness {
        let mut recipe = Recipe::for_seed(seed);
        recipe.sliders.strange = strange;
        Strangeness::of(&recipe)
    }

    /// Whoever moves the slider up meets one thing after another: nothing
    /// under the middle, everything at the end, and what has come in stays
    /// what it is.
    #[test]
    fn strange_things_come_in_one_by_one() {
        for seed in 0..300 {
            let everyday = at(seed, 0.5);
            assert_eq!(everyday.guests, None);
            assert_eq!(everyday.giant, None);
            assert_eq!(everyday.colours, 0.0);
            let last = at(seed, 1.0);
            assert!(last.guests.is_some() && last.led_by_guests, "{seed}");
            assert!(last.giant.is_some(), "{seed}");
            assert_eq!(last.colours, 1.0);
            let mut before = everyday;
            for step in 1..=20 {
                let now = at(seed, 0.5 + step as f32 * 0.025);
                assert!(now.colours >= before.colours);
                assert!(before.guests.is_none() || now.guests == before.guests);
                assert!(before.giant.is_none() || now.giant == before.giant);
                assert!(now.led_by_guests >= before.led_by_guests);
                assert!(now.guests.is_some() || !now.led_by_guests);
                before = now;
            }
        }
    }

    /// Every small thing that may be a giant is in the Catalogue, and small.
    #[test]
    fn every_giant_is_a_small_thing() {
        for theme in ThemeArchetype::ALL {
            for slug in giants(theme) {
                let entry = crate::catalogue::by_slug(slug).expect(slug);
                assert!(entry.footprint().clearance <= 4.5, "{slug} is large");
            }
        }
    }

    /// A leaf of another colour is as light as it was, and one of an everyday
    /// world is the very same.
    #[test]
    fn a_turned_leaf_keeps_its_lightness() {
        let green = [0.22, 0.42, 0.12];
        let [light, _, hue] = srgb_to_oklch(green);
        for seed in 0..60 {
            assert_eq!(at(seed, 0.4).leaf(green), green);
            let [l, _, h] = srgb_to_oklch(at(seed, 1.0).leaf(green));
            assert!((l - light).abs() < 0.05, "{seed}: {light} is {l}");
            assert!((h - hue).abs() > 20.0, "{seed}: {hue} is still {h}");
        }
    }
}
