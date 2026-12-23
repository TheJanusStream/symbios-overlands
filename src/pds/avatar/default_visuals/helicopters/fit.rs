//! What every part of a redrawn helicopter reads her by: the coats of her
//! drawings, off her livery, and the machine they are fitted to.

use bevy::math::{Quat, Vec3};

use crate::pds::texture::SovereignMaterialSettings;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::craftwork::air_loads::{Cabin, Shell, shown};
use super::super::craftwork::{Coat, Work, along, device, stock};
use super::PodPlan;
use super::sortie::Outing;

/// A saddler's brown, and what a machine of another age is upholstered in.
const HIDE: Coat = Coat::new([0.46, 0.22, 0.09], 0.70);
const FOAM: Coat = Coat::new([0.62, 0.64, 0.68], 0.80);

/// In how many coats a machine is drawn at the most, beside the livery her
/// body is in: each is a draw in every part it is used in.
pub(super) const COATS: usize = 12;

/// The coats of her drawings.
#[derive(Clone, Copy)]
pub(super) struct Paints {
    pub(super) body: Coat,
    /// Her scheme's second hue.
    pub(super) second: Coat,
    /// Her owner's accent.
    pub(super) accent: Coat,
    pub(super) metal: Coat,
    pub(super) dark: Coat,
    /// What frames her panes: told from the body they are let into.
    pub(super) frame: Coat,
    /// Tinted panes, and the light in the clear ones.
    pub(super) glass: Coat,
    pub(super) glint: Coat,
    /// What her figure is painted in.
    pub(super) figure: Coat,
    pub(super) cabin: Cabin,
}

/// Whether of three coats one is blue, one is white and one is red.
fn flies_a_flag(coats: [Coat; 3]) -> bool {
    let has = |hue: fn([f32; 3]) -> bool| coats.iter().any(|coat| hue(coat.rgb()));
    has(|[r, g, b]| b > 1.4 * r && b > 1.15 * g)
        && has(|[r, g, b]| r.min(g).min(b) > 0.45 && r.max(g).max(b) < 1.45 * r.min(g).min(b))
        && has(|[r, g, b]| r > 2.2 * g && r > 2.2 * b)
}

impl Paints {
    /// Off her livery's surfaces, in the order named, for a machine of `mood`
    /// that is `ornateness`: an ornate one's figure is gilt.
    pub(super) fn new(
        [body, second, accent, metal, dark, glass, lamp]: [&SovereignMaterialSettings; 7],
        mood: Mood,
        ornateness: OrnatenessTier,
    ) -> Self {
        let [body, metal, dark] = [body, metal, dark].map(Coat::like);
        let [second, accent] = [second, accent].map(Coat::like);
        // Three such hues beside each other are a flag.
        let second = if flies_a_flag([body, second, accent]) {
            dark
        } else {
            second
        };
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
            glass: Coat::like(glass),
            glint: Coat::new([0.80, 0.88, 0.92], 0.25),
            figure: device::worn(mood, gilt.clear_of(body, dark), body),
            cabin: Cabin {
                hide,
                piping: stock::LIME.clear_of(hide, dark),
                metal,
                dark,
                dial: Coat::like(lamp),
            },
        }
    }
}

/// One machine as every part of her reads her; `C` is her type's livery.
pub(super) struct Fit<'a, C> {
    pub(super) plan: &'a PodPlan,
    /// Her body's skin, in the drawn frame.
    pub(super) shell: &'a Shell,
    pub(super) c: &'a C,
    pub(super) p: &'a Paints,
    /// Her size over that of the nominal machine, and her cabin's.
    pub(super) k: f32,
    pub(super) room: f32,
    pub(super) out: Outing,
    pub(super) wear: WearTier,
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

    /// A floor at the height `y` (the prototype's) in boards from station to
    /// station, each as wide as her shell is at both its ends and let into
    /// it.
    pub(super) fn boards(&self, w: &mut Work, stations: &[f32], y: f32) {
        let y = self.v(0.0, y, 0.0).y;
        for pair in stations.windows(2) {
            let half = pair
                .iter()
                .map(|&z| {
                    let z = self.z(z);
                    self.shell.at([z, self.shell.up_at(z, y)], 1.0, 0.0).x
                })
                .fold(f32::MAX, f32::min);
            let [a, b] = [pair[0], pair[1]].map(|z| self.z(z));
            if half > 0.01 {
                w.block(
                    self.p.cabin.dark,
                    [2.0 * half - 0.004, 0.012, b - a + 0.004],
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

    /// The figure of her mood on each flank of her shell, about the place
    /// `[z, up]` (the station in the prototype's frame), `half` as high.
    pub(super) fn figures(&self, w: &mut Work, [z, up]: [f32; 2], half: f32) {
        let middle = [self.z(z), up];
        // The height a radian of her flank stands for there.
        let high = self
            .shell
            .at([middle[0], up + 0.1], 1.0, 0.0)
            .distance(self.shell.at([middle[0], up - 0.1], 1.0, 0.0))
            / 0.2;
        for side in [1.0f32, -1.0] {
            let on = |[across, over]: [f32; 2]| {
                let p = [middle[0] - across * side, middle[1] + over / high];
                (self.shell.at(p, side, 0.0012), self.shell.out(p, side))
            };
            let one = device::laid(self.out.mood, self.p.figure, half, on);
            w.put(&one, Vec3::ZERO, Quat::IDENTITY);
        }
    }

    /// The figure of her mood on a round board of its own, facing `out` at
    /// `at`, for a machine with no skin to paint it on.
    pub(super) fn badge(&self, w: &mut Work, at: Vec3, out: Vec3, half: f32) {
        let other = if self.p.figure.luma() > 0.4 {
            self.p.dark
        } else {
            stock::LIME
        };
        let ground = self.p.second.clear_of(self.p.figure, other);
        let mut one = Work::new();
        one.drum(ground, [half * 1.30, 0.010], [0.0; 3], along(Vec3::Z), 0.0);
        one.put(
            &device::figure(self.out.mood, self.p.figure, half),
            Vec3::Z * 0.006,
            Quat::IDENTITY,
        );
        w.put(&one, at, shown(out));
    }

    /// Plates riveted over holes in her shell: `[z0, z1, up0, up1]` in the
    /// prototype's stations, each on its side and `off` over the bare shell:
    /// as proud as the paint there is. A worn machine has the first two, a
    /// battered one all of them.
    pub(super) fn plates(&self, w: &mut Work, plates: &[([f32; 4], f32, f32)]) {
        let n = match self.wear {
            WearTier::Pristine => 0,
            WearTier::Worn => 2,
            WearTier::Battered => plates.len(),
        };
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
