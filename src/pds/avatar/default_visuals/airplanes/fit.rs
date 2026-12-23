//! What every part of a redrawn airplane reads her by: the coats of her
//! drawings, off her livery, and the machine they are fitted to. The
//! rotorcraft's (`helicopters::fit`), over a fuselage instead of a pod.

use bevy::math::Vec3;

use crate::pds::texture::SovereignMaterialSettings;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::craftwork::air_loads::{Cabin, Shell};
use super::super::craftwork::{Coat, Work, device, stock};
use super::FusePlan;
use super::flight::Orders;

/// A saddler's brown, and what a machine of another age is upholstered in.
pub(super) const HIDE: Coat = Coat::new([0.46, 0.22, 0.09], 0.70);
const FOAM: Coat = Coat::new([0.62, 0.64, 0.68], 0.80);

/// In how many coats a machine is drawn at the most, beside the livery her
/// body is in: each is a draw in every part it is used in.
pub(super) const COATS: usize = 13;

/// The coats of her drawings.
#[derive(Clone, Copy)]
pub(super) struct Paints {
    pub(super) body: Coat,
    /// Her scheme's second hue.
    pub(super) second: Coat,
    /// Her owner's accent, as paint: a lamp's glow is not taken along.
    pub(super) accent: Coat,
    pub(super) metal: Coat,
    pub(super) dark: Coat,
    /// What frames her panes: told from the body they are let into.
    pub(super) frame: Coat,
    /// The light in a pane.
    pub(super) glint: Coat,
    gilt: Coat,
    pub(super) cabin: Cabin,
}

/// `m`'s colour as paint.
fn paint(m: &SovereignMaterialSettings) -> Coat {
    let like = Coat::like(m);
    if m.emission_strength.0 > 0.0 {
        Coat::new(like.rgb(), 0.6)
    } else {
        like
    }
}

impl Paints {
    /// Off her livery's surfaces, in the order named, for a machine of `mood`
    /// that is `ornateness`: an ornate one's figure is gilt.
    pub(super) fn new(
        [body, second, accent, metal, dark, lamp]: [&SovereignMaterialSettings; 6],
        mood: Mood,
        ornateness: OrnatenessTier,
    ) -> Self {
        let [body, second, accent] = [body, second, accent].map(paint);
        let [metal, dark] = [metal, dark].map(Coat::like);
        let hide = if mood == Mood::Neon { FOAM } else { HIDE };
        let gilt = if ornateness == OrnatenessTier::Ornate {
            stock::BRASS
        } else {
            stock::LIME
        };
        Self {
            body,
            second,
            accent,
            metal,
            dark,
            frame: metal.clear_of(body, dark),
            glint: Coat::new([0.80, 0.88, 0.92], 0.25),
            gilt,
            cabin: Cabin {
                hide,
                piping: stock::LIME.clear_of(hide, dark),
                metal,
                dark,
                dial: Coat::like(lamp),
            },
        }
    }

    /// What a figure is painted in on `ground`: her second hue where it can
    /// be told from it, or else what her body's is - and brass or her dark
    /// where the two hues would make a state's colours of it ([`device::flags`]).
    pub(super) fn on(&self, ground: Coat) -> Coat {
        let far = |c: Coat| (c.luma() - ground.luma()).abs();
        let first = if far(self.second) > 0.20 {
            self.second
        } else {
            self.gilt.clear_of(ground, self.dark)
        };
        if device::flags(first, ground) {
            stock::BRASS.clear_of(ground, self.dark)
        } else {
            first
        }
    }
}

/// One machine as every part of her reads her; `C` is her type's livery.
pub(super) struct Fit<'a, C> {
    pub(super) plan: &'a FusePlan,
    /// Her fuselage's skin, in the drawn frame.
    pub(super) shell: &'a Shell,
    pub(super) c: &'a C,
    pub(super) p: &'a Paints,
    /// Her size over that of the nominal machine, and her cabin's.
    pub(super) k: f32,
    pub(super) room: f32,
    pub(super) out: Orders,
    pub(super) wear: WearTier,
    pub(super) ornateness: OrnatenessTier,
}

impl<C> Fit<'_, C> {
    /// The drawn station of the prototype's `z`.
    pub(super) fn z(&self, z: f32) -> f32 {
        self.plan.at(0.0, 0.0, z)[2]
    }

    /// A prototype point in the drawn frame.
    pub(super) fn v(&self, x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::from(self.plan.at(x, y, z))
    }

    /// Whether she is dressed at least so far.
    pub(super) fn adorned(&self) -> bool {
        self.ornateness != OrnatenessTier::Plain
    }

    pub(super) fn ornate(&self) -> bool {
        self.ornateness == OrnatenessTier::Ornate
    }

    /// How many of `all` mendings her wear has brought her.
    pub(super) fn mended(&self, all: usize) -> usize {
        match self.wear {
            WearTier::Pristine => 0,
            WearTier::Worn => all.div_ceil(2),
            WearTier::Battered => all,
        }
    }

    /// A floor at the height `y` (the prototype's) in boards from station to
    /// station, each as wide as her shell is at both its ends and let into
    /// it.
    pub(super) fn boards(&self, w: &mut Work, coat: Coat, stations: &[f32], y: f32) {
        let y = self.v(0.0, y, 0.0).y;
        for pair in stations.windows(2) {
            let half = pair
                .iter()
                // Its lower edge is the one a belly's curve would let out.
                .flat_map(|&z| [(self.z(z), y), (self.z(z), y - 0.012)])
                .map(|(z, y)| self.shell.at([z, self.shell.up_at(z, y)], 1.0, 0.0).x)
                .fold(f32::MAX, f32::min);
            let [a, b] = [pair[0], pair[1]].map(|z| self.z(z));
            if half > 0.01 {
                w.block(
                    coat,
                    [2.0 * half, 0.012, b - a + 0.004],
                    [0.0, y - 0.006, (a + b) / 2.0],
                );
            }
        }
    }

    /// A board of `n` slats, `[wide, long]` as drawn, its top about `top`:
    /// let at either end into a bearer, which is what it is held up by.
    pub(super) fn slats(
        &self,
        w: &mut Work,
        [slat, bearer]: [Coat; 2],
        top: Vec3,
        [wide, long]: [f32; 2],
        n: usize,
    ) {
        let k = self.k;
        let pitch = wide / n as f32;
        for i in 0..n {
            let x = (i as f32 + 0.5) * pitch - wide / 2.0;
            let at = top + Vec3::new(x, -0.005 * k, 0.0);
            w.block(slat, [pitch - 0.005 * k, 0.010 * k, long], at.to_array());
        }
        for end in [-1.0f32, 1.0] {
            let at = top + Vec3::new(0.0, -0.013 * k, end * (long / 2.0 - 0.008 * k));
            w.block(
                bearer,
                [wide + 0.004 * k, 0.018 * k, 0.024 * k],
                at.to_array(),
            );
        }
    }

    /// Plates riveted over holes in her shell: `[z0, z1, up0, up1]` in the
    /// prototype's stations, each on its side and `off` over the bare shell:
    /// as proud as the paint there is. A worn machine has half of them, a
    /// battered one all.
    pub(super) fn plates(&self, w: &mut Work, plates: &[([f32; 4], f32, f32)]) {
        let n = self.mended(plates.len());
        for (i, &([z0, z1, u0, u1], side, off)) in plates.iter().take(n).enumerate() {
            let coat = [self.p.metal, stock::LIME.shade(0.72), self.p.dark][i % 3];
            let field = [[self.z(z0), self.z(z1)], [u0, u1]];
            self.shell.field(w, coat, field, side, [2, 2], off + 0.003);
            // A rivet in each corner, through the plate into the skin.
            for (a, b) in [(0.12f32, 0.14f32), (0.88, 0.14), (0.12, 0.86), (0.88, 0.86)] {
                let p = [self.z(z0 + (z1 - z0) * a), u0 + (u1 - u0) * b];
                let at = self.shell.at(p, side, off + 0.001);
                w.block(stock::SHADE, [0.010 * self.k; 3], at.to_array());
            }
        }
    }
}
