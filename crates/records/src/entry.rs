//! What a catalogue entry is: the types and the trait that the pieces, the
//! seeded worlds and the game all speak of, below all three. The pieces
//! themselves are `catalogue::items`, above.

use std::collections::HashMap;

use crate::pds::avatar::WearFit;
use crate::pds::{Generator, GrammarParams, SovereignMaterialSettings};
use crate::seeded::{EscalationBand, ProsperityBand, ThemeArchetype};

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
    /// Those who live in a world (#2160).
    Dwellers,
}

impl CatalogueCategory {
    pub const ALL: [Self; 6] = [
        Self::Buildings,
        Self::Plants,
        Self::Patterns,
        Self::Tools,
        Self::Attachments,
        Self::Dwellers,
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
            Self::Dwellers => "Animals and people",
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
    /// A herd, an animal or people who live where they are set down (#2160). Never
    /// part of a seeded settlement's pools: a seeded world settles its own.
    Dweller,
    /// What stands in a city's yards and on its squares (#2162) - a sandpit, a
    /// washing green, a pump, a kiosk - that a square of Berlin's is furnished
    /// with by slug. Themeless, and never part of the settlement Landmark/
    /// Secondary/Prop pools.
    Yard,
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
            Self::Dweller => "Animals and people",
            Self::Yard => "Squares and yards",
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
            | Self::Port
            | Self::Yard => CatalogueCategory::Buildings,
            Self::Attachment => CatalogueCategory::Attachments,
            Self::Plant => CatalogueCategory::Plants,
            Self::Pattern => CatalogueCategory::Patterns,
            Self::Tool => CatalogueCategory::Tools,
            Self::Dweller => CatalogueCategory::Dwellers,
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

/// One catalogue entry. Every implementor lives in its own file under
/// `catalogue::items`; the registry in `catalogue::items::ENTRIES` is the source of
/// truth for what ships in the build.
pub trait CatalogueEntry: Sync {
    /// Stable identifier - written into the game's
    /// `ui::inventory::PendingGeneratorDrop::generator_name` when the entry is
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
    /// `catalogue::entries_for` passes it over, so no settlement, lot or path draws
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
    fn variants(&self) -> &'static [PlantVariant] {
        &[]
    }

    /// Prosperity-tier span this entry suits (e.g. a scrap shanty is
    /// `Poor`, a marble fountain is `Rich`). Defaults to
    /// [`ProsperityBand::ANY`] so an untagged entry is eligible in rooms of
    /// any prosperity. Consulted by `catalogue::entries_for_room`.
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::ANY
    }

    /// Escalation-tier span this entry suits (e.g. a barricade is
    /// `Conflict`, a market stall is `Calm`). Defaults to
    /// [`EscalationBand::ANY`] so an untagged entry is eligible in rooms of
    /// any escalation. Consulted by `catalogue::entries_for_room`.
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
    /// the game's `world_builder::compile::pad`, which reads it from the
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

    /// What bounds its ruin where it stands in a settlement: its lean
    /// ([`ruin_max_lean`](Self::ruin_max_lean)), and that a house one walks
    /// into ([`walk_in`](Self::walk_in)) neither settles nor shrinks.
    fn ruin_bounds(&self) -> crate::pds::ruin::RuinBounds {
        crate::pds::ruin::RuinBounds {
            max_lean: self.ruin_max_lean(),
            walked_into: self.walk_in().is_some(),
        }
    }

    /// Whether one can walk in (#2174): a door that opens onto a room with
    /// something in it. It says how deep (m) the building may stand in the
    /// ground, for the floor of its room is to lie over the highest ground
    /// under it, where a settlement sinks the rest by
    /// [`MEMBER_SINK`](crate::foundation::MEMBER_SINK). A settlement stands
    /// one such building of its theme before any other, on level ground and
    /// never smaller than it was built. Its lamps may burn by day. `None`,
    /// the default, for the rest.
    fn walk_in(&self) -> Option<f32> {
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
    /// (`items::tools::my_teleporter::MyTeleporter`) stamp the local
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
    /// `catalogue::items`. Attachment-ness is overlands-only metadata: the avatar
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
    /// (`items::street::StreetSpec::build` in the catalogue) and draws its rows of
    /// buildings from alone. `None`, the default, for every other entry.
    fn street(&self) -> Option<&'static dyn Street> {
        None
    }
}

/// One named re-skin of a plant species.
///
/// `apply` mutates the generator's material map in place. It receives the
/// species' own authored materials, so a variant only has to override what
/// it actually changes.
pub struct PlantVariant {
    /// Stable identifier referenced by the seeded species pools. Renaming
    /// one silently drops the biome back to default materials, so treat it
    /// as part of the pool's contract.
    pub name: &'static str,
    /// Human-readable label for tooling.
    pub label: &'static str,
    /// Mutates the species' material slots into this variant's look.
    pub apply: fn(&mut HashMap<u16, SovereignMaterialSettings>),
}

/// Resolve a variant by name and apply it. An empty or unknown name leaves
/// the species' authored materials untouched, which is the correct fallback
/// for every pool entry that doesn't ask for a re-skin.
pub fn apply_named(
    variants: &'static [PlantVariant],
    name: &str,
    materials: &mut HashMap<u16, SovereignMaterialSettings>,
) {
    if name.is_empty() {
        return;
    }
    if let Some(v) = variants.iter().find(|v| v.name == name) {
        (v.apply)(materials);
    }
}

/// How far a street building may reach out from its lot's front or back
/// (m): steps, balconies, oriels, a cornice, an awning. Never from its
/// sides, where its neighbours stand.
pub const MAX_REACH_M: f32 = 2.0;

/// The street types of Berlin a theme dresses (#1598, #1600).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StreetKind {
    /// Berlin's perimeter-block house, the Altbau: three to seven storeys
    /// on a frontage of 12 to 20 m, shops on its ground floor where the
    /// building trades.
    House,
    /// The long block - a Gruenderzeit block, a Plattenbau slab - six to
    /// twelve storeys on a frontage of 24 to 48 m.
    Block,
    /// A low building of one or two storeys: a cottage row, or, where it
    /// trades, a shop, a workshop.
    Low,
    /// A detached house or a villa (#1600): one to three storeys on a
    /// frontage of 8 to 16 m, standing free in its garden, homes only.
    Detached,
    /// A hall (#1600) - a works hall, a warehouse, a retail box - of one or
    /// two tall storeys on a frontage of 16 to 96 m: a store's front where
    /// it trades, a works' doors where it does not.
    Hall,
}

impl StreetKind {
    /// Every kind.
    pub const ALL: [Self; 5] = [
        Self::House,
        Self::Block,
        Self::Low,
        Self::Detached,
        Self::Hall,
    ];

    /// The frontages a copy is built at (m), smallest first.
    pub fn frontages(self) -> &'static [u16] {
        match self {
            StreetKind::House => &[12, 16, 20],
            StreetKind::Block => &[24, 36, 48],
            StreetKind::Low => &[8, 12, 16, 24],
            StreetKind::Detached => &[8, 10, 12, 16],
            StreetKind::Hall => &[16, 24, 36, 48, 72, 96],
        }
    }

    /// The depths a copy is built at (m), smallest first: down to a side
    /// wing's, or a garage's, so a narrow footprint is drawn near its own
    /// size rather than shrunk.
    pub fn depths(self) -> &'static [u16] {
        match self {
            StreetKind::House | StreetKind::Block => &[8, 11, 14],
            StreetKind::Low => &[6, 9, 13, 17],
            StreetKind::Detached => &[8, 10, 12, 16],
            StreetKind::Hall => &[12, 16, 24, 36, 48],
        }
    }

    /// The storeys a copy is built with, fewest first.
    pub fn storeys(self) -> &'static [u8] {
        match self {
            StreetKind::House => &[3, 4, 5, 6, 7],
            StreetKind::Block => &[6, 8, 10, 12],
            StreetKind::Low => &[1, 2],
            StreetKind::Detached => &[1, 2, 3],
            StreetKind::Hall => &[1, 2],
        }
    }

    /// Whether it stands free (#1600): no neighbour against its sides, so
    /// they have windows - a detached house.
    pub fn freestanding(self) -> bool {
        self == StreetKind::Detached
    }

    /// Whether its ground floor may trade: a detached house's never does.
    pub fn trades(self) -> bool {
        self != StreetKind::Detached
    }

    /// The fit an entry of this kind is built at where no footprint shapes
    /// it: in the inventory, on a road network's lot.
    pub fn default_fit(self) -> StreetFit {
        match self {
            StreetKind::House => StreetFit::new(16, 14, 5, true),
            StreetKind::Block => StreetFit::new(36, 14, 8, false),
            StreetKind::Low => StreetFit::new(12, 13, 2, false),
            StreetKind::Detached => StreetFit::new(10, 10, 2, false),
            StreetKind::Hall => StreetFit::new(36, 24, 1, false),
        }
    }

    /// A short name, for logs and test failures.
    pub fn name(self) -> &'static str {
        match self {
            StreetKind::House => "street house",
            StreetKind::Block => "long block",
            StreetKind::Low => "low building",
            StreetKind::Detached => "detached house",
            StreetKind::Hall => "hall",
        }
    }
}

/// The step of `steps` nearest `value`; of two as near, the lower.
fn nearest<T: Copy + Into<f32>>(steps: &[T], value: f32) -> T {
    steps
        .iter()
        .copied()
        .min_by(|a, b| {
            let (da, db) = (((*a).into() - value).abs(), ((*b).into() - value).abs());
            da.total_cmp(&db)
        })
        .expect("a kind has steps")
}

/// What a street building is built to (#1598): its frontage along the
/// street (local X) and its depth back from it (local Z) in whole metres,
/// its storeys, and whether its ground floor trades.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StreetFit {
    pub frontage: u16,
    pub depth: u16,
    pub storeys: u8,
    pub trade: bool,
}

impl StreetFit {
    pub const fn new(frontage: u16, depth: u16, storeys: u8, trade: bool) -> Self {
        StreetFit {
            frontage,
            depth,
            storeys,
            trade,
        }
    }

    /// The frontage (m).
    pub fn frontage_m(self) -> f32 {
        f32::from(self.frontage)
    }

    /// The depth (m).
    pub fn depth_m(self) -> f32 {
        f32::from(self.depth)
    }

    /// How far its building reaches from its lot's middle, turned any way
    /// (m): half the diagonal of its lot and the [`MAX_REACH_M`] its front
    /// and back may stand out.
    pub fn reach_m(self) -> f32 {
        self.frontage_m().hypot(self.depth_m() + 2.0 * MAX_REACH_M) / 2.0
    }

    /// The fit `kind` builds nearest `self`: each dimension on its nearest
    /// step, and trading only where the kind may.
    pub fn snapped(self, kind: StreetKind) -> Self {
        StreetFit {
            frontage: nearest(kind.frontages(), self.frontage_m()),
            depth: nearest(kind.depths(), self.depth_m()),
            storeys: nearest(kind.storeys(), f32::from(self.storeys)),
            trade: self.trade && kind.trades(),
        }
    }
}

/// A street building of the catalogue (#1598), as whoever stands one on a lot
/// asks for it: `items::street::StreetSpec`, above.
pub trait Street: Sync {
    fn kind(&self) -> StreetKind;

    /// The one generator every copy of it is drawn from (#1646), whatever fit
    /// the copy stands at.
    fn generator(&self) -> Generator;

    /// The grammar values [`Self::generator`] is drawn at `fit` with, snapped
    /// to its kind's steps: the fit's own declarations, by name.
    fn fit_values(&self, fit: StreetFit) -> GrammarParams;

    /// Itself, for the catalogue, which knows what it is.
    fn as_any(&self) -> &dyn std::any::Any;
}

/// The numbers of the jetty that a world is laid out and compiled by: it is
/// walked to the shore until its head stands in the water.
pub mod jetty {
    /// The head's width across the deck and its depth along it (m).
    pub const HEAD: [f32; 2] = [4.4, 3.2];
    /// A seeded world's jetty's length (m, #1782): out to 0.8 m of water or
    /// more off 95 % of the shores the compile walks one to, measured over a
    /// fleet's full maps. The compile reads its head's depth at it.
    pub const SEEDED_LENGTH: f32 = 18.0;
    /// How far the deck runs back onto the bank past the origin (m).
    pub const BACK: f32 = 2.5;
    /// How high a jetty's deck stands over the water a world places it at (m).
    pub const FREEBOARD: f32 = 0.6;
    /// How far either side of a jetty's middle a boat lies at its head (m):
    /// the head's half width, a boat's half beam and a gap.
    pub const BERTH_OFF: f32 = HEAD[0] * 0.5 + 0.95 + 0.35;
}

/// What a seeded town builds and moors at its water (#2117), and the numbers
/// it is laid out by.
pub mod waterside {
    /// How long one length of quay wall is (m).
    pub const QUAY: f32 = 8.0;
    /// How far behind its face a length of quay stands on the ground (m): its
    /// origin. Its stones cover the ground from the face to nearly there.
    pub const QUAY_STANDS: f32 = 5.5;
    /// How much higher its stones lie than the ground behind it (m).
    pub const QUAY_TOP: f32 = 0.1;
    /// How wide a pier is (m), and the lengths one is built in.
    pub const PIER_WIDE: f32 = 2.8;
    pub const PIERS: [f32; 3] = [16.0, 24.0, 34.0];

    /// How large a boat of a town's fleet is.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum Boat {
        /// To row, or to sit in.
        Small,
        /// To fish or to sail with.
        Middle,
        /// The ship in the harbour.
        Large,
    }

    impl Boat {
        /// Half her length and half her beam (m), oars and yards left out.
        pub fn half(self) -> [f32; 2] {
            match self {
                Self::Small => [2.9, 1.1],
                Self::Middle => [6.0, 2.0],
                Self::Large => [12.5, 3.5],
            }
        }
    }

    /// One kind of thing at the water. The front of each looks out over it; a
    /// boat's stem points along X.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum Piece {
        /// A length of the quay's wall.
        Quay,
        /// A pier, the `n`th of [`PIERS`].
        Pier(usize),
        Bollard,
        Lamp,
        /// One of three heaps of goods.
        Goods(usize),
        Crane,
        /// A harbour light.
        Beacon,
        Boat {
            size: Boat,
            /// Which of the town's three colours she wears.
            colour: usize,
            under_sail: bool,
        },
    }
}

/// What a person can turn about a street building that stands in a world
/// (#2084): `items::street::dials` in the catalogue, which knows the building
/// by its rules. `values` are its placement's own, `seed` its look.
pub trait HouseDials {
    fn kind(&self) -> StreetKind;

    /// The numbers of floors to offer beside the one it has, that one
    /// included.
    fn floors(&self, values: &GrammarParams, seed: Option<u64>) -> Vec<u8>;

    /// Whether its ground floor can become a shop, or stop being one.
    fn may_turn_trade(&self, values: &GrammarParams, seed: Option<u64>) -> bool;

    /// The look after the one `seed` draws, if there is another.
    fn next_look(&self, values: &GrammarParams, seed: Option<u64>) -> Option<u64>;

    /// How many floors it stands with under a placement's `values`.
    fn storeys(&self, values: &GrammarParams) -> u8;

    /// Whether its ground floor trades under a placement's `values`.
    fn trades(&self, values: &GrammarParams) -> bool;

    fn set_storeys(&self, values: &mut GrammarParams, storeys: u8);

    fn set_trades(&self, values: &mut GrammarParams, trades: bool);
}
