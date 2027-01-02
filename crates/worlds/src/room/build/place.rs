//! A composed world's place, wired: its buildings, its houses and its gardens,
//! its signature feature, what its farm grows, and the ways between them.

use super::World;
use super::growth::{Growth, stand_name};
use crate::catalogue::Craft;
use crate::foundation::MEMBER_SINK;
use crate::grown::scale_about_ground;
use crate::pace::Pace;
use crate::pds::generator::{Generator, GeneratorKind, Placement};
use crate::pds::types::{Fp, Fp3, Fp4, TransformData};
use crate::room::crafts::{Ground, Jetty, Kept, Siting};
use crate::room::feature::{FeatureKind, SignatureFeature};
use crate::room::fields::{Farm, FarmPlaces};
use crate::room::town::dress::{Dressed, crowd, trees};
use crate::room::town::{Lot, Town};
use crate::room::viewpoint::Viewpoint;
use crate::room::woods::Grove;
use crate::seeded::names::SETTLEMENT_PROP;
use crate::{SettlementMember, SettlementPlan};

/// How wide a seeded settlement's paths are (m, #1779): a footway.
const PATH_WIDTH: f32 = 2.5;

/// The generator a seeded world's gulls are placed by (#1782), and their
/// stream's salt.
pub(crate) const GULLS: &str = "life_gulls";
const GULL_STREAM_SALT: u64 = 0x1782_6011_1782_6011;

/// How much of its dirt a seeded path shows at its middle (#1779), by the
/// biome the world grows: trampled snow shows its earth less than a meadow
/// path, which a dirt layer at full share would paint as a dark smear.
fn path_share(biome: crate::seeded::scene::BiomeArchetype) -> f32 {
    use crate::seeded::scene::BiomeArchetype::*;
    match biome {
        Glacial | Tundra | Alpine => 0.45,
        Arid | Badlands | Volcanic => 0.7,
        _ => 0.85,
    }
}

/// What a world has round its place, each clear of those before it.
pub(super) struct Round {
    pub feature: Option<SignatureFeature>,
    pub jetty: Option<Jetty>,
    pub farm: FarmPlaces,
    pub woods: Vec<Grove>,
}

/// What [`World::site_round`] keeps clear of, and what it sites.
pub(super) struct Asked<'a> {
    pub town: &'a Town,
    pub plan: &'a SettlementPlan,
    pub viewpoint: &'a Viewpoint,
    /// What stands at the arrival, and how wide (m).
    pub arrival: Vec<([f32; 2], f32)>,
    pub farm: Option<Farm>,
}

impl World<'_> {
    /// Finds the ground for what stands round the place: the signature
    /// feature (#1781), clear of all that stands and of the view down to the
    /// landmark; a jetty and a track (#1782); a farm's fields and its orchard
    /// (#1791); and the woods (#2090), on what is left.
    pub(super) async fn site_round(
        &self,
        asked: Asked<'_>,
        growth: &Growth,
        pace: &mut Pace,
    ) -> Round {
        let Asked {
            town,
            plan,
            viewpoint,
            arrival,
            farm,
        } = asked;
        let streets: Vec<Vec<[f32; 2]>> = town
            .streets
            .iter()
            .map(|street| street.line.clone())
            .collect();
        let landmark = plan.primary_landmark().expect("a place has a landmark");
        let members = || {
            plan.clusters.iter().flat_map(|cluster| {
                cluster
                    .landmark
                    .iter()
                    .chain(&cluster.secondaries)
                    .chain(&cluster.props)
            })
        };
        let mut stands = arrival;
        // And off the visitor (#2092): the way to a gate a few steps off had
        // its first bench at their elbow.
        stands.push((viewpoint.landing, crate::room::viewpoint::LANDING_SPOT));
        stands.extend(viewpoint.keep_outs(landmark.offset, landmark.ground_radius()));
        stands.extend(members().map(|member| (member.offset, member.ground_radius())));
        // Its harbour is no place for a sea stack, nor its streets and its
        // fields for a ruin or a lake.
        stands.extend(town.harbour());
        stands.extend(town.plots.iter().chain(&town.broken).map(|plot| {
            let [w, d] = plot.lot.half;
            (plot.lot.frame.at, (w * w + d * d).sqrt())
        }));
        stands.extend(town.fields.iter().chain(&town.squares).flat_map(Lot::discs));
        let feature = crate::room::feature::choose(
            &self.probe,
            &self.scene,
            self.seeds.land,
            growth.giant.is_some(),
            self.strange.and_then(|strange| strange.giant),
            viewpoint,
            &crate::room::feature::KeepClear {
                stands: &stands,
                paths: &streets,
                width: PATH_WIDTH,
            },
        );
        pace.rest().await;
        let mut kept: Vec<Ground> = stands.iter().map(|&(at, r)| Ground::disc(at, r)).collect();
        kept.extend(town.ground());
        kept.extend(
            feature
                .as_ref()
                .map(|feature| Ground::disc(feature.at, feature.radius)),
        );
        let served: Vec<Craft> = members()
            .filter_map(|member| crate::catalogue::by_slug(member.slug)?.serves())
            .collect();
        let mut siting = Siting {
            probe: &self.probe,
            view: viewpoint,
            kept: Kept(kept),
            theme: self.scene.theme,
        };
        let jetty = crate::room::crafts::site(&mut siting, &served);
        pace.rest().await;
        // Under the snow line the ground's bands draw.
        let snow_y = self.shape.splat_rules[3].height_min * self.shape.height_scale;
        let farm = farm
            .map(|farm| crate::room::fields::site(&mut siting, &farm, self.seeds.place, snow_y))
            .unwrap_or_default();
        pace.rest().await;
        let species: Vec<_> = growth.stands.iter().map(|(species, _)| *species).collect();
        let woods = crate::room::woods::choose(
            &crate::room::woods::Land {
                probe: &self.probe,
                view: viewpoint,
                landmark: (landmark.offset, landmark.ground_radius()),
                kept: &siting.kept,
                treeline: crate::room::woods::treeline(self.shape.height_scale, self.water_y),
            },
            self.scene.biome,
            &species,
            self.seeds.climate,
        );
        Round {
            feature,
            jetty,
            farm,
            woods,
        }
    }

    /// Builds the place: its landmark and its buildings, its small things,
    /// its houses, and the trees of its gardens. `wear` is what the years did
    /// to its walls ([`crate::seeded::Recipe::wear`]).
    ///
    /// Each member snaps to the ground with its own water clearance, and a
    /// Shape-grammar building draws with its member's own seed, carried on its
    /// placement (#1514), so that two buildings of one entry differ.
    pub(super) async fn build_place(
        &mut self,
        town: &Town,
        dressed: &Dressed,
        growth: &Growth,
        wear: f32,
        pace: &mut Pace,
    ) {
        for cluster in &dressed.plan.clusters {
            if let Some(landmark) = &cluster.landmark {
                self.stand_member(landmark, "landmark", wear);
            }
            for (i, member) in cluster.secondaries.iter().enumerate() {
                pace.rest().await;
                self.stand_member(member, &format!("settlement_secondary_{i}"), wear);
            }
            // One generator for each kind of small thing, however many stand.
            let mut kinds: Vec<(&str, Vec<&SettlementMember>)> = Vec::new();
            for member in &cluster.props {
                match kinds.iter_mut().find(|(slug, _)| *slug == member.slug) {
                    Some((_, members)) => members.push(member),
                    None => kinds.push((member.slug, vec![member])),
                }
            }
            for (slug, members) in kinds {
                pace.rest().await;
                self.stand_things(slug, &members, dressed.viewpoint.landing, wear);
            }
        }
        for houses in &dressed.houses {
            pace.rest().await;
            let generator = houses.generator(self.scene.prosperity, wear);
            self.generators.insert(houses.name(), generator);
            self.placements.push(houses.placement());
        }
        let grown: Vec<_> = growth
            .stands
            .iter()
            .enumerate()
            .map(|(i, (species, _))| (*species, stand_name(i)))
            .collect();
        self.placements.extend(trees(town, &grown));
        // What it has built and moored at the water.
        for (name, generator, placement) in town.waterside(self.scene.theme, self.water_y) {
            pace.rest().await;
            self.generators.insert(name, generator);
            self.placements.push(placement);
        }
    }

    fn built(&self, member: &SettlementMember, wear: f32) -> Option<Generator> {
        let kept = (self.scene.prosperity, wear);
        build_member_generator(member, self.did, kept, self.lively)
    }

    /// `member` under `name`. A slug that no longer resolves is skipped: a
    /// removed catalogue entry must not strand the whole world on the
    /// recovery banner.
    fn stand_member(&mut self, member: &SettlementMember, name: &str, wear: f32) {
        let Some(built) = self.built(member, wear) else {
            return;
        };
        let grammar = built.draws_a_grammar();
        self.generators.insert(name.to_string(), built);
        self.placements
            .push(member_placement(name.to_string(), member, grammar));
    }

    /// The `members` of one kind of small thing: those near the visitor who
    /// lands at `landing` by themselves, the others as a set ([`crowd`]).
    fn stand_things(
        &mut self,
        slug: &str,
        members: &[&SettlementMember],
        landing: [f32; 2],
        wear: f32,
    ) {
        let Some(tree) = self.built(members[0], wear) else {
            return;
        };
        let name = format!("{SETTLEMENT_PROP}{slug}");
        let (whole, set) = crowd(members, landing, &name, &tree);
        let grammar = tree.draws_a_grammar();
        let whole = whole
            .into_iter()
            .map(|member| member_placement(name.clone(), member, grammar));
        self.placements.extend(whole.chain(set));
        self.generators.insert(name, tree);
    }

    /// The world's signature feature (#1781): a snapped placement whose ground
    /// the scatters keep off, a built one keeping its ground from the water
    /// as a building does; a giant tree and a sea stack avoid none, so stand
    /// where they were sited. A lake (#1793) is dug, and is a second water
    /// layer of the terrain, which the compile fills round its point to its
    /// level, within its rectangle.
    fn stand_feature(&mut self, feature: &SignatureFeature, giant: Option<&str>) {
        let generator = crate::room::feature::generator(
            feature,
            self.did,
            giant.and_then(|name| self.generators.get(name)),
            self.palette.rock_stone,
            self.palette.rock_gap,
        );
        if let Some(generator) = generator {
            let in_the_sea = feature.kind == FeatureKind::SeaStack;
            let grammar = generator.draws_a_grammar();
            self.generators
                .insert("signature_feature".to_string(), generator);
            // libm's (#1132), as a member's.
            let half_yaw = feature.yaw * 0.5;
            self.placements.push(Placement::Absolute {
                generator_ref: "signature_feature".to_string(),
                transform: TransformData {
                    translation: Fp3([
                        feature.at[0],
                        if in_the_sea { 0.0 } else { -0.35 },
                        feature.at[1],
                    ]),
                    rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
                    scale: Fp3([1.0, 1.0, 1.0]),
                },
                snap_to_terrain: true,
                avoid_water: feature.kind.is_built(),
                avoid_water_clearance: Fp(feature.radius),
                seed: grammar.then_some(feature.seed),
                params: Default::default(),
                size: Default::default(),
            });
        }
        let Some(lake) = feature.lake else {
            return;
        };
        let lake_surface = self.lake_water();
        let (shapes, lake) = lake.dug(&self.probe, feature.at);
        self.shape(&shapes);
        if let Some(base) = self.generators.get_mut("base_terrain")
            && let GeneratorKind::Terrain(terrain) = &base.kind
        {
            let reach = terrain.reach();
            base.children.push(Generator {
                kind: GeneratorKind::Water {
                    surface: lake_surface,
                },
                transform: TransformData {
                    translation: Fp3([feature.at[0], lake.level, feature.at[1]]),
                    scale: Fp3([lake.half[0] / reach, 1.0, lake.half[1] / reach]),
                    ..TransformData::default()
                },
                children: Vec::new(),
                audio: crate::pds::SovereignAudioConfig::None,
                spin: None,
                slide: None,
                swell: None,
                light: None,
                sound: None,
            });
        }
    }

    /// Stands what was sited round the place, and paints the ways, the tracks
    /// and the fields on the ground.
    pub(super) fn build_round(
        &mut self,
        round: Round,
        town: &Town,
        viewpoint: &Viewpoint,
        paving: u8,
        growth: Growth,
    ) {
        if let Some(feature) = &round.feature {
            self.stand_feature(feature, growth.giant.as_deref());
        }
        if let Some(jetty) = &round.jetty {
            let (tree, placement) = jetty.wire(self.probe.water_y(), self.seeds.place);
            self.generators
                .insert(crate::seeded::names::JETTY.to_string(), tree);
            self.placements.push(placement);
        }
        if round.woods.is_empty() {
            self.strew_whole_stands(&growth);
        }
        if let (Some(orchard), Some(tree)) = (&round.farm.orchard, growth.orchard) {
            self.generators
                .insert(crate::seeded::names::ORCHARD.to_string(), tree);
            self.placements.push(orchard.placement());
        }
        crate::room::woods::wire(
            &round.woods,
            &growth.stands,
            (self.shape.height_scale, self.water_y),
            &mut self.generators,
            &mut self.placements,
        );
        self.fly_gulls(viewpoint);
        let share = path_share(self.scene.biome);
        // What a farm ploughs itself comes before what is sown on the ground
        // that is left.
        let mut fields =
            crate::room::fields::sown(self.scene.theme, &town.fields, self.seeds.place);
        fields.extend(round.farm.fields);
        if let Some(terrain) = self.terrain_mut() {
            terrain.paths = crate::pds::SovereignPathsConfig {
                lines: town.lanes(),
                layer: 1,
                share: Fp(share),
                width: Fp(PATH_WIDTH),
                tracks: town.painted(paving),
                fields,
            };
            // As a peer reads them back (#1789): the probe's edge can round a
            // hair past the terrain's.
            let reach = terrain.reach();
            terrain.paths.sanitize_within(reach);
        }
    }

    /// Gulls wheeling over the water nearest the arrival (#1782).
    fn fly_gulls(&mut self, viewpoint: &Viewpoint) {
        /// How lively a world is at the least that has gulls.
        const GULLS_COME: f32 = 0.15;
        if self.lively < GULLS_COME {
            return;
        }
        let Some(at) = crate::room::life::gulls(&self.probe, viewpoint) else {
            return;
        };
        self.generators.insert(
            GULLS.to_string(),
            crate::catalogue::gull_flock(self.seeds.life ^ GULL_STREAM_SALT),
        );
        self.placements.push(Placement::Absolute {
            generator_ref: GULLS.to_string(),
            transform: TransformData {
                translation: Fp3([
                    at[0],
                    self.probe.water_y() + crate::room::life::GULL_HEIGHT,
                    at[1],
                ]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }
}

/// Build a settlement member's generator tree: the catalogue entry, with the
/// socio-political finish + escalation damage applied. Its grammars draw
/// with the member's seed through its placement ([`member_placement`]).
/// `None` if the slug no longer resolves (a catalogue rename); the caller
/// then skips both the generator and its placement. Shared by the unique
/// members (landmark / secondaries) and the slug-deduped props, so they
/// build identically.
pub(crate) fn build_member_generator(
    member: &crate::SettlementMember,
    did: &str,
    (prosperity, escalation): (f32, f32),
    lively: f32,
) -> Option<Generator> {
    let entry = crate::catalogue::by_slug(member.slug)?;
    let mut member_gen = entry.build(did);
    // Socio-political material finish: nudge every material in the built
    // tree toward the room's prosperity (grime ↔ polish) and escalation
    // (peace ↔ scorch). Deterministic; a neutral room is left untouched.
    // Age darkens it a little; no world that is laid out burned (#2117).
    let stain = escalation.min(crate::room::town::dress::MOST_STAIN);
    crate::pds::material_finish::apply_socio_finish(&mut member_gen, prosperity, stain);
    // Escalation-driven geometric damage: lean / settle / collapse the
    // structure by the room's conflict tier (the Ruins modifier).
    // Deterministic in the member's grammar seed; calm rooms are untouched.
    // A tall entry bounds the lean (#1559); every other entry's is the
    // tier's own, as it always was. Its plinth stays level and it never
    // leans whole: the parts above lean no further than hides at the seam,
    // and at conflict they are still knocked askew one by one (#1776).
    crate::pds::ruin::apply_ruin_level(
        &mut member_gen,
        escalation,
        member.grammar_seed,
        entry.ruin_max_lean(),
    );
    // A calm world's grammar houses smoke from their chimneys (#1782): its
    // buildings stand whole, a ruin's hearth is cold.
    if crate::seeded::EscalationTier::from_unit(escalation) == crate::seeded::EscalationTier::Calm {
        crate::room::life::light_the_hearths(&mut member_gen, member.grammar_seed, lively);
    }
    scale_about_ground(&mut member_gen, member.scale);
    Some(member_gen)
}

/// A terrain-snapped, water-avoiding [`Placement::Absolute`] for a settlement
/// member at its derived offset and yaw, referencing `generator_ref`. Its
/// scale is the generator's own ([`scale_about_ground`]); the placement keeps
/// a unit scale and carries the ground it stands on at the size the member
/// is drawn ([`SettlementMember::ground_radius`](crate::SettlementMember::ground_radius)).
/// Sunk [`MEMBER_SINK`] below the snap so
/// foundations bite into slopes instead of leaving daylight gaps under the
/// downhill edge - and one that can be walked into no deeper than its floor
/// allows (`CatalogueEntry::walk_in`, #2174), or the grass would stand in its
/// room.
///
/// Where the member's tree `draws_a_grammar`, the placement carries the
/// member's grammar seed (#1505), which every Shape node in the tree draws
/// with - so the members of one entry, and the copies of one shared prop,
/// each draw their own variety. The seed used to be stamped on the tree's
/// root only, and every grammar entry of the catalogue roots on a footing
/// box: no settlement building ever varied (#1514).
pub(super) fn member_placement(
    generator_ref: String,
    member: &crate::SettlementMember,
    grammar: bool,
) -> Placement {
    // libm's (#1132): a member's yaw is derived, and every peer writes it.
    let half_yaw = member.yaw_rad * 0.5;
    let sink = crate::catalogue::by_slug(member.slug)
        .and_then(|entry| entry.walk_in())
        .map_or(MEMBER_SINK, |deep| (deep * member.scale).min(MEMBER_SINK));
    Placement::Absolute {
        generator_ref,
        transform: TransformData {
            translation: Fp3([member.offset[0], -sink, member.offset[1]]),
            rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
            scale: Fp3([1.0, 1.0, 1.0]),
        },
        snap_to_terrain: true,
        avoid_water: true,
        avoid_water_clearance: Fp(member.ground_radius()),
        seed: grammar.then_some(member.grammar_seed),
        params: Default::default(),
        size: Default::default(),
    }
}
