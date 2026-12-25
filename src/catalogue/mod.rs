//! Client-shipped catalogue of ready-to-place [`Generator`] blueprints.
//!
//! The catalogue is functionally analogous to a read-only
//! [`crate::pds::InventoryRecord`]: a flat list of named generator
//! blueprints the user can drag into a room or pick from an "Add from
//! Catalogue…" menu. The difference is purely sourcing - inventory
//! entries are user-authored and PDS-published; catalogue entries are
//! code-shipped, deterministic, and always present.
//!
//! Each entry lives in its own file under [`items`] and implements
//! the [`CatalogueEntry`] trait. The [`items::ENTRIES`] registry
//! aggregates them into a single `&'static [&'static dyn CatalogueEntry]`
//! that the UI and drag-drop handlers iterate over.
//!
//! Lookup by stable slug ([`by_slug`]) is the contract between the UI
//! and the drop handler: the catalogue window stamps the picked
//! entry's slug into the `PendingGeneratorDrop`, and the drop handler
//! resolves it back to the entry when the release lands on the
//! viewport. Slugs are stable across builds; renaming an entry must
//! preserve the slug or older drag-in-flight state would silently
//! resolve to the wrong blueprint.
//!
//! Beside the items the Catalogue lists two kinds of recipe that are not
//! blueprints and place nothing: ready-made avatars ([`avatars`], #1840)
//! and ready-made worlds ([`worlds`], #1841), each drawn by the seeded
//! builders from a pinned seed hunt. Their slugs share the one namespace
//! (`avatar_`, `worlds_`), so a selection resolves to exactly one of the
//! three.

pub mod avatars;
pub mod finding;
pub mod items;
pub mod pictures;
pub mod shelves;
pub mod worlds;

pub use finding::{Thing, search_all};
pub use items::{ENTRIES, by_slug};

use crate::pds::Generator;
use crate::seeded_defaults::{
    EscalationBand, EscalationTier, ProsperityBand, ProsperityTier, ThemeArchetype,
};

/// Top-level grouping for catalogue items. Used by the catalogue
/// window to section the list - `Buildings` shows the architectural
/// shape entries, `Plants` shows the L-system trees, `Patterns` is
/// for the abstract fractal demos (Koch, Sierpinski, branching),
/// `Tools` is for utility items like portals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CatalogueCategory {
    Buildings,
    Plants,
    Patterns,
    Tools,
    /// Wearables (#1086) - items that also land on an avatar rig socket.
    Attachments,
}

impl CatalogueCategory {
    pub const ALL: [Self; 5] = [
        Self::Buildings,
        Self::Plants,
        Self::Patterns,
        Self::Tools,
        Self::Attachments,
    ];

    /// Display label shown as a section header in the catalogue
    /// window.
    ///
    /// The label and the variant name deliberately differ for
    /// [`Self::Attachments`]: the product word for a worn thing is
    /// **wearable** (#1266's decision 4), and every other surface - the
    /// Avatar editor tab, its empty states, the undo label - already says
    /// it. The variant keeps the wire-adjacent name it has carried since
    /// #1086. `ui::fonts::glyph_coverage_tests::ui_copy_calls_worn_things_
    /// wearables` walks this file (it is in `EXTRA_LABEL_SOURCES`) and
    /// fails if the label drifts back.
    pub fn label(self) -> &'static str {
        match self {
            Self::Buildings => "Buildings",
            Self::Plants => "Plants",
            Self::Patterns => "Patterns",
            Self::Tools => "Tools",
            Self::Attachments => "Wearables",
        }
    }
}

/// Functional role of a catalogue entry inside the seeded
/// mini-settlement system. The structure deriver fills each settlement
/// slot ([`Self::Landmark`] / [`Self::Secondary`] / [`Self::Prop`]) by
/// querying the catalogue for entries of the matching role and theme,
/// rather than from a hardcoded slug pool. It also feeds
/// [`CatalogueEntry::category`] so the UI section is derived from the
/// same source of truth - the two taxonomies can't drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StructureRole {
    /// Hero structure - one per themed settlement, anchored near spawn.
    Landmark,
    /// Supporting building ringed around the landmark.
    Secondary,
    /// Small repeated clutter scattered through the settlement.
    Prop,
    /// L-system plant (trees / foliage).
    Plant,
    /// Abstract fractal / ABOP demo.
    Pattern,
    /// Utility item personalised at build time (portals, etc.).
    Tool,
    /// Social gateway (#747) - the themed gate every seeded room places
    /// near spawn. Selected by the seeded wiring via `entries_for(theme,
    /// Gateway)`; each `ThemeArchetype` has a bespoke gateway (#749-772),
    /// with the theme-agnostic `civic_gateway` as the cross-theme
    /// fallback. Never part of the settlement Landmark/Secondary/Prop
    /// pools.
    Gateway,
    /// Wearable item (#1086) - an entry the catalogue offers to **wear**
    /// on the local avatar (via [`CatalogueEntry::wear_socket`]) as well as
    /// to place. Never part of any seeded settlement pool, and the only
    /// role whose entries may be themeless by design.
    Attachment,
    /// Owner-identity monument (#975) - the themed monument every seeded
    /// room stands beside its gateway, carrying the room owner's profile
    /// picture on a square panel
    /// (`items::util::pfp_panel`). Selected exactly like
    /// [`Gateway`](Self::Gateway): the seeded wiring asks
    /// `entries_for(theme, Monument)` and falls back to the theme-agnostic
    /// `civic_monument`. Never part of the settlement Landmark/Secondary/
    /// Prop pools. The world's own banner on its standard (#1783,
    /// `world_banner`) is one too, themeless, reached by its slug.
    Monument,
    /// A place for a craft (#1782) - a jetty, a helicopter's pad, an
    /// airship's mast, an airstrip's windsock, a track's tyres - that a
    /// seeded world sites near its arrival by slug, never part of the
    /// settlement Landmark/Secondary/Prop pools; its theme-agnostic entries
    /// are themeless as the cross-theme gateway is. See
    /// [`CatalogueEntry::serves`].
    Port,
}

impl StructureRole {
    /// Human-readable display name - used by the catalogue browser.
    pub fn label(self) -> &'static str {
        match self {
            Self::Landmark => "Landmark",
            Self::Secondary => "Secondary",
            Self::Prop => "Prop",
            Self::Plant => "Plant",
            Self::Pattern => "Pattern",
            Self::Tool => "Tool",
            Self::Gateway => "Gateway",
            Self::Monument => "Monument",
            Self::Port => "Place for a craft",
            Self::Attachment => "Wearable",
        }
    }

    /// UI section this role displays under. Keeps [`CatalogueCategory`]
    /// a derived view of [`StructureRole`] so there's one taxonomy.
    pub fn category(self) -> CatalogueCategory {
        match self {
            Self::Landmark
            | Self::Secondary
            | Self::Prop
            | Self::Gateway
            | Self::Monument
            | Self::Port => CatalogueCategory::Buildings,
            Self::Attachment => CatalogueCategory::Attachments,
            Self::Plant => CatalogueCategory::Plants,
            Self::Pattern => CatalogueCategory::Patterns,
            Self::Tool => CatalogueCategory::Tools,
        }
    }
}

/// Physical footprint hints the seeded settlement deriver reads when
/// placing an entry: how far to keep it from the spawn square, and how
/// wide a dry-land clearance the world compiler's water-avoidance walk
/// must honour around it. The default (see [`CatalogueEntry::footprint`])
/// suits a small prop; large structures override with their real extent.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    /// Dry-land clearance radius (m) - roughly the structure's
    /// bounding-circle radius around its centred anchor.
    pub clearance: f32,
    /// Minimum distance (m) from the spawn origin, so the spawn scatter
    /// square never lands inside the structure.
    pub min_spawn_dist: f32,
}

/// How a seeded settlement stands a prop along its paths (#1780).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lining {
    /// One at a time, `stride` metres apart along a path on alternate sides,
    /// turned to look at it: its catalogue front (-Z), or the side `face`
    /// turns that to (radians, as a yaw turns) - a quarter turn for a lamp
    /// whose arm reaches along +X over the path. A lamp, a lantern, a bench,
    /// a sign.
    Post { stride: f32, face: f32 },
    /// Sections end to end down both sides of the way in, each `length`
    /// metres along its catalogue X from end to end, its front to the path:
    /// a fence.
    Run { length: f32 },
}

/// A way to travel a place is for (#1782): every one of them but walking,
/// which a seeded world's paths serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Craft {
    /// A boat: a jetty on the water.
    Boat,
    /// A helicopter: a pad.
    Helicopter,
    /// An airship: a mooring mast.
    Airship,
    /// An airplane: an airstrip, its windsock beside it.
    Airplane,
    /// A car: a track, tyres at its bends.
    Car,
}

impl Craft {
    /// How much room the craft takes round the ground of its place (m): a
    /// helicopter's rotor over its pad, an airship swinging round its mast
    /// in the wind. A seeded world sites the place with that room clear of
    /// all it keeps, and the scatters keep off it (#1798); the rest take
    /// none past their place's own ground.
    pub fn room(self) -> f32 {
        match self {
            Craft::Helicopter => 6.0,
            Craft::Airship => 14.0,
            Craft::Boat | Craft::Airplane | Craft::Car => 0.0,
        }
    }
}

/// Where on a world's land a seeded building of an entry belongs, beyond
/// ground that fits it (#1775): what the settlement scores the sites it
/// fits on by, against the walk from where it was wanted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SitePreference {
    /// Anywhere it fits: the nearest site to where it was wanted.
    #[default]
    Anywhere,
    /// High ground with a flat top - a crest or spur: castles, keeps,
    /// temples, towers and beacons, the settlement's high point.
    Crest,
    /// The shore: harbours, resorts, lighthouses, boat sheds.
    Shore,
    /// A valley floor above the water: farms, barns and granaries.
    ValleyFloor,
}

/// A measurement-fit declaration on a wearable entry (#1089): which body
/// measurement the worn subtree is scaled to match, and the authored
/// dimension that measurement replaces. The scale is computed at
/// dress time from the wearer's *built* body (`src/player/attachments.rs`,
/// `fit_scale`), so the same record fits every head it lands on; the
/// authored size stays what world placement and the decor sheets show, and
/// what a body whose measurement is unavailable falls back to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WearFit {
    /// A band encircling the head at the hat line - a circlet, a crown, a
    /// hat brim. `inner_diameter` is the authored band's inner diameter in
    /// metres; worn, the subtree is scaled across and from front to back so
    /// that the round band becomes the oval of the head's widest line from the
    /// middle of the forehead up.
    ///
    /// **Authoring convention: the band circles the origin**, in the X–Z
    /// plane at `y = 0`, ornament rising above it - because the fitted
    /// seat places the attach origin on the head's axis at the measured
    /// hat line (`src/player/attachments.rs`, `fitted_seat`), not at the
    /// generic engine crown seat (which stands well forward of the head).
    HeadBand {
        /// Authored inner diameter of the band, metres.
        inner_diameter: f32,
    },
    /// Cut for an animal (#1807, owner decision D9): worn by a beast and a
    /// winged body (#1879) and by no person, and sized to the body it lands
    /// on. `across` is the authored measure the seat scales, in metres, and
    /// which measure that is follows the socket: the bore of a collar or of
    /// a leg band, the width of a saddle pad, the span between the ears of an
    /// ornament (`src/player/beast_seat.rs`, `src/player/winged_seat.rs`).
    ///
    /// **Authoring convention:** a collar's or a leg band's band circles the
    /// origin in the X-Z plane, a collar's `+Z` at the throat and a band's
    /// the side turned out of the body; a pad's underside runs through the
    /// origin at the spine, its arc falling away below `y = 0` and running
    /// along `Z`; an ornament stands on the origin.
    Beast {
        /// The authored measure, metres.
        across: f32,
    },
}

impl WearFit {
    /// The wire form of the fit dimension: the authored band inner diameter
    /// in whole millimetres, the unit
    /// [`AttachmentRecord`](crate::pds::avatar::AttachmentRecord) carries
    /// (atproto records hold no floats). `0` is the wire's "no fit".
    pub fn band_mm(&self) -> u32 {
        match self {
            Self::HeadBand { inner_diameter } => (inner_diameter.max(0.0) * 1000.0).round() as u32,
            Self::Beast { .. } => 0,
        }
    }

    /// The wire form of a beast's cut (#1807): the authored measure in whole
    /// millimetres, or `0` for a prop that is not cut for one.
    pub fn beast_mm(&self) -> u32 {
        match self {
            Self::HeadBand { .. } => 0,
            Self::Beast { across } => (across.max(0.0) * 1000.0).round() as u32,
        }
    }
}

/// Every entry of `role` tagged with `theme`, in registry order. The
/// seeded settlement deriver builds its landmark / secondary / prop
/// pools from this rather than a hardcoded slug list, so dropping a
/// themed entry into [`ENTRIES`] grows the settlements automatically -
/// unless it is listed in the Catalogue alone
/// ([`CatalogueEntry::seeds_worlds`]). A settlement's pools, a lot's, a
/// path's linings, a gate's and a monument's all read their entries
/// through here; a place for a craft is found by what it
/// [serves](CatalogueEntry::serves) instead.
pub fn entries_for(
    theme: ThemeArchetype,
    role: StructureRole,
) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    ENTRIES
        .iter()
        .copied()
        .filter(move |e| e.seeds_worlds() && e.role() == role && e.themes().contains(&theme))
}

/// [`entries_for`] further gated by the room's socio-political tiers: an
/// entry is kept only if its [`CatalogueEntry::prosperity_band`] and
/// [`CatalogueEntry::escalation_band`] both accept the room's tiers. Since
/// both bands default to `ANY`, this returns exactly the same set as
/// [`entries_for`] until entries opt into a band - letting the settlement
/// deriver thread the room's prosperity/escalation through without any
/// selection change for untagged content.
pub fn entries_for_room(
    theme: ThemeArchetype,
    role: StructureRole,
    prosperity: ProsperityTier,
    escalation: EscalationTier,
) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    entries_for(theme, role).filter(move |e| {
        e.prosperity_band().accepts(prosperity) && e.escalation_band().accepts(escalation)
    })
}

/// The items a catalogue search finds, best first: [`search_all`]'s without
/// the avatars and the worlds. No words finds every entry, in registry order.
///
/// Behind the agent client's `catalogue` listing and the render tool's
/// `--catalogue-sizes` (#1466), so a search sizes exactly the entries it
/// lists; the Catalogue window asks [`search_all`] itself (#2081).
pub fn search(words: &str) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    search_all(words)
        .into_iter()
        .filter_map(|thing| match thing {
            Thing::Item(entry) => Some(entry),
            Thing::Avatar(_) | Thing::World(_) => None,
        })
}

/// One catalogue entry. Every implementor lives in its own file under
/// [`items`]; the registry in [`items::ENTRIES`] is the source of
/// truth for what ships in the build.
pub trait CatalogueEntry: Sync {
    /// Stable identifier - written into [`crate::ui::inventory::
    /// PendingGeneratorDrop::generator_name`] when the entry is
    /// dragged. Must remain stable across builds (renaming a slug
    /// would silently misroute drag-state mid-frame).
    fn slug(&self) -> &'static str;

    /// Display name shown in the catalogue window row and the "Add
    /// from Catalogue…" menu.
    fn name(&self) -> &'static str;

    /// One-line tooltip blurb explaining what the entry produces.
    fn description(&self) -> &'static str;

    /// Themes this entry belongs to. An entry may serve several (a
    /// "well" fits both `Medieval` and `RuralFarmland`). The seeded
    /// settlement deriver only considers entries whose list contains the
    /// room's theme. Defaults to empty - a theme-agnostic entry (the
    /// abstract patterns, personalised tools) the settlements never
    /// auto-place.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }

    /// Functional role in the seeded mini-settlement. Defaults to
    /// [`StructureRole::Tool`] (the inert bucket) so an entry that opts
    /// out of tagging is never mistaken for placeable settlement content.
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }

    /// Whether a seeded world may draw this entry (#1940): `true`, the
    /// default, for every entry its theme's pools have always held. An
    /// entry that returns `false` is listed in the Catalogue under its
    /// themes and role like any other and placed by hand alone -
    /// [`entries_for`] passes it over, so no settlement, lot or path draws
    /// it and no seeded world changes for its arrival. The moving
    /// showpieces of #1940 (a carousel, a crate conveyor, a gantry crane)
    /// are such entries: made to show a part's slide and swell off where
    /// someone placed them.
    fn seeds_worlds(&self) -> bool {
        true
    }

    /// Material re-skins this entry offers (#910). A
    /// [`StructureRole::Plant`] entry lists the bark/foliage palettes its
    /// one grammar can wear, so a single skeleton covers several biomes -
    /// see the `items::plants::variant` module. The seeded species pools name a
    /// variant per biome; an unnamed or unknown one falls back to the
    /// entry's authored materials. Defaults to empty (no re-skins).
    fn variants(&self) -> &'static [items::plants::variant::PlantVariant] {
        &[]
    }

    /// Prosperity-tier span this entry suits (e.g. a scrap shanty is
    /// `Poor`, a marble fountain is `Rich`). Defaults to
    /// [`ProsperityBand::ANY`] so an untagged entry is eligible in rooms of
    /// any prosperity. Consulted by [`entries_for_room`].
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::ANY
    }

    /// Escalation-tier span this entry suits (e.g. a barricade is
    /// `Conflict`, a market stall is `Calm`). Defaults to
    /// [`EscalationBand::ANY`] so an untagged entry is eligible in rooms of
    /// any escalation. Consulted by [`entries_for_room`].
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::ANY
    }

    /// Placement footprint - clearance radius + spawn standoff. Defaults
    /// to a small prop-sized footprint; structures override with their
    /// real extent so the deriver spaces a settlement without overlaps.
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 20.0,
        }
    }

    /// Half the narrow side of the lot this entry fills at scale 1 (m) -
    /// what the road layer fits a lot building by (#1559). Defaults to the
    /// footprint's [`clearance`](Footprint::clearance), which is what the
    /// lot fit has always read; a building whose clearance is a generous
    /// spacing circle (the settlement keeps props out of it) declares its
    /// real half side here instead, so a lot draws it at the size it fills.
    fn lot_half_width(&self) -> f32 {
        self.footprint().clearance
    }

    /// The radius of the ground a seeded placement of this entry stands on,
    /// at scale 1 (m): the disc whose highest point sets its floor, and the
    /// disc the compile walks off water and steep ground (both in
    /// [`crate::world_builder::compile::pad`], which reads it from the
    /// placement's `avoid_water_clearance`). `None`, the default, is the
    /// footprint's [`clearance`](Footprint::clearance), which is what every
    /// placement has always carried. A building whose clearance is a
    /// generous spacing circle (the settlement keeps props out of it)
    /// declares the reach of its own footing here instead (#1559), so it is
    /// floored on the ground under it rather than on the highest ground
    /// within its neighbours' spacing, which on a slope stands it metres
    /// above its downhill side.
    fn ground_radius(&self) -> Option<f32> {
        None
    }

    /// How a seeded settlement stands this entry along its paths (#1780): a
    /// lamp, a lantern, a bench, a post, a sign, a run of fence - a prop a
    /// walker passes. `None`, the default, for the rest.
    fn lines_paths(&self) -> Option<Lining> {
        None
    }

    /// The craft this entry is a place for (#1782): a seeded world whose
    /// settlement already stands one for a craft sites no second, and one
    /// whose theme has its own (a steampunk airship dock, a space outpost's
    /// landing pad) stands that in place of the cross-theme one. `None`,
    /// the default, for the rest.
    fn serves(&self) -> Option<Craft> {
        None
    }

    /// Where a seeded building of this entry belongs on a world's land
    /// (#1775) - [`SitePreference::Anywhere`], the default, for an entry
    /// that goes wherever its ground fits.
    fn site(&self) -> SitePreference {
        SitePreference::Anywhere
    }

    /// Whether this secondary building can lead a seeded settlement of its
    /// theme as its landmark (#1783): a chapel's village, a market hall's
    /// town, a watchtower on its crest, a boathouse's harbour - a building
    /// a place is known for, beside the theme's own landmark, drawn where
    /// its ground suits it. `false`, the default, for the rest.
    fn leads(&self) -> bool {
        false
    }

    /// The bound on the escalation ruin pass's lean for this entry (rad) -
    /// `None`, the default, keeps the tier's own envelope (see
    /// [`crate::pds::ruin::apply_ruin_bounded`]). The whole entry leans at
    /// most this; each part's own knock askew, drawn on two axes at once,
    /// at most sqrt(2) times it. A tall building declares one so a
    /// fought-over room sways its top by about a metre, not by tens of
    /// metres: the tier's lean is an angle, and an angle swings a 150 m
    /// crown far past its footprint (#1559).
    fn ruin_max_lean(&self) -> Option<f32> {
        None
    }

    /// Section bucket - drives the row grouping in the catalogue
    /// window. Derived from [`Self::role`] so the UI grouping and the
    /// settlement taxonomy stay in lockstep; overridable for the rare
    /// entry whose display section differs from its structural role.
    fn category(&self) -> CatalogueCategory {
        self.role().category()
    }

    /// Build a fresh, independent [`Generator`] tree. Most entries
    /// are pure and ignore `local_did`; the personalisable ones
    /// ([`items::tools::my_teleporter::MyTeleporter`]) stamp the local
    /// user's DID into a slot inside the generator so the resulting
    /// blueprint is pre-targeted at the caller. Every call still
    /// returns a fresh deep-cloned tree - the parameter only changes
    /// what literal values populate it, never aliasing.
    fn build(&self, local_did: &str) -> Generator;

    /// The rig socket this entry lands on when **worn** (#1086/#1087).
    /// `Some` marks the entry wearable: the catalogue's detail panel offers
    /// **Copy to inventory & wear** beside the usual drag-to-place (#1096),
    /// the copy carries this socket as its
    /// [`WearMeta`](crate::pds::inventory::WearMeta), and wearing it writes
    /// an [`AttachmentRecord`](crate::pds::avatar::AttachmentRecord) at this
    /// socket with an identity offset - the sentinel that lets the engine
    /// seat the prop against the measured body surface. Wearable entries
    /// use [`StructureRole::Attachment`] and the pairing is guard-tested in
    /// [`items`]. Attachment-ness is overlands-only metadata: the avatar
    /// engine stays attachment-agnostic, and a wearable entry remains
    /// placeable in the world like any other item. Defaults to `None`.
    fn wear_socket(&self) -> Option<symbios_avatar::Socket> {
        None
    }

    /// The measurement-fit this entry declares when **worn** (#1089).
    /// `Some` means the worn subtree is scaled uniformly at dress time so
    /// the declared authored dimension matches the wearer's measured body
    /// (see [`WearFit`]); the Wear path copies the declaration onto the
    /// [`AttachmentRecord`](crate::pds::avatar::AttachmentRecord) so peers
    /// dress the same fit from the wire. Meaningless without
    /// [`Self::wear_socket`]. Defaults to `None` - worn at authored size.
    fn wear_fit(&self) -> Option<WearFit> {
        None
    }

    /// The Berlin street building this entry is, where it is one (#1598):
    /// one of a theme's street house, long block and low building, which a
    /// Berlin region shapes to each footprint it stands on
    /// ([`items::street::StreetSpec::build`]) and draws its rows of
    /// buildings from alone. `None`, the default, for every other entry.
    fn street(&self) -> Option<&'static items::street::StreetSpec> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1559's three hooks are overridden by the five downtown buildings
    /// and by nothing else: every other entry keeps the defaults - a lot
    /// fits it by its clearance, its placement is floored on its clearance,
    /// and the ruin pass leans it by the tier's own envelope. The lot
    /// builder's pre-fit oracle and the room build read the hooks, so this
    /// pins what they are fed: a changed default, or an override on any
    /// other entry, would move saved lot buildings and seeded rooms with
    /// every byte-identity test still green.
    #[test]
    fn only_the_downtown_buildings_override_the_1559_hooks() {
        const DOWNTOWN: [&str; 5] = [
            "neon_megatower",
            "data_spire",
            "arcade_block",
            "parking_stack",
            "holo_billboard",
        ];
        let mut others = 0;
        for entry in ENTRIES {
            let slug = entry.slug();
            let clearance = entry.footprint().clearance;
            if DOWNTOWN.contains(&slug) {
                assert!(
                    entry.lot_half_width() != clearance
                        && entry.ground_radius().is_some()
                        && entry.ruin_max_lean().is_some(),
                    "{slug}: a downtown building declares all three"
                );
                continue;
            }
            assert_eq!(
                entry.lot_half_width().to_bits(),
                clearance.to_bits(),
                "{slug}: its lot half side is its clearance"
            );
            assert_eq!(
                entry.ground_radius(),
                None,
                "{slug}: its ground is its clearance"
            );
            // A street building stands flush in a row (#1598): no lean at
            // all, or it leans into its neighbours.
            let lean = entry.street().map(|_| 0.0);
            assert_eq!(entry.ruin_max_lean(), lean, "{slug}: the tier leans it");
            others += 1;
        }
        assert_eq!(
            others + DOWNTOWN.len(),
            ENTRIES.len(),
            "every downtown slug is in the catalogue"
        );
    }

    /// **Every sound the catalogue ships already fits the bake envelope.**
    ///
    /// `gen-jobs` clamps to [`Envelope::default()`] just before `bake`
    /// (#1305). That bounds what a hostile record can cost the worker, and
    /// it is only safe if it is a no-op on content we author - but the
    /// catalogue is a *third* producer, seen by neither the envelope's
    /// author upstream nor the record sanitiser's. That is precisely how
    /// #1304 shipped a texture envelope narrower than the shipped catalogue
    /// (a `panes_x: 12` greenhouse, a `ridges: 24` silo) and failed sixteen
    /// round-trip tests. An envelope is a validity bound: it must be at
    /// least as wide as anything any producer makes, and the way to know is
    /// to run the producer's content through it.
    ///
    /// If this ever fails, widen the envelope upstream. Never narrow the
    /// content to fit.
    #[test]
    fn no_catalogue_sound_is_touched_by_the_bake_envelope() {
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;
        use bevy_symbios_audio::{ClampToEnvelope, Envelope};

        fn check(generator: &Generator, slug: &str, checked: &mut usize) {
            match &generator.audio {
                SovereignAudioConfig::Patch { patch } => {
                    let native = patch.to_native();
                    let mut clamped = native.clone();
                    clamped.clamp_to_envelope(&Envelope::default());
                    assert_eq!(
                        clamped, native,
                        "the bake envelope rewrites the patch on \"{slug}\" - \
                         widen the envelope upstream, never clamp shipped content"
                    );
                    *checked += 1;
                }
                SovereignAudioConfig::Sequence { recipe } => {
                    let native = recipe.to_native();
                    let mut clamped = native.clone();
                    clamped.clamp_to_envelope(&Envelope::default());
                    assert_eq!(
                        clamped, native,
                        "the bake envelope rewrites the recipe on \"{slug}\" - \
                         widen the envelope upstream, never clamp shipped content"
                    );
                    *checked += 1;
                }
                SovereignAudioConfig::None
                | SovereignAudioConfig::Referenced { .. }
                | SovereignAudioConfig::Unknown => {}
            }
            for child in &generator.children {
                check(child, slug, checked);
            }
        }

        let mut checked = 0;
        for entry in ENTRIES {
            check(&entry.build("did:plc:envelope"), entry.slug(), &mut checked);
        }
        // The catalogue does carry sound; a walk that found none would pass
        // vacuously and tell us nothing.
        assert!(
            checked > 0,
            "no catalogue entry carries audio - the walk proved nothing"
        );
    }

    /// The props whose look promises a sound carry one (#1347): a fire, a
    /// jet of water, a lit machine. A patch set on one node of a list that a
    /// later refactor rebuilds is easy to lose, and nothing else listens.
    #[test]
    fn props_that_look_audible_carry_audio() {
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;

        fn voices(generator: &Generator) -> usize {
            usize::from(!matches!(generator.audio, SovereignAudioConfig::None))
                + generator.children.iter().map(voices).sum::<usize>()
        }

        const AUDIBLE: &[&str] = &[
            "barrel_fire",
            "fountain",
            "water_channel",
            "wind_turbine",
            "tinkerers_shack",
            "gas_lamp",
            "spore_vent",
            "mana_font",
            "fae_ring",
            "glow_mushroom",
            "spell_circle",
            "crystal_cluster",
            "swing_set",
            "suburban_house",
            "koi_pond",
            "pagoda",
            "well_house",
            "bathhouse",
            "aqueduct",
            "brazier",
            "lighthouse",
            "vending_machine",
            "fuel_pump",
            "floodlight",
            "floodlight_mast",
            "beacon",
            "airlock",
            "hydroponics",
            "tractor",
            "energy_node",
            "floating_cube",
            "levitating_platform",
            "light_disc",
            "egg_sac",
            "biolume_stalk",
            "pod_cluster",
        ];
        let silent: Vec<&str> = AUDIBLE
            .iter()
            .copied()
            .filter(|slug| {
                let entry =
                    by_slug(slug).unwrap_or_else(|| panic!("no catalogue entry \"{slug}\""));
                voices(&entry.build("did:plc:audible")) == 0
            })
            .collect();
        assert!(
            silent.is_empty(),
            "these props lost their sound: {silent:?}"
        );
    }

    /// No catalogue sound drives a `Gain` below zero (#1348). `Gain` has no
    /// floor, so a modulation trough below zero flips the signal's phase and
    /// keeps sounding where the patch means to fall quiet. By ear that is a
    /// pulse at twice its rate, never a gap, and nothing in a diff shows it.
    #[test]
    fn no_catalogue_sound_inverts_through_a_gain_trough() {
        use crate::catalogue::items::fx::gain_troughs;
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;

        fn walk(generator: &Generator, slug: &str, checked: &mut usize, found: &mut Vec<String>) {
            let patches = match &generator.audio {
                SovereignAudioConfig::Patch { patch } => vec![patch.to_native()],
                SovereignAudioConfig::Sequence { recipe } => recipe
                    .to_native()
                    .instruments
                    .into_iter()
                    .map(|instrument| instrument.patch)
                    .collect(),
                _ => Vec::new(),
            };
            for patch in patches {
                *checked += 1;
                for (node, low) in gain_troughs(&patch) {
                    found.push(format!("{slug}: Gain node {} reaches {low:.3}", node.0));
                }
            }
            for child in &generator.children {
                walk(child, slug, checked, found);
            }
        }

        let mut checked = 0;
        let mut found = Vec::new();
        for entry in ENTRIES {
            walk(
                &entry.build("did:plc:trough"),
                entry.slug(),
                &mut checked,
                &mut found,
            );
        }
        assert!(
            checked > 0,
            "no catalogue entry carries audio - the walk proved nothing"
        );
        assert!(
            found.is_empty(),
            "these sounds flip phase where they mean to fall quiet: {found:#?}"
        );
    }

    #[test]
    fn role_derives_expected_category() {
        use CatalogueCategory::*;
        use StructureRole::*;
        assert_eq!(Landmark.category(), Buildings);
        assert_eq!(Secondary.category(), Buildings);
        assert_eq!(Prop.category(), Buildings);
        assert_eq!(Plant.category(), Plants);
        assert_eq!(Pattern.category(), Patterns);
        assert_eq!(Tool.category(), Tools);
        assert_eq!(Gateway.category(), Buildings);
        assert_eq!(Monument.category(), Buildings);
        assert_eq!(Attachment.category(), Attachments);
    }

    /// Every `ThemeArchetype` a seeded room can be must resolve to exactly
    /// one bespoke gateway via `entries_for(theme, Gateway)` (#749-772), so
    /// the seeded wiring never has to fall through to the cross-theme
    /// `civic_gateway`. Two gates matching one theme would make the picked
    /// gate registry-order-dependent; zero would strand that theme on the
    /// fallback. Adding a theme without a gateway trips this.
    #[test]
    fn every_theme_resolves_to_exactly_one_gateway() {
        for theme in ThemeArchetype::ALL {
            let gates: Vec<&str> = entries_for(theme, StructureRole::Gateway)
                .map(|e| e.slug())
                .collect();
            assert_eq!(
                gates.len(),
                1,
                "{theme:?} must have exactly one bespoke gateway, got {gates:?}"
            );
        }
        // The cross-theme fallback exists, is themeless (so it never enters
        // the per-theme query above), and is Gateway-role.
        let fallback = by_slug("civic_gateway").expect("civic_gateway fallback registered");
        assert_eq!(fallback.role(), StructureRole::Gateway);
        assert!(
            fallback.themes().is_empty(),
            "the fallback must be themeless so it stays out of entries_for"
        );
    }

    /// The same contract for the owner monument (#975): every
    /// `ThemeArchetype` resolves to exactly one bespoke monument, so no
    /// seeded room ever falls through to `civic_monument`.
    ///
    /// This is the test that makes "every room has the owner's face on it"
    /// true rather than aspirational. Zero for a theme strands it on the
    /// cross-theme fallback; two makes the pick registry-order-dependent, so
    /// the same room could show a different monument after an unrelated
    /// registry edit.
    #[test]
    fn every_theme_resolves_to_exactly_one_monument() {
        for theme in ThemeArchetype::ALL {
            let found: Vec<&str> = entries_for(theme, StructureRole::Monument)
                .map(|e| e.slug())
                .collect();
            assert_eq!(
                found.len(),
                1,
                "{theme:?} must have exactly one bespoke monument, got {found:?}"
            );
        }
        let fallback = by_slug("civic_monument").expect("civic_monument fallback registered");
        assert_eq!(fallback.role(), StructureRole::Monument);
        assert!(
            fallback.themes().is_empty(),
            "the fallback must be themeless so it stays out of entries_for"
        );
    }

    /// A monument is never settlement dressing. The deriver fills its
    /// Landmark / Secondary / Prop slots by role, so a monument that also
    /// claimed one of those roles could be scattered through the settlement
    /// as ordinary content - several owner portraits in one room, which is
    /// the one thing this system must not do.
    #[test]
    fn monuments_stay_out_of_the_settlement_pools() {
        for theme in ThemeArchetype::ALL {
            for role in [
                StructureRole::Landmark,
                StructureRole::Secondary,
                StructureRole::Prop,
            ] {
                for e in entries_for(theme, role) {
                    assert!(
                        !e.slug().ends_with("_monument"),
                        "{} is in the {role:?} pool for {theme:?}",
                        e.slug()
                    );
                }
            }
        }
    }

    /// The entries listed in the Catalogue alone (#1940) are exactly the
    /// three showpieces of a part's slide and swell and the two fires that
    /// came with the flame books, and no seeded world can
    /// draw one: no theme's pool of any role holds it, at any prosperity or
    /// escalation, though the Catalogue still files it under its theme.
    #[test]
    fn catalogue_only_entries_stay_out_of_every_seeded_pool() {
        let only: Vec<&str> = ENTRIES
            .iter()
            .filter(|e| !e.seeds_worlds())
            .map(|e| e.slug())
            .collect();
        assert_eq!(
            only,
            [
                "crate_conveyor",
                "gantry_crane",
                "carousel",
                "magic_flame",
                "burning_wreck",
            ]
        );
        let roles = [
            StructureRole::Landmark,
            StructureRole::Secondary,
            StructureRole::Prop,
            StructureRole::Plant,
            StructureRole::Pattern,
            StructureRole::Tool,
            StructureRole::Gateway,
            StructureRole::Attachment,
            StructureRole::Monument,
            StructureRole::Port,
        ];
        let mut pooled = 0;
        for theme in ThemeArchetype::ALL {
            for role in roles {
                for e in entries_for(theme, role) {
                    pooled += 1;
                    assert!(
                        e.seeds_worlds(),
                        "{} is in {theme:?}'s {role:?} pool",
                        e.slug()
                    );
                }
                for p in ProsperityTier::ALL {
                    for x in EscalationTier::ALL {
                        assert!(entries_for_room(theme, role, p, x).all(|e| e.seeds_worlds()));
                    }
                }
            }
        }
        assert!(pooled > 300, "the pools were read: {pooled}");
        for slug in only {
            let entry = by_slug(slug).expect("listed");
            assert!(
                !entry.themes().is_empty(),
                "{slug} is filed under its theme"
            );
            assert!(entry.serves().is_none(), "{slug} is no place for a craft");
            assert!(entry.lines_paths().is_none(), "{slug} lines no path");
        }
    }

    #[test]
    fn socio_bands_default_to_any() {
        // An entry that doesn't override the band methods must accept every
        // tier - this is what keeps theme structures (which never tag a
        // band) eligible regardless of a room's prosperity / escalation.
        struct Bare;
        impl CatalogueEntry for Bare {
            fn slug(&self) -> &'static str {
                "bare"
            }
            fn name(&self) -> &'static str {
                "Bare"
            }
            fn description(&self) -> &'static str {
                ""
            }
            fn build(&self, _local_did: &str) -> Generator {
                Generator::default_cuboid()
            }
        }
        assert_eq!(Bare.prosperity_band(), ProsperityBand::ANY);
        assert_eq!(Bare.escalation_band(), EscalationBand::ANY);
    }

    #[test]
    fn room_query_is_the_band_filtered_theme_query() {
        // entries_for_room is exactly entries_for with the band predicate:
        // an entry survives iff both its bands accept the room's tiers, and
        // it never introduces an entry outside the theme query.
        for theme in ThemeArchetype::ALL {
            for role in [
                StructureRole::Landmark,
                StructureRole::Secondary,
                StructureRole::Prop,
            ] {
                let base: Vec<&str> = entries_for(theme, role).map(|e| e.slug()).collect();
                for p in ProsperityTier::ALL {
                    for x in EscalationTier::ALL {
                        let gated: Vec<&str> = entries_for_room(theme, role, p, x)
                            .map(|e| e.slug())
                            .collect();
                        for s in &gated {
                            assert!(base.contains(s), "room query introduced {s}");
                        }
                        for e in entries_for(theme, role) {
                            let accepted =
                                e.prosperity_band().accepts(p) && e.escalation_band().accepts(x);
                            assert_eq!(
                                accepted,
                                gated.contains(&e.slug()),
                                "{} band/membership mismatch at {p:?}/{x:?}",
                                e.slug()
                            );
                        }
                    }
                }
            }
        }
    }
}
