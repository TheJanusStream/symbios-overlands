//! How a worn thing is sized to the body that wears it.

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
