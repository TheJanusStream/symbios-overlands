//! What the three pieces that carry words share (#2084): the panel the words
//! stand on. The pieces - the Signpost, the Message Board and the Note - are
//! themeless and of the [`Tool`] role, so no seeded world stands one: what a
//! sign says is for whoever places it to say.
//!
//! Each placed copy is an item of its own
//! ([`keeps_its_own_item`](crate::catalogue::items::play::keeps_its_own_item)),
//! or writing on one sign would write on every other.
//!
//! [`Tool`]: crate::catalogue::StructureRole::Tool

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{prim, quat_mul, quat_x};
use crate::pds::sign_words::SignWords;
use crate::pds::{
    AlphaModeKind, Fp, Fp2, Fp3, Fp4, Generator, GeneratorKind, SignSource,
    SovereignMaterialSettings, SovereignTextureConfig,
};

/// How far in front of its board a panel stands (m): enough that the two
/// never flicker into each other from across a square.
pub(super) const PROUD: f32 = 0.004;

/// What the words stand on.
#[derive(Clone, Copy)]
pub(super) enum Under {
    /// The letters alone, on whatever is behind the panel. The colour is
    /// what a version that knows no words shows in their place.
    Nothing([f32; 3]),
    /// A sheet of this colour.
    Sheet([f32; 3]),
}

/// `words` on a panel `size` metres wide and high, its middle at `at`,
/// facing the front (-Z) and turned by `turn` from there.
pub(super) fn panel(
    words: SignWords,
    size: [f32; 2],
    under: Under,
    at: [f32; 3],
    turn: Fp4,
) -> Generator {
    let (color, alpha_mode) = match under {
        Under::Nothing(color) => (color, AlphaModeKind::Blend),
        Under::Sheet(color) => (color, AlphaModeKind::Opaque),
    };
    let kind = GeneratorKind::Sign {
        source: SignSource::Text(words),
        size: Fp2(size),
        uv_repeat: Fp2([1.0, 1.0]),
        uv_offset: Fp2([0.0, 0.0]),
        material: SovereignMaterialSettings {
            base_color: Fp3(color),
            roughness: Fp(0.9),
            metallic: Fp(0.0),
            uv_scale: Fp(1.0),
            texture: SovereignTextureConfig::None,
            ..Default::default()
        },
        double_sided: false,
        alpha_mode,
        unlit: false,
        texture_filter: crate::pds::TextureFilter::default(),
    };
    prim(kind, at, quat_mul(turn, quat_x(FRAC_PI_2)))
}

#[cfg(test)]
mod tests {
    use crate::catalogue::items::play::keeps_its_own_item;
    use crate::catalogue::items::util::{assert_no_tilted_parents, assert_sanitize_stable};
    use crate::pds::sign_words::words_of;

    /// The three pieces say something as they come, every panel of them, and
    /// each copy placed is its own to write on.
    #[test]
    fn the_pieces_with_words_say_something_of_their_own() {
        for (slug, panels) in [("signpost", 2), ("message_board", 1), ("paper_note", 1)] {
            let tree = crate::catalogue::by_slug(slug).expect(slug).build("");
            let words = words_of(&tree);
            assert_eq!(words.len(), panels, "{slug}");
            assert!(words.iter().all(|w| !w.text.trim().is_empty()), "{slug}");
            assert!(keeps_its_own_item(&tree), "{slug}");
            assert_sanitize_stable(&tree, slug);
            assert_no_tilted_parents(&tree, slug);
        }
    }
}
