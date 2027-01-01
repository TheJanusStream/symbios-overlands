//! What a place's streets and squares are paved with, and how they are
//! painted (#2117).

use super::style::Style;
use super::{Lot, Street, Town};
use crate::pds::terrain::{SovereignMaterialConfig, SovereignSplatRule};
use crate::pds::texture::SovereignTextureConfig;
use crate::pds::types::{Fp, Fp3, Fp64};
use crate::pds::{Fp2, SovereignTrack};
use crate::room::land::points;
use crate::seeded::{BiomeArchetype, ThemeArchetype};

/// The narrowest way painted at a width of its own (m): what is narrower is a
/// lane, and all lanes are painted alike.
pub(super) const WIDE: f32 = 3.4;

/// The widest strip a square is painted in (m), and how far the next lies
/// over it.
const STRIP: f32 = 14.0;

/// Whether snow lies on the mountains of `biome`, in the ground's fourth
/// layer.
fn keeps_snow(biome: BiomeArchetype) -> bool {
    use BiomeArchetype::*;
    matches!(biome, Alpine | Boreal | Tundra | Glacial)
}

/// The layers that are what bare earth is elsewhere in `biome`: where snow
/// lies the second one paves, and the ground's own first layer is scree or
/// thin turf up to the snow line - on a glacier, the snow itself.
pub fn bare_layers(biome: BiomeArchetype) -> &'static [u8] {
    match biome {
        BiomeArchetype::Glacial => &[0, 3],
        _ if keeps_snow(biome) => &[0],
        _ => &[1],
    }
}

/// How far up from the sea a glacier's ice is bare (m).
pub const BARE_ICE: f32 = 0.9;

/// Lays the paving into the ground's fourth layer, and says which layer
/// paves: where the climate keeps snow in that one, the second, whose bare
/// earth the ground below it takes in, up to the snow line. On a glacier the
/// snow comes down to it instead: blue ice under a whole town was the sea it
/// stood in, to whoever looked down on it. `shore` is where that ice ends, as
/// the ground's rules say heights.
pub fn lay(
    style: &Style,
    biome: BiomeArchetype,
    shore: f32,
    material: &mut SovereignMaterialConfig,
) -> u8 {
    let paves = if keeps_snow(biome) { 1 } else { 3 };
    let paved = if style.trodden {
        trodden(style.theme)
    } else {
        texture(style.theme)
    };
    material.layer_repeats[paves] = Fp(repeats(&paved));
    material.layers[paves] = paved;
    if biome == BiomeArchetype::Glacial {
        material.rules[0].height_max = Fp(shore);
        material.rules[3].height_min = Fp(shore);
    } else if paves == 1 {
        material.rules[0].height_max = material.rules[1].height_max;
    }
    // Nothing but a way is painted with it.
    material.rules[paves] = SovereignSplatRule {
        height_min: Fp(1.0),
        height_max: Fp(1.0),
        slope_min: Fp(0.99),
        slope_max: Fp(1.0),
        sharpness: Fp(8.0),
    };
    paves as u8
}

/// Lays what `theme` walks on into the layer a square of real Berlin paints
/// its streets and squares with (#2162): the third, whose rock nothing else
/// there shows.
pub fn lay_in_berlin(theme: ThemeArchetype, material: &mut SovereignMaterialConfig) {
    /// The layer of a core's street space
    /// (`terrain::geo::ground::layer`, in the game's crate).
    const STREETS: usize = 2;
    let paved = toned(walks(theme));
    material.layer_repeats[STREETS] = Fp(repeats(&paved));
    material.layers[STREETS] = paved;
}

/// What a theme walks on beside a carriageway: where its own streets are
/// asphalt or a farm's earth, slabs and field stones of the same colours.
fn walks(theme: ThemeArchetype) -> SovereignTextureConfig {
    use crate::pds::texture::{
        SovereignCobblestoneConfig as Cobbles, SovereignPaversConfig as Pavers,
    };
    use ThemeArchetype as T;
    let slabs = |stone: [f32; 3], between: [f32; 3], scale: f64| {
        SovereignTextureConfig::Pavers(Pavers {
            color_stone: Fp3(stone),
            color_grout: Fp3(between),
            scale: Fp64(scale),
            // Laid close: a wide joint read as a ridge from over a metre up.
            grout_width: Fp64(0.03),
            // As much of its own colour for a dark stone as for a light one.
            cell_variance: Fp64(f64::from(stone[1]) * 0.36),
            normal_strength: Fp(1.4),
            ..Default::default()
        })
    };
    match theme {
        // The grey granite of Berlin's own walks.
        T::ModernCity => slabs([0.37, 0.36, 0.35], [0.19, 0.18, 0.17], 4.0),
        T::Suburban => slabs([0.50, 0.47, 0.42], [0.30, 0.27, 0.23], 7.0),
        T::Roadside => slabs([0.47, 0.41, 0.33], [0.26, 0.22, 0.17], 5.0),
        T::SportsRec => slabs([0.48, 0.42, 0.37], [0.28, 0.23, 0.19], 6.0),
        T::Cyberpunk => slabs([0.085, 0.085, 0.11], [0.03, 0.03, 0.04], 4.0),
        T::RuralFarmland => SovereignTextureConfig::Cobblestone(Cobbles {
            color_stone: Fp3([0.44, 0.39, 0.33]),
            color_mud: Fp3([0.30, 0.23, 0.15]),
            scale: Fp64(10.0),
            ..Default::default()
        }),
        _ => texture(theme),
    }
}

/// `paving` no brighter than a whole city's walks can be. What is a street's
/// width in a town lies round every house and over every square here, and a
/// limed white of a street's width reads as snow from above.
fn toned(mut paving: SovereignTextureConfig) -> SovereignTextureConfig {
    use SovereignTextureConfig as Tex;
    /// The brightest its stones are, in linear light.
    const BRIGHTEST: f32 = 0.33;
    let colours: Vec<&mut Fp3> = match &mut paving {
        Tex::Pavers(t) => vec![&mut t.color_stone, &mut t.color_grout],
        Tex::Cobblestone(t) => vec![&mut t.color_stone, &mut t.color_mud],
        Tex::Concrete(t) => vec![&mut t.color_base, &mut t.color_pit],
        Tex::Gravel(t) => vec![&mut t.color_stone, &mut t.color_dark, &mut t.color_fines],
        Tex::Encaustic(t) => vec![&mut t.color_a, &mut t.color_b, &mut t.color_grout],
        Tex::Plank(t) => vec![&mut t.color_wood_light, &mut t.color_wood_dark],
        _ => return paving,
    };
    let light = |c: &Fp3| 0.2126 * c.0[0] + 0.7152 * c.0[1] + 0.0722 * c.0[2];
    let brightest = colours.iter().map(|c| light(c)).fold(0.0, f32::max);
    if brightest > BRIGHTEST {
        for colour in colours {
            colour.0 = colour.0.map(|c| c * BRIGHTEST / brightest);
        }
    }
    paving
}

/// What feet and wheels make of a camp's ground: earth, but for those who
/// bring their floor with them or walk on none.
fn trodden(theme: ThemeArchetype) -> SovereignTextureConfig {
    use ThemeArchetype as T;
    let (dry, moist) = match theme {
        T::FeudalJapan
        | T::RuralFarmland
        | T::Cyberpunk
        | T::SpaceOutpost
        | T::AlienOrganic
        | T::AlienMonolithic
        | T::WildWest
        | T::Pirate => return texture(theme),
        T::AncientClassical | T::Mesoamerican | T::CoastalResort => {
            ([0.70, 0.55, 0.38], [0.52, 0.38, 0.24])
        }
        T::Fantasy | T::Solarpunk => ([0.55, 0.43, 0.32], [0.36, 0.30, 0.18]),
        T::GothicHorror | T::IndustrialPark | T::Steampunk => {
            ([0.34, 0.28, 0.23], [0.20, 0.16, 0.13])
        }
        _ => ([0.50, 0.38, 0.26], [0.33, 0.24, 0.16]),
    };
    SovereignTextureConfig::Ground(crate::pds::texture::SovereignGroundConfig {
        color_dry: Fp3(dry),
        color_moist: Fp3(moist),
        ..Default::default()
    })
}

/// How many times to the ground's own tile of eleven metres and more a paving
/// repeats: what is laid stone by stone is seen from a metre and a half, and a
/// tile of under four metres has room for its joints.
fn repeats(paving: &SovereignTextureConfig) -> f32 {
    use SovereignTextureConfig as T;
    match paving {
        T::Ground(_) | T::Sand(_) | T::Obsidian(_) => 1.0,
        T::Concrete(_) => 2.0,
        _ => 3.0,
    }
}

/// What each theme walks on, in stones to a tile ([`repeats`]). In a colour of
/// its own: a street is a third of what a visitor sees first.
fn texture(theme: ThemeArchetype) -> SovereignTextureConfig {
    use crate::pds::texture::{
        SovereignAsphaltConfig as Asphalt, SovereignBrickConfig as Brick,
        SovereignChitinConfig as Chitin, SovereignCobblestoneConfig as Cobbles,
        SovereignConcreteConfig as Concrete, SovereignCrackedEarthConfig as Cracked,
        SovereignEncausticConfig as Tiles, SovereignGravelConfig as Gravel,
        SovereignGroundConfig as Earth, SovereignPaversConfig as Pavers,
        SovereignPlankConfig as Planks, SovereignSandConfig as Sand,
    };
    use SovereignTextureConfig as Tex;
    use ThemeArchetype as T;
    let cobbles = |stone: [f32; 3], between: [f32; 3], scale: f64| {
        Tex::Cobblestone(Cobbles {
            color_stone: Fp3(stone),
            color_mud: Fp3(between),
            scale: Fp64(scale),
            ..Default::default()
        })
    };
    let asphalt = |base: [f32; 3], grain: [f32; 3], rough: f64| {
        Tex::Asphalt(Asphalt {
            color_base: Fp3(base),
            color_aggregate: Fp3(grain),
            aggregate_scale: Fp64(38.0),
            aggregate_density: Fp64(0.16),
            stain_level: Fp64(0.12),
            normal_strength: Fp(1.2),
            roughness: Fp64(rough),
            ..Default::default()
        })
    };
    let slabs = |stone: [f32; 3], between: [f32; 3], scale: f64| {
        Tex::Pavers(Pavers {
            color_stone: Fp3(stone),
            color_grout: Fp3(between),
            scale: Fp64(scale),
            ..Default::default()
        })
    };
    let earth = |dry: [f32; 3], moist: [f32; 3]| {
        Tex::Ground(Earth {
            color_dry: Fp3(dry),
            color_moist: Fp3(moist),
            ..Default::default()
        })
    };
    let tiles = |a: [f32; 3], b: [f32; 3], grout: [f32; 3]| {
        Tex::Encaustic(Tiles {
            color_a: Fp3(a),
            color_b: Fp3(b),
            color_grout: Fp3(grout),
            glaze_roughness: Fp64(0.15),
            scale: Fp64(4.0),
            ..Default::default()
        })
    };
    match theme {
        // Great slabs of travertine.
        T::AncientClassical => slabs([0.70, 0.64, 0.53], [0.42, 0.37, 0.29], 3.0),
        T::Medieval => cobbles([0.50, 0.46, 0.41], [0.24, 0.19, 0.14], 11.0),
        // A road of logs, as in a wharf town.
        T::Nordic => Tex::Plank(Planks {
            color_wood_light: Fp3([0.50, 0.41, 0.31]),
            color_wood_dark: Fp3([0.29, 0.22, 0.16]),
            plank_count: Fp64(9.0),
            ..Default::default()
        }),
        // Raked gravel, nearly white.
        T::FeudalJapan => Tex::Gravel(Gravel {
            color_stone: Fp3([0.66, 0.63, 0.57]),
            color_dark: Fp3([0.40, 0.38, 0.34]),
            color_fines: Fp3([0.56, 0.53, 0.47]),
            scale: Fp64(20.0),
            ..Default::default()
        }),
        // The white limed ways of the Maya.
        T::Mesoamerican => Tex::Concrete(Concrete {
            color_base: Fp3([0.80, 0.74, 0.62]),
            color_pit: Fp3([0.60, 0.52, 0.41]),
            formwork_lines: Fp64(0.0),
            ..Default::default()
        }),
        T::ModernCity => asphalt([0.10, 0.10, 0.11], [0.32, 0.31, 0.30], 0.9),
        T::Suburban => asphalt([0.24, 0.23, 0.23], [0.46, 0.43, 0.40], 0.95),
        T::RuralFarmland => earth([0.50, 0.37, 0.23], [0.32, 0.22, 0.13]),
        T::IndustrialPark => Tex::Concrete(Concrete {
            color_base: Fp3([0.46, 0.46, 0.45]),
            color_pit: Fp3([0.27, 0.27, 0.27]),
            ..Default::default()
        }),
        // A promenade in cream and sea blue.
        T::CoastalResort => tiles([0.86, 0.79, 0.65], [0.33, 0.55, 0.62], [0.74, 0.70, 0.62]),
        T::Roadside => asphalt([0.15, 0.13, 0.12], [0.44, 0.38, 0.32], 0.95),
        T::CivicCampus => Tex::Brick(Brick {
            color_brick: Fp3([0.52, 0.25, 0.17]),
            color_mortar: Fp3([0.60, 0.55, 0.47]),
            scale: Fp64(12.0),
            ..Default::default()
        }),
        // The red of a running track.
        T::SportsRec => asphalt([0.55, 0.17, 0.11], [0.68, 0.30, 0.20], 0.9),
        // Black, and wet.
        T::Cyberpunk => asphalt([0.035, 0.035, 0.05], [0.16, 0.15, 0.20], 0.5),
        T::Steampunk => tiles([0.52, 0.27, 0.17], [0.17, 0.34, 0.31], [0.46, 0.40, 0.30]),
        // Stone with moss growing in its joints.
        T::Solarpunk => cobbles([0.68, 0.61, 0.48], [0.25, 0.40, 0.13], 7.0),
        T::SpaceOutpost => Tex::Concrete(Concrete {
            color_base: Fp3([0.70, 0.69, 0.67]),
            color_pit: Fp3([0.52, 0.42, 0.34]),
            formwork_lines: Fp64(2.0),
            ..Default::default()
        }),
        T::Fantasy => cobbles([0.56, 0.49, 0.64], [0.72, 0.64, 0.52], 8.0),
        T::GothicHorror => cobbles([0.23, 0.24, 0.28], [0.09, 0.09, 0.10], 11.0),
        T::AlienOrganic => Tex::Chitin(Chitin {
            color: Fp3([0.34, 0.16, 0.36]),
            color_deep: Fp3([0.09, 0.10, 0.14]),
            scale: Fp64(7.0),
            ..Default::default()
        }),
        T::AlienMonolithic => Tex::Obsidian(Default::default()),
        // What was a road once.
        T::PostApoc => Tex::CrackedEarth(Cracked {
            color_plate: Fp3([0.31, 0.29, 0.26]),
            color_crack: Fp3([0.52, 0.42, 0.28]),
            crack_width: Fp64(0.02),
            scale: Fp64(9.0),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
        // Dust that wheels and hooves have packed.
        T::WildWest => earth([0.67, 0.50, 0.32], [0.49, 0.34, 0.20]),
        // Sand between white shells.
        T::Pirate => Tex::Sand(Sand {
            color_crest: Fp3([0.84, 0.76, 0.60]),
            color_trough: Fp3([0.66, 0.56, 0.41]),
            ripple_count: Fp64(4.0),
            ..Default::default()
        }),
    }
}

/// The strips `square` is painted in, side by side, of its own width in all.
fn strips(square: &Lot) -> Vec<([[f32; 2]; 2], f32)> {
    let [w, d] = square.half;
    let count = (2.0 * w / STRIP).ceil().max(1.0);
    let wide = 2.0 * w / count;
    (0..count as usize)
        .map(|k| {
            let x = -w + wide * (k as f32 + 0.5);
            // A strip's ends are round: they stop half its width short.
            let end = (d - wide * 0.32).max(0.5);
            (
                [[x, -end], [x, end]].map(|p| square.frame.out(p)),
                wide + 1.0,
            )
        })
        .collect()
}

impl Town {
    /// Its narrow ways, which the paths' own layer paints.
    pub fn lanes(&self) -> Vec<Vec<Fp2>> {
        self.streets
            .iter()
            .filter(|street| street.width < WIDE)
            .map(|street| points(&street.line))
            .collect()
    }

    /// Its streets and squares as tracks, the paved ones in `paving`. Where
    /// that is the paths' own layer, all are.
    pub fn painted(&self, paving: u8) -> Vec<SovereignTrack> {
        let layer = |paved: bool| paved.then_some(paving).filter(|&layer| layer != 1);
        let street = |street: &Street| SovereignTrack {
            line: points(&street.line),
            width: Fp(street.painted),
            layer: layer(street.paved),
        };
        let wide = self.streets.iter().filter(|street| street.width >= WIDE);
        let squares = self.squares.iter().flat_map(strips);
        wide.map(street)
            .chain(squares.map(|(line, width)| SovereignTrack {
                line: points(&line),
                width: Fp(width),
                layer: layer(true),
            }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::sanitize::Sanitize as _;

    /// What a style paves with is what its visitors read from the record: no
    /// number of it past what a texture may hold.
    #[test]
    fn every_paving_is_within_its_textures_bounds() {
        let mut past = Vec::new();
        for theme in ThemeArchetype::ALL {
            for drawn in [texture(theme), trodden(theme), toned(walks(theme))] {
                let mut read = drawn.clone();
                read.sanitize();
                let [drawn, read] = [&drawn, &read].map(|t| serde_json::to_value(t).unwrap());
                if drawn != read {
                    past.push(format!("{theme:?}: {drawn}\n   reads {read}"));
                }
            }
        }
        assert!(past.is_empty(), "{}", past.join("\n"));
    }

    /// Nobody builds on a glacier's blue ice: seen from above, that was a
    /// town in the sea.
    #[test]
    fn no_house_stands_on_bare_ice() {
        use crate::seeded::Recipe;
        for seed in 0..24 {
            let mut recipe = Recipe::for_seed(seed);
            recipe.biome = BiomeArchetype::Glacial;
            let outline = crate::room::build::outline(recipe);
            let top = outline.land.quiet.sea + BARE_ICE;
            for plot in &outline.town.plots {
                let [x, z] = plot.lot.frame.at;
                let y = outline.probe.height_at([x, z]);
                assert!(
                    y > top,
                    "seed {seed}: a house at {x:.0}, {z:.0} stands on ice, {y:.1} m"
                );
            }
        }
    }
}
