//! The places to find of a composed world, wired (#2120): their ground, their
//! trails, and what stands there.

use super::World;
use super::ground::{settlement_probe_in_steps, walking_probe_in_steps};
use crate::pace::Pace;
use crate::pds::generator::{GeneratorKind, Placement};
use crate::pds::{Fp, Fp2, LandShapeKind};
use crate::room::afoot::{Afoot, Door};
use crate::room::dwellers;
use crate::room::finds::made::{Bearer, Coats, Light};
use crate::room::finds::stand::{self, Known, Stock, furnish};
use crate::room::finds::{Asked, Finds, choose};
use crate::room::games;
use crate::room::land::{Frame, Roll, points};
use crate::room::town::{Lot, Town};
use crate::room::woods::Grove;
use crate::seeded::names::{FIND, SETTLEMENT_PROP};
use crate::seeded::{Aspect, Recipe};

/// What a world has to be found, and how each is known.
pub(super) struct Sited {
    finds: Finds,
    known: Vec<Known>,
    /// The ground as one walks it round all of that.
    walked: Afoot,
    /// All that stands beside the houses, those places with it, and how wide
    /// (m).
    stood: Vec<([f32; 2], f32)>,
    coats: Coats,
}

impl World<'_> {
    /// All that stands so far beside the houses, and how wide (m), from the
    /// placement `from` on.
    fn stood(&self, from: usize) -> Vec<([f32; 2], f32)> {
        self.placements[from..]
            .iter()
            .filter_map(|placement| match placement {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water_clearance,
                    ..
                } if avoid_water_clearance.0 > 0.0 && !stand::is_step(generator_ref) => {
                    let [x, _, z] = transform.translation.0;
                    Some(([x, z], avoid_water_clearance.0 * transform.scale.0[0]))
                }
                _ => None,
            })
            .collect()
    }

    /// Sites the places to find, once all else stands, and builds them.
    pub(super) async fn hide(
        &mut self,
        recipe: &Recipe,
        town: &Town,
        woods: &[Grove],
        water: &[([f32; 2], f32)],
        pace: &mut Pace,
    ) -> Sited {
        let before = self.placements.len();
        let mut built = self.stood(0);
        // Its small things that stand in sets, and its lake.
        built.extend(
            town.things
                .iter()
                .map(|thing| (thing.stand.frame.at, thing.stand.room)),
        );
        built.extend(water);
        let (mut fields, mut shapes) = (Vec::new(), 0);
        let (mut ground, sea) = (None, self.water_y);
        if let Some(terrain) = self.terrain_mut() {
            ground = Some(walking_probe_in_steps(terrain, sea, pace).await);
            shapes = terrain.shapes.len();
            fields.extend(terrain.paths.fields.iter().map(|field| {
                // A compass bearing: north is -Z, and east +X at 90 degrees.
                let bearing = field.bearing.0.to_radians();
                let along = [libm::sinf(bearing), -libm::cosf(bearing)];
                Lot {
                    frame: Frame::new(field.center.0, along),
                    half: [field.size.0[1] * 0.5, field.size.0[0] * 0.5],
                }
            }));
        }
        // A lake's water is a square, and stands in its corners too where the
        // land lies low: no way leads through one.
        fields.extend(water.iter().map(|&(at, half)| Lot {
            frame: Frame::new(at, [0.0, 1.0]),
            half: [half; 2],
        }));
        pace.rest().await;
        let (finds, _) = choose(&Asked {
            recipe,
            town,
            probe: &self.probe,
            ground: ground.as_ref().unwrap_or(&self.probe),
            built: &built,
            fields: &fields,
            woods,
            shapes,
        });
        self.shape(&finds.shapes);
        self.settle(&finds, pace).await;
        // Near enough, to somebody who walks it, the land read anew: that
        // takes thirty times as long.
        let ground = ground.map(|ground| ground.shaped(&finds.shapes));
        pace.rest().await;
        self.paint(finds.trails.iter().map(|line| points(line)));
        let has: Vec<&'static str> = crate::catalogue::entries()
            .iter()
            .map(|entry| entry.slug())
            .filter(|slug| {
                // What draws a grammar stands with a seed of its own.
                self.generators
                    .get(&format!("{SETTLEMENT_PROP}{slug}"))
                    .is_some_and(|built| !built.draws_a_grammar())
            })
            .collect();
        let mut roll = Roll::new(recipe.seed_of(Aspect::Place) ^ self.seeds.land ^ FURNISH_SALT);
        let coats = self.coats(&mut roll);
        let mut stock = Stock::new(
            self.did,
            self.scene.theme,
            self.scene.prosperity,
            recipe.sliders.strange,
            coats,
            has,
        );
        let known = furnish(&finds, &self.probe, &mut stock, &mut roll);
        debug_assert!(
            stock
                .generators
                .iter()
                .all(|(name, _)| name.starts_with(FIND))
        );
        self.generators.extend(stock.generators);
        self.placements.extend(stock.placements);
        pace.rest().await;
        // What stands at the places is walked round as well, on the ground as
        // it is now.
        let asked = Asked {
            recipe,
            town,
            probe: &self.probe,
            ground: ground.as_ref().unwrap_or(&self.probe),
            built: &built,
            fields: &fields,
            woods,
            shapes,
        };
        let mut walked = asked.afoot();
        let stood = self.stood(before);
        for &(at, r) in &stood {
            // One walks close by a lamp; the streets' shoulder is for walls.
            walked.stand(at, r);
        }
        if let Some(through) = &finds.through {
            walked.open(Door {
                ends: through.ends.map(|end| end.at),
                long: through.long(),
            });
        }
        Sited {
            finds,
            known,
            walked,
            stood: built.into_iter().chain(stood).collect(),
            coats,
        }
    }

    /// Lifts the even ground of each place to where the land lay before. The
    /// engine reads a level's height off the land its shapes were laid on, and
    /// only then does the rain fill the dips: in a low basin the round would
    /// be a pit, with water in it.
    async fn settle(&mut self, finds: &Finds, pace: &mut Pace) {
        const NOTHING: f32 = 0.15;
        let sea = self.water_y;
        let Some(terrain) = self.terrain_mut() else {
            return;
        };
        // Read as the sites were: like against like, and a sixth of the cost.
        let now = settlement_probe_in_steps(terrain, sea, pace).await;
        let places = finds.finds.iter().filter(|find| find.cave.is_none());
        let lifts: Vec<_> = places
            .map(|find| {
                let off = self.probe.height_between(find.at) - now.height_between(find.at);
                (find.at, off)
            })
            .filter(|(_, off)| off.abs() > NOTHING)
            .collect();
        let Some(terrain) = self.terrain_mut() else {
            return;
        };
        for (at, off) in lifts {
            let mut levels = terrain.shapes.iter_mut().rev().filter_map(|shape| {
                shape.piece_mut().filter(|piece| {
                    piece.kind == LandShapeKind::Level && piece.points.first() == Some(&Fp2(at))
                })
            });
            if let Some(level) = levels.next() {
                level.height = Fp(level.height.0 + off);
            }
        }
    }

    /// Paints `lines` on the ground, as many as there is room for.
    pub(super) fn paint(&mut self, lines: impl Iterator<Item = Vec<Fp2>>) {
        if let Some(terrain) = self.terrain_mut() {
            let room = crate::pds::limits::MAX_PATH_LINES.saturating_sub(terrain.paths.lines.len());
            terrain.paths.lines.extend(lines.take(room));
            let reach = terrain.reach();
            terrain.paths.sanitize_within(reach);
        }
    }

    /// Lays out the world's game, where its recipe has one.
    pub(super) fn play(&mut self, recipe: &Recipe, town: &Town, sited: &Sited) {
        let laid = games::lay(&games::Asked {
            recipe,
            town,
            probe: &self.probe,
            walked: &sited.walked,
            stood: &sited.stood,
            finds: &sited.finds,
            known: &sited.known,
            coats: sited.coats,
        });
        if let Some(laid) = laid {
            self.generators.extend(laid.generators);
            self.placements.extend(laid.placements);
            self.paint(laid.worn.iter().map(|line| points(line)));
        }
    }

    /// Settles those who live there (#2160).
    pub(super) fn populate(
        &mut self,
        recipe: &Recipe,
        town: &Town,
        sited: &Sited,
        woods: &[Grove],
        lakes: &[([f32; 2], f32)],
    ) {
        let homes = dwellers::choose(&dwellers::Asked {
            recipe,
            town,
            probe: &self.probe,
            walked: &sited.walked,
            woods,
            lakes,
            stood: &sited.stood,
            seed: self.seeds.life,
        });
        self.house(homes);
    }

    /// Puts `homes` into the record.
    pub(super) fn house(&mut self, homes: Vec<dwellers::Home>) {
        for (name, piece, stands) in dwellers::pieces(homes) {
            self.generators.insert(name, piece);
            self.placements.push(stands);
        }
    }

    /// What its plain things are made of.
    fn coats(&self, roll: &mut Roll) -> Coats {
        const PAINTS: [[f32; 3]; 6] = [
            [0.62, 0.13, 0.1],
            [0.1, 0.3, 0.46],
            [0.8, 0.52, 0.12],
            [0.13, 0.36, 0.25],
            [0.44, 0.16, 0.36],
            [0.72, 0.3, 0.24],
        ];
        const WOODS: [[f32; 3]; 4] = [
            [0.42, 0.29, 0.17],
            [0.5, 0.4, 0.28],
            [0.34, 0.22, 0.13],
            [0.52, 0.5, 0.46],
        ];
        // Stone that was carried here and cut is paler than the cliff it lay in.
        let pale = |rock: [f32; 3], least: f32| {
            let most = rock.iter().copied().fold(0.01, f32::max);
            let up = (least / most).max(1.0);
            rock.map(|c| (c * up).min(1.0) * 0.8 + least * 0.2)
        };
        Coats {
            stone: pale(self.palette.rock_stone, 0.66),
            gap: pale(self.palette.rock_gap, 0.36),
            light: light(self.scene.theme),
            bearer: bearer(self.scene.theme),
            wood: roll.pick(&WOODS),
            paint: roll.pick(&PAINTS),
            glow: glow(self.scene.theme, roll),
        }
    }
}

const FURNISH_SALT: u64 = 0x2120_57A9_2120_57A9;

/// The form of a theme's lights.
fn light(theme: crate::seeded::ThemeArchetype) -> Light {
    use crate::seeded::ThemeArchetype::*;
    match theme {
        FeudalJapan | Suburban | RuralFarmland | CivicCampus | WildWest | Pirate => Light::Lantern,
        ModernCity | IndustrialPark | CoastalResort | Roadside | SportsRec | Cyberpunk
        | SpaceOutpost | Solarpunk => Light::Globe,
        Fantasy | AlienOrganic | AlienMonolithic => Light::Shard,
        _ => Light::Torch,
    }
}

/// What a theme writes on.
fn bearer(theme: crate::seeded::ThemeArchetype) -> Bearer {
    use crate::seeded::ThemeArchetype::*;
    match theme {
        Medieval | RuralFarmland | WildWest | Pirate | PostApoc => Bearer::Post,
        AncientClassical | Nordic | Mesoamerican | GothicHorror => Bearer::Stone,
        FeudalJapan => Bearer::Tablet,
        Cyberpunk | ModernCity | Roadside | SportsRec => Bearer::Neon,
        Fantasy | AlienOrganic | AlienMonolithic | SpaceOutpost => Bearer::Pane,
        _ => Bearer::Plate,
    }
}

/// What a theme's lamps shine in.
fn glow(theme: crate::seeded::ThemeArchetype, roll: &mut Roll) -> [f32; 3] {
    use crate::seeded::ThemeArchetype::*;
    const FIRE: [f32; 3] = [1.0, 0.52, 0.16];
    let pool: &[[f32; 3]] = match theme {
        Cyberpunk => &[[1.0, 0.16, 0.6], [0.1, 0.8, 1.0]],
        Fantasy => &[[0.55, 0.35, 1.0], [0.2, 0.9, 0.75]],
        AlienOrganic => &[[0.35, 1.0, 0.5], [0.9, 0.3, 0.6]],
        AlienMonolithic | SpaceOutpost => &[[0.35, 0.75, 1.0], [0.8, 0.9, 1.0]],
        GothicHorror => &[[0.4, 1.0, 0.55], FIRE],
        Solarpunk => &[[1.0, 0.78, 0.36], [0.5, 1.0, 0.6]],
        _ => &[FIRE, [1.0, 0.62, 0.26]],
    };
    roll.pick(pool)
}

/// The lakes among the terrain's children: where, and half as wide as the
/// square is that their water stands in (m).
pub(super) fn lakes(world: &World) -> Vec<([f32; 2], f32)> {
    let Some(base) = world.generators.get("base_terrain") else {
        return Vec::new();
    };
    let GeneratorKind::Terrain(terrain) = &base.kind else {
        return Vec::new();
    };
    let reach = terrain.reach();
    base.children
        .iter()
        .filter(|child| {
            matches!(child.kind, GeneratorKind::Water { .. }) && child.transform.scale.0[0] < 0.9
        })
        .map(|child| {
            let [x, _, z] = child.transform.translation.0;
            ([x, z], child.transform.scale.0[0] * reach)
        })
        .collect()
}
