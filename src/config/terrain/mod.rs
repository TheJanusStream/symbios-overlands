//! Terrain generation (terrain/).

pub const GRID_SIZE: usize = 512;
pub const CELL_SCALE: f32 = 2.0;
pub const HEIGHT_SCALE: f32 = 50.0;

/// What the ground offers whatever grows on it (`crate::ground_cover`,
/// #1674): the cover mask's resolution and what blocks it.
pub mod ground_cover {
    /// Cover texels per heightmap cell along each side: at the default
    /// 2 m cell a texel is 1 m, finer than any road or wall worth
    /// keeping grass off, coarse enough to redraw in milliseconds.
    pub const TEXELS_PER_CELL: usize = 2;
    /// A solid shape whose lowest point stands more than this above the
    /// ground under its middle stands clear of it: grass grows under a
    /// bridge, a raised deck or a roof's overhang, not under a wall.
    pub const GROUNDED_REACH: f32 = 1.0;
    /// Ground lower than this above the water line, or under it, grows
    /// nothing.
    pub const WATER_MARGIN: f32 = 0.1;
    /// How long the world must hold still before the mask is redrawn
    /// (s): an editor drag or a compile settling redraws it once.
    pub const REBUILD_DEBOUNCE: f32 = 0.5;
    /// Horizontal directions a convex shape's outline is taken in: 16
    /// finds a box's four corners exactly and rounds a ball to a
    /// hexadecagon.
    pub const OUTLINE_DIRECTIONS: usize = 16;
    /// Ground with a static shape standing at least this high over it
    /// (m) is sheltered from what falls (#1685): dry under a roof or a
    /// table, wet under a road's deck, a curb or a bench seat lower
    /// than this.
    pub const SHELTER_CLEARANCE: f32 = 0.5;
}

/// How much daylight gets in under a roof (`crate::ground_cover::daylight`,
/// #2174).
pub mod daylight {
    /// A roof no more than this over the ground (m) is none: a table, a bench,
    /// a car.
    pub const ROOM_M: f32 = 1.9;
    /// How high over the floor light is felt (m): a head's height, over the
    /// tables and the counters.
    pub const HEAD_M: f32 = 1.4;
    /// How far off what stands in the way of the light is still in its way (m).
    pub const REACH_M: f32 = 14.0;
    /// The same straight up, where a roof is a roof however high it is.
    pub const OVERHEAD_M: f32 = 150.0;
    /// What a wall in the daylight counts for, where the sky itself is 1.
    pub const A_LIT_WALL: f32 = 0.6;
    /// Roofs this near the eye (m) are felt and drawn first.
    pub const NEAR_M: f32 = 70.0;
    /// How long a frame feels for (ms).
    pub const A_FRAME_MS: f32 = 0.7;
    /// How much of the sky's light a place without any daylight lacks. Not all
    /// of it: a room's own walls send back what little there is, and nobody
    /// is to stand in the dark.
    pub const DIMS: f32 = 0.86;
    /// How far an eye opens up where there is no daylight at all (stops), and
    /// how long it takes to open and to shut (s, to a third of the way left).
    pub const EYE_STOPS: f32 = 1.7;
    pub const EYE_OPENS_S: f32 = 0.9;
    pub const EYE_SHUTS_S: f32 = 0.35;
    /// Where on a body its light is taken (m over its feet), and how long it
    /// takes to change (s, to a third of the way left).
    pub const CHEST_M: f32 = 1.0;
    pub const BODY_TAKES_S: f32 = 0.2;
}

pub mod crags;
pub mod far;

// --- Water volume (visual) -----------------------------------------------
pub mod water;

// --- Avatar-terrain contact (interaction Phase 3, #245) ------------------
/// Engine-tuning constants for the terrain side of the
/// avatar-world interaction framework
/// ([`crate::interaction::classifier`]). These are behaviour
/// constants by design (mirroring `water::wake`), not authored
/// per-room.
pub mod ground {
    /// Grounding tolerance (m) for *entering* terrain contact. The
    /// classifier probes the avatar's body bottom
    /// (`origin.y − total_height/2`) against the heightmap surface
    /// height at that XZ; contact begins when the body bottom is
    /// within this distance above the surface (or below it). Sized
    /// to the humanoid grounded-ray pad (0.1 m at
    /// `src/player/humanoid.rs`) plus a margin for capsule rest
    /// height and heightmap bilerp error.
    pub const CONTACT_SLACK: f32 = 0.30;
    /// Grounding tolerance (m) for *leaving* terrain contact - the
    /// wide arm of a Schmitt trigger, identical in spirit to
    /// `water::wake::CONTACT_EXIT_SLACK`. Absorbs the few-cm
    /// physics jitter of a capsule resting on a heightfield so a
    /// standing avatar does not chatter Exit→Enter (which would
    /// reset footprint stamping every frame).
    pub const CONTACT_EXIT_SLACK: f32 = 0.55;
    /// Reference downward speed (m/s) that maps a terrain contact's
    /// `intensity` to 1.0. Vertical impact speed at or above this
    /// (a hard landing) is a full-strength contact; gentler motion
    /// scales linearly below it.
    pub const INTENSITY_VEL_REF: f32 = 5.0;
    /// Intensity floor while simply grounded (no vertical speed).
    /// Keeps a standing avatar registering a faint, continuous
    /// contact so footprints accrue when standing still - the
    /// "stand still → faint footprint" acceptance criterion.
    pub const INTENSITY_GROUNDED_FLOOR: f32 = 0.12;
}

// --- Splat stains overlay (interaction Phase 3, #245) -------------------
/// CPU-stamped wetness / dust / footprint overlay sampled by
/// `splat.wesl`. The texture addresses the world toroidally: world
/// XZ → `fract(xz / WORLD_PERIOD)`, sampled with a Repeat sampler.
/// There is therefore no camera-recentred ring buffer and no
/// origin-pop (the "follows camera without re-centering pop"
/// criterion is met by construction); the trade-off is that stains
/// repeat every `WORLD_PERIOD` metres, invisible in practice for
/// ephemeral marks at this period.
pub mod stains {
    /// Square stains-texture resolution (texels per side). RGBA8 on
    /// the GPU; an f32 shadow buffer of the same dimensions is kept
    /// CPU-side for slow-decay precision (a 5-minute footprint
    /// half-life would otherwise quantise to a fixed u8 and never
    /// fade).
    pub const TEXEL_DIM: usize = 256;
    /// World-space side length (m) the texture tiles over. At
    /// `TEXEL_DIM` 256 this is `WORLD_PERIOD / 256` ≈ 0.25 m per
    /// texel - fine enough for a footprint, coarse enough that the
    /// window comfortably surrounds the local avatar.
    pub const WORLD_PERIOD: f32 = 64.0;
    /// Seconds between `decay_stains` passes. Decay is computed from
    /// the real elapsed time since the last pass, so the cadence
    /// only bounds cost, not the fade curve.
    pub const DECAY_INTERVAL: f32 = 0.25;
    /// Half-life (s) of the wetness channel (R). ~4 half-lives in
    /// 30 s ⇒ a wet patch is visually gone after ~30 s.
    pub const WET_HALFLIFE: f32 = 8.0;
    /// Half-life (s) of the dust channel (G) - a brief haze that
    /// flashes the albedo lighter then clears within ~2 s.
    pub const DUST_HALFLIFE: f32 = 0.4;
    /// Half-life (s) of the footprint-indent channel (B). ~4
    /// half-lives in 300 s ⇒ a footprint decays over ~5 min.
    pub const FOOTPRINT_HALFLIFE: f32 = 70.0;
    /// Seconds after an avatar's last water contact during which
    /// terrain contacts still deposit wetness (tracked feet carry
    /// water onto land).
    pub const WET_CARRY_SECS: f32 = 6.0;
    /// Per-stamp additive footprint deposit (channel B), before the
    /// Gaussian falloff. Small so a footprint builds up over a few
    /// dwell frames rather than saturating instantly.
    pub const FOOTPRINT_DEPOSIT: f32 = 0.05;
    /// Per-stamp dust deposit (channel G) at full intensity, scaled
    /// by contact intensity. Larger than the footprint deposit so a
    /// fast pass reads as a visible (if short-lived) haze.
    pub const DUST_DEPOSIT: f32 = 0.35;
    /// Wetness deposit (channel R) per stamp while the avatar is
    /// still carrying water. Saturates the patch quickly.
    pub const WET_DEPOSIT: f32 = 0.6;
    /// Multiplier on the contact `footprint_radius` that sizes the
    /// Gaussian stamp disc in world metres.
    pub const STAMP_RADIUS_SCALE: f32 = 1.0;
}

// --- Splat material ------------------------------------------------------
pub mod splat;
