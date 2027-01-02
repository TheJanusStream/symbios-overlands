//! The roofs, which are the signature of the set (#972): slopes that hang in
//! a curve, eaves that lift towards every corner, ribs of round tiles with
//! their ends in a row, and ridges that end in a flourish.
//!
//! A slope is a grammar that lays strips of short straight pieces on the
//! curve ([`Roof::skin`]); ridges, boards and gables are chains of bars along
//! the same curve ([`course`]), all bound into one or two parts. A roof is
//! one part with the rest nested in it: it stays or falls as one.

use bevy::math::{Mat3, Quat, Vec3};
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::items::util::{
    bind, blade, carried, cuboid_tapered_xz, firm, id_quat, limb, nest, number, plus, prim, quat_y,
    quat_z, slab,
};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::Coat;

/// What a roof is laid with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Skin {
    /// Hollow tiles with round ribs between them, this far apart.
    Tiles(f32),
    /// Cypress bark, thick at the eaves.
    Bark,
    /// Straw, thicker still: new, or old and mossy.
    Straw,
    OldStraw,
}

/// How a roof ends at its short sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Ends {
    /// Slopes on all four sides that meet on the corners' lines.
    Hip,
    /// Side slopes that run in this far, under a gable that stands out over
    /// them by the second number.
    Gablet(f32, f32),
    /// Two slopes only.
    Gable,
    /// The front slope alone, its upper edge on the origin against a wall: a
    /// long eave, with nothing behind the wall it hangs on.
    Lean,
}

/// What stands at the ends of a ridge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Crest {
    /// Nothing: a tower's storey, or a roof something else crowns.
    None,
    /// A shield-shaped end tile.
    Tile,
    /// A tail that sweeps up and in, in this coat.
    Tail(Coat),
    /// Crossed poles over a straw ridge.
    Poles,
    /// A shrine's: gilt-tipped boards crossed at both ends of the ridge and
    /// short logs laid across it.
    Finials,
}

/// A roof, its ridge along X, drawn round the origin: its eaves' line lies
/// at y 0 in the middle of each side.
#[derive(Clone, Copy, Debug)]
pub(in crate::items) struct Roof {
    /// Half its length along the ridge and half its depth, over the eaves.
    pub half: [f32; 2],
    /// How far in from the eaves its slopes run, and how high they climb.
    pub run: f32,
    pub rise: f32,
    /// The share of the climb a straight slope would have; the rest curves.
    pub straight: f32,
    pub ends: Ends,
    /// How much a corner lifts, and from how far away.
    pub lift: f32,
    pub reach: f32,
    /// How far the eaves stand out over the walls: so far the rafters show.
    pub over: f32,
    pub skin: Skin,
    /// The rafters, the boards at the eaves and the gables; the rafters' ends.
    pub frame: Coat,
    pub tips: Coat,
    pub crest: Crest,
}

impl Roof {
    /// A roof with this set's usual sweep over eaves of `half`.
    pub fn tiled(half: [f32; 2], rise: f32, ends: Ends, over: f32) -> Self {
        Self {
            half,
            run: half[1],
            rise,
            straight: 0.52,
            ends,
            lift: 0.13 * half[1] + 0.08,
            reach: 0.7 * half[1],
            over,
            skin: Skin::Tiles(0.34),
            frame: Coat::HinokiPlain,
            tips: Coat::White,
            crest: Crest::Tile,
        }
    }

    /// How far in the side slopes run, and how far a gable stands out over
    /// them.
    fn sides(&self) -> [f32; 2] {
        match self.ends {
            Ends::Hip => [self.run, 0.0],
            Ends::Gablet(deep, out) => [deep, out],
            Ends::Gable | Ends::Lean => [0.0, 0.0],
        }
    }

    /// Whether its slopes end in the plane of a gable, straight up.
    fn plain(&self) -> bool {
        matches!(self.ends, Ends::Gable | Ends::Lean)
    }

    /// The climb `[a, b]` of `a s + b s^2`, and how fast the corners' lift
    /// goes up the slope.
    fn curve(&self) -> [f32; 3] {
        [
            self.rise * self.straight / self.run,
            self.rise * (1.0 - self.straight) / (self.run * self.run),
            self.lift * 0.85 / self.run,
        ]
    }

    /// The share of a corner's lift felt `c` metres from it along the eaves.
    fn felt(&self, c: f32) -> f32 {
        (1.0 - c / self.reach).max(0.0).powi(2)
    }

    /// How high the slope lies `s` metres in from the eaves and `c` metres
    /// from the corner.
    pub fn height(&self, s: f32, c: f32) -> f32 {
        let [a, b, q] = self.curve();
        a * s + b * s * s + self.felt(c) * (self.lift - q * s)
    }

    /// How high the ridge's foot lies over the eaves.
    pub fn top(&self) -> f32 {
        self.height(self.run, self.half[0].max(self.reach))
    }

    /// The end of the main ridge from its middle.
    fn ridge(&self) -> f32 {
        let [deep, out] = self.sides();
        self.half[0] - deep + out
    }

    /// How high the core's foot lies over the eaves' line.
    fn foot(&self) -> f32 {
        self.height(self.over * 0.8, self.reach.max(self.half[0])) - 0.10
    }

    /// Where its eaves' line lies on walls whose heads stand at `head`.
    pub fn eaves(&self, head: f32) -> f32 {
        head - self.foot() - 0.02
    }

    /// The whole roof on walls whose heads stand at `head`'s height: its
    /// eaves hang lower than that.
    pub fn on(&self, head: [f32; 3]) -> Generator {
        self.at([head[0], self.eaves(head[1]), head[2]])
    }

    /// The whole roof at `at`: a solid core and all that lies on it.
    pub fn at(&self, at: [f32; 3]) -> Generator {
        let [w, d] = self.half;
        let [deep, _] = self.sides();
        let [_, b, _] = self.curve();
        let far = self.reach.max(w);
        // A chord lies over a hanging curve by half of this at most, and the
        // core's foot is no lower for it: its head takes both halves.
        let sag = |from: f32, to: f32| b * (to - from).powi(2) / 2.0 + 0.08;
        let foot = self.over * 0.8;
        let (first, inset) = match self.ends {
            Ends::Gable | Ends::Lean => (self.run, 0.0),
            _ => (deep.max(foot + 0.1), 1.0),
        };
        let low = self.foot();
        let high = (self.height(first, far) - sag(foot, first)).max(low + 0.05);
        let sole = [w - foot, d - foot];
        let lean = [
            (inset * (first - foot) / sole[0]).min(0.99),
            ((first - foot) / sole[1]).min(0.99),
        ];
        let core = |size: [f32; 2], from: f32, to: f32, lean: [f32; 2]| {
            let whole = [2.0 * size[0], to - from, 2.0 * size[1]];
            firm(prim(
                cuboid_tapered_xz(whole, lean, self.frame.into()),
                [0.0, (from + to) / 2.0, 0.0],
                id_quat(),
            ))
        };
        let mut parts = Vec::new();
        let root = if self.ends == Ends::Lean {
            // A beam on the wall, and a board under the slope for the rest.
            let under = |s: f32| self.height(s, far) - 0.12;
            let sunk = sag(foot, self.run) - 0.08;
            parts.push(firm(bar(
                [0.0, under(foot) - sunk, -sole[1]],
                [0.0, under(self.run) - sunk, 0.0],
                [2.0 * sole[0], 0.05],
                self.frame,
            )));
            firm(slab(
                [2.0 * sole[0], 0.20, 0.12],
                [0.0, self.top() - 0.34, -0.06],
                self.frame,
            ))
        } else {
            core(sole, low, high, lean)
        };
        if let Ends::Gablet(deep, _) = self.ends {
            let top = self.top() - sag(deep, self.run);
            let foot = high - 0.04;
            let half = [w - deep - 0.06, (d - deep) - 0.05];
            parts.push(core(half, foot, top.max(foot + 0.1), [0.0, 0.99]));
        }
        let mut trim = vec![self.skin()];
        trim.extend(self.hips());
        trim.extend(self.main_ridge());
        trim.extend(self.gables());
        parts.extend(bind(trim));
        parts.extend(self.crests());
        let mut roof = nest(root, parts);
        roof.transform.translation = Fp3(plus(roof.transform.translation.0, at));
        roof
    }

    /// The slopes, the eaves' boards and the rafters under them.
    fn skin(&self) -> Generator {
        let n = |v: f32| {
            let text = format!("{v:.4}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text == "-0" { "0" } else { text }.to_string()
        };
        let [w, d] = self.half;
        let [a, b, q] = self.curve();
        let (run, lift, reach) = (self.run, self.lift, self.reach);
        let [deep, out] = self.sides();
        let [pitch, thick] = match self.skin {
            Skin::Tiles(pitch) => [pitch, 0.06],
            Skin::Bark => [0.45, 0.08],
            Skin::Straw | Skin::OldStraw => [0.62, 0.12],
        };
        let steps = (run / 0.95).ceil().clamp(2.0, 5.0);
        let felt = format!("pow(max(0,1-c/{}),2)", n(reach));
        let mut faces = vec![[w, d, 1.0, 0.0, 1.0]];
        if self.ends != Ends::Lean {
            faces.push([w, d, 0.0, 1.0, 1.0]);
        }
        if !self.plain() {
            let r = FRAC_1_SQRT_2;
            faces.extend([[d, w, r, r, 0.0], [d, w, r, -r, 0.0]]);
        }
        let calls: Vec<String> = faces
            .iter()
            .map(|&[w, d, c, s, f]| {
                let strips = (2.0 * w / pitch).round();
                let all = [w, d, strips, c, s, f].map(n);
                format!("1:F({})", all.join(","))
            })
            .collect();
        let whole = match self.ends {
            Ends::Hip => "f>2".to_string(),
            Ends::Gablet(..) => format!("f==1&&c>{}", n(deep - out)),
            Ends::Gable | Ends::Lean => "f==1".to_string(),
        };
        let short = if self.plain() { run } else { deep };
        let mut rules = vec![
            format!(
                "Lot-->Size({},1,1) Split(X){{{}}}",
                faces.len(),
                calls.join("|")
            ),
            "F(w,d,n,c,s,f)-->Translate(-split.i,0,0) Rotate(c,0,s,0) Size(3,1,1) \
             Split(X){1:T(w,d,n,f)|1:E(w,d)|1:J(w,d)}"
                .to_string(),
            "T(w,d,n,f)-->Size(n,1,1) Repeat(X,1){Ta(w,d,2*w/n,f)}".to_string(),
            "Ta(w,d,p,f)-->Translate(-split.i,0,0) \
             Tb((split.i+0.5)*p-w+0.003,w-abs((split.i+0.5)*p-w),d,p,f)"
                .to_string(),
            format!(
                "Tb(u,c,d,p,f)-->when({whole}):Tc(u,{felt},d,p,{})|else:Tc(u,{felt},d,p,min(c,{}))",
                n(run),
                n(short)
            ),
            {
                let step = n(run / steps);
                format!(
                    "Tc(u,j,d,p,m)-->Size(ceil(m/{step}),1,1) \
                     Repeat(X,1){{Td(u,j,d,p,m/ceil(m/{step}))}}"
                )
            },
            "Td(u,j,d,p,l)-->Translate(-split.i,0,0) Te(u,j,d,p,l*split.i,l)".to_string(),
            format!(
                "Te(u,j,d,p,a,l)-->Tf(u,{a}*a+{b}*a*a+j*({lift}-{q}*a),a-d,p,\
                 ((u>0)-(u<0))*{}*sqrt(j)*({lift}-{q}*a),{a}*l+{b}*l*(2*a+l)-j*{q}*l,l,rint(a/l))",
                n(2.0 / reach),
                a = n(a),
                b = n(b),
                q = n(q),
                lift = n(lift)
            ),
            "Tf(u,y,z,p,g,h,l,e)-->Translate(u,y,z) Rotate(sqrt(h*h+l*l)+l,-h,0,0) \
             Rotate(sqrt(1+g*g)+1,0,0,g) Tg(p*sqrt(1+g*g),sqrt(h*h+l*l),e)"
                .to_string(),
            format!(
                "Pan(p,l)-->Translate(-p/2,-{t},0) Size(p,{t},l) Mat(\"Skin\") I(\"Pan\")",
                t = n(thick)
            ),
        ];
        let mut coats: Vec<(&str, Coat)> = vec![("Frame", self.frame), ("Tips", self.tips)];
        let edges: Vec<(&str, [f32; 4])> = match self.skin {
            Skin::Tiles(_) => {
                const R: f32 = 0.055;
                let round: Vec<String> = (0..8)
                    .map(|i| (PI * (i as f32 + 0.5) / 4.0).sin_cos())
                    .map(|(s, c)| format!("({},{})", n(0.5 + 0.5 * c), n(0.5 + 0.5 * s)))
                    .collect();
                rules.extend([
                    "Tg(p,l,e)-->when(e<1):Size(3,1,1) Split(X){1:Pan(p,l)|1:Rib(p,l+0.05,0.05,0)|\
                     1:End(p)}|else:Size(2,1,1) Split(X){1:Pan(p,l)|1:Rib(p,l,0,e%2)}"
                        .to_string(),
                    format!(
                        "Rib(p,l,e,i)-->Translate(-1-p/2-{R}-0.002*i,-0.02,-0.0015-e) Size({},{},l+0.003) \
                         Mat(\"Rib\") I(\"Rib\")",
                        n(2.0 * R),
                        n(R * 1.35 + 0.02)
                    ),
                    format!(
                        "End(p)-->Translate(-2-p/2-{},{},-0.055) Size({r},{r},0) Polygon({}) \
                         Mat(\"End\") I(\"End\")",
                        n(R * 1.3),
                        n(-R * 0.75),
                        round.join(","),
                        r = n(R * 2.6)
                    ),
                ]);
                coats.extend([
                    ("Skin", Coat::Tile),
                    ("Rib", Coat::Rib),
                    ("End", Coat::TileEnd),
                    ("Edge", Coat::Mortar),
                ]);
                vec![
                    ("Edge", [-0.16, 0.11, 0.0, 0.24]),
                    ("Frame", [-0.27, 0.12, 0.09, 0.20]),
                ]
            }
            Skin::Bark => {
                rules.push("Tg(p,l,e)-->Pan(p,l)".to_string());
                coats.extend([("Skin", Coat::Cypress), ("Edge", Coat::CypressEdge)]);
                vec![
                    ("Skin", [-0.12, 0.13, -0.02, 0.30]),
                    ("Edge", [-0.26, 0.15, 0.03, 0.26]),
                    ("Tips", [-0.30, 0.05, 0.08, 0.20]),
                    ("Frame", [-0.38, 0.09, 0.12, 0.18]),
                ]
            }
            Skin::Straw | Skin::OldStraw => {
                rules.push("Tg(p,l,e)-->Pan(p,l)".to_string());
                let [skin, edge] = self.straw();
                coats.extend([("Skin", skin), ("Edge", edge), ("Seam", Coat::CypressEdge)]);
                vec![
                    ("Skin", [-0.14, 0.15, -0.03, 0.40]),
                    ("Edge", [-0.27, 0.14, 0.01, 0.355]),
                    ("Seam", [-0.31, 0.05, 0.05, 0.31]),
                    ("Edge", [-0.45, 0.15, 0.07, 0.285]),
                ]
            }
        };
        let chain = 14;
        let felt_at = |v: &str| format!("pow(max(0,1-(w-abs({v}))/{}),2)", n(reach));
        let layers: Vec<String> = edges
            .iter()
            .enumerate()
            .map(|(i, (coat, [y, h, z, t]))| {
                rules.push(format!(
                    "E{i}(l)-->Translate({},{},{}) Size(l,{},{}) Mat(\"{coat}\") I(\"Edge\")",
                    // Its ends stand a hair beside its neighbours'.
                    n(0.002 * i as f32 - i as f32),
                    n(*y),
                    n(*z),
                    n(*h),
                    n(*t)
                ));
                format!("1:E{i}(l)")
            })
            .collect();
        let hang = edges.iter().map(|(_, [y, ..])| -y).fold(0.0, f32::max);
        rules.extend([
            format!(
                "E(w,d)-->Translate(-1,0,0) Size({chain},1,1) Repeat(X,1){{Ea(w,d,2*w/{chain})}}"
            ),
            format!(
                "Ea(w,d,b)-->Translate(-split.i,0,0) Eb(split.i*b-w,b,d-0.003*(split.i%2),{},{})",
                felt_at("split.i*b-w"),
                felt_at("split.i*b+b-w")
            ),
            format!(
                "Eb(u,b,d,i,j)-->Ec(u,{l}*i,0.03-d,{l}*(j-i),b)",
                l = n(lift)
            ),
            // Where the eaves curve, a hanging board's lower edge would part
            // from its neighbour's.
            format!(
                "Ec(u,y,z,h,b)-->Translate(u,y,z) Rotate(sqrt(h*h+b*b)+b,0,0,h) \
                 Ed(sqrt(h*h+b*b)+(abs(h)>0.002)*{}*b)",
                n(2.2 * hang * lift / (reach * reach))
            ),
            format!(
                "Ed(l)-->Size({},1,1) Split(X){{{}}}",
                layers.len(),
                layers.join("|")
            ),
            format!(
                "J(w,d)-->Translate(-2,0,0) Size(rint(w/{r}),1,1) \
                 Repeat(X,1){{Ja(w,d,2*w/rint(w/{r}))}}",
                r = n(if matches!(self.skin, Skin::Tiles(_)) {
                    0.20
                } else {
                    0.26
                })
            ),
            "Ja(w,d,p)-->Translate(-split.i,0,0) \
             Jb((split.i+0.5)*p-w,w-abs((split.i+0.5)*p-w),d)"
                .to_string(),
            format!(
                "Jb(u,c,d)-->when(c>0.34):Jc(u,{felt},d,min(c,{}))|else:NIL",
                n(self.over + 0.1)
            ),
            format!(
                "Jc(u,j,d,m)-->Jd(u,j*{}-{},0.17-d,{a}*m+{b}*m*m-j*{}*m-0.02,m-0.16)",
                n(lift),
                n(hang + 0.015),
                n(q),
                a = n(a),
                b = n(b)
            ),
            "Jd(u,y,z,h,l)-->Translate(u,y,z) Rotate(sqrt(h*h+l*l)+l,-h,0,0) Je(sqrt(h*h+l*l))"
                .to_string(),
            "Je(l)-->Size(2,1,1) Split(X){1:Jr(l)|1:Jt}".to_string(),
            "Jr(l)-->Translate(-0.05,-0.1,0) Size(0.1,0.12,l) Mat(\"Frame\") I(\"Raft\")"
                .to_string(),
            "Jt-->Translate(-1.055,-0.105,-0.02) Size(0.11,0.13,0.04) Mat(\"Tips\") I(\"Tip\")"
                .to_string(),
        ]);
        motif(&rules.join("\n"), &coats, [2.0 * w, self.top(), 2.0 * d])
    }

    /// The ridge down one corner's line, on all four.
    fn hips(&self) -> Vec<Generator> {
        if self.plain() {
            return Vec::new();
        }
        let [w, d] = self.half;
        let [deep, out] = self.sides();
        let end = if out > 0.0 { deep - out + 0.05 } else { deep };
        let steps = (end / 0.7).ceil().max(3.0);
        // Along the corner's line: from its upper end out to the corner.
        let mut path: Vec<[f32; 3]> = (0..=steps as usize)
            .map(|k| end * (1.0 - k as f32 / steps))
            .map(|s| [0.0, self.height(s, s), -s * SQRT_2])
            .collect();
        let tip = path[path.len() - 1];
        path.push(plus(tip, [0.0, 0.05 + self.lift * 0.22, 0.24]));
        let mut one = Vec::new();
        match self.skin {
            Skin::Tiles(_) => {
                one.extend(course(&path, [0.24, 0.10], 0.02, Coat::Mortar));
                one.extend(course(&path, [0.19, 0.17], 0.09, Coat::Tile));
                one.extend(course(&path, [0.12, 0.08], 0.21, Coat::Rib));
                let last = path[path.len() - 1];
                one.extend(end_tile(plus(last, [0.0, 0.13, 0.02]), 0.34));
            }
            Skin::Bark => {
                one.extend(course(&path, [0.26, 0.12], 0.03, Coat::CypressPlain));
                one.extend(course(&path, [0.16, 0.08], 0.12, Coat::CypressEdge));
            }
            Skin::Straw | Skin::OldStraw => {}
        }
        let one = bind(one);
        let mut all = Vec::new();
        for (x, z, turn) in [
            (w, d, FRAC_PI_4),
            (w, -d, 3.0 * FRAC_PI_4),
            (-w, -d, 5.0 * FRAC_PI_4),
            (-w, d, 7.0 * FRAC_PI_4),
        ] {
            all.extend(carried(one.clone(), [x, 0.0, z], quat_y(turn), 1.0));
        }
        all
    }

    /// The main ridge, its ends lifted.
    fn main_ridge(&self) -> Vec<Generator> {
        let long = self.ridge();
        if long < 0.2 || self.crest == Crest::None {
            return Vec::new();
        }
        let up = 0.10 + 0.05 * long;
        let top = self.top();
        let path: Vec<[f32; 3]> = (0..=9)
            .map(|k| k as f32 / 4.5 - 1.0)
            .map(|t| [(long + 0.10) * t, top + up * t.abs().powi(3), 0.0])
            .collect();
        let layers = match self.skin {
            Skin::Tiles(_) => vec![
                ([0.40, 0.14], 0.0, Coat::Mortar),
                ([0.33, 0.12], 0.12, Coat::Tile),
                ([0.36, 0.035], 0.19, Coat::Mortar),
                ([0.31, 0.12], 0.26, Coat::Tile),
                ([0.36, 0.035], 0.33, Coat::Mortar),
                ([0.24, 0.12], 0.40, Coat::Rib),
            ],
            Skin::Bark => vec![
                ([0.62, 0.16], 0.02, Coat::CypressPlain),
                ([0.40, 0.20], 0.16, self.frame),
                ([0.52, 0.06], 0.28, Coat::CypressEdge),
            ],
            Skin::Straw | Skin::OldStraw => Vec::new(),
        };
        // The middle bar of each course, and one end that serves for both.
        let mut parts = Vec::new();
        let mut end = Vec::new();
        for (size, up, coat) in layers {
            let mut bars = course(&path[4..], size, up, coat).into_iter();
            parts.extend(bars.next());
            end.extend(bars);
        }
        let end = bind(end);
        for turn in [0.0, PI] {
            parts.extend(carried(end.clone(), [0.0; 3], quat_y(turn), 1.0));
        }
        if self.crest == Crest::Finials {
            let t = 0.5 + 0.5 * (self.run / 4.0).min(1.0);
            for e in [-1.0, 1.0] {
                let x = e * (long - 0.10);
                for (s, off) in [(-1.0, 0.0), (1.0, 0.10 * e)] {
                    let foot = [x + off, top - 0.42 * t, 0.80 * t * s];
                    let tip = [x + off, top + up + 1.45 * t, -0.58 * t * s];
                    parts.push(bar(foot, tip, [0.09, 0.19 * t], self.frame));
                    let end = plus(tip, [0.0, 0.05 * t, -0.02 * t * s]);
                    parts.push(bar(
                        plus(tip, [0.0, -0.12 * t, 0.05 * t * s]),
                        end,
                        [0.105, 0.21 * t],
                        Coat::Gold,
                    ));
                }
            }
            let count = (long / 0.8).round().max(1.0);
            for i in 0..=(2.0 * count) as usize {
                let share = 0.78 * (i as f32 / count - 1.0);
                let y = top + up * share.abs().powi(3) + 0.39;
                let x = share * long;
                let half = 0.46 * t;
                for (z, wide, coat) in [
                    (half, 0.19 * t, self.frame),
                    (half + 0.03, 0.15 * t, Coat::Gold),
                ] {
                    let hair = 0.001 * i as f32;
                    let mut log = bar([x, y + hair, -z], [x, y + hair, z], [wide, wide], coat);
                    // Turned on its edge a square log reads as a round one.
                    log.transform.rotation = quat_z(FRAC_PI_4);
                    parts.push(log);
                }
            }
        }
        if self.crest == Crest::Tile && matches!(self.skin, Skin::Tiles(_)) {
            for e in [-1.0, 1.0] {
                let at = [0.0, top + up + 0.20, 0.0];
                let tile = bind(end_tile(at, 0.62));
                let to = [e * (long + 0.14), 0.0, 0.0];
                parts.extend(carried(tile, to, quat_y(e * FRAC_PI_2), 1.0));
            }
        }
        parts
    }

    /// The gables at both ends: the wall with its lattice, the boards along
    /// the slopes, the pendant under their peak.
    fn gables(&self) -> Vec<Generator> {
        let [deep, out] = match self.ends {
            Ends::Hip => return Vec::new(),
            Ends::Gablet(deep, out) => [deep, out],
            Ends::Gable | Ends::Lean => [0.0, 0.0],
        };
        let [w, d] = self.half;
        let far = self.reach.max(w);
        let gable = self.plain();
        let from = if gable { 0.0 } else { deep - out + 0.02 };
        // One slope's boards, in the plane of the gable: from the peak down.
        let steps = ((self.run - from) / 0.6).ceil().max(3.0);
        let c = if gable { 0.0 } else { far };
        let sweep: Vec<[f32; 3]> = (0..=steps as usize)
            .map(|k| self.run - (self.run - from) * k as f32 / steps)
            .map(|s| [0.0, self.height(s, c), d - s])
            .collect();
        let tiles = matches!(self.skin, Skin::Tiles(_));
        let deep_board = if tiles { 0.30 } else { 0.34 };
        let mut one = course(
            &sweep,
            [0.10, deep_board],
            -0.07 - deep_board / 2.0,
            self.frame,
        );
        one.extend(course(&sweep, [0.14, 0.05], -0.09, self.tips));
        match self.skin {
            Skin::Tiles(_) => {
                one.extend(course(&sweep, [0.18, 0.13], 0.0, Coat::Mortar));
                one.extend(course(&sweep, [0.15, 0.11], 0.10, Coat::Rib));
                // A second ridge runs down beside the first.
                let inner: Vec<_> = sweep.iter().map(|p| plus(*p, [-0.42, 0.0, 0.0])).collect();
                let upper = &inner[..inner.len() - 1];
                one.extend(course(upper, [0.20, 0.12], 0.05, Coat::Mortar));
                one.extend(course(upper, [0.15, 0.14], 0.15, Coat::Tile));
            }
            Skin::Bark => {
                one.extend(course(&sweep, [0.34, 0.15], -0.01, Coat::CypressPlain));
            }
            Skin::Straw | Skin::OldStraw => {
                one.extend(course(&sweep, [0.40, 0.20], -0.04, self.straw()[1]));
            }
        }
        // The same slope seen from the other gable: the inner ridge lies on
        // the other hand.
        let other: Vec<Generator> = one
            .iter()
            .cloned()
            .map(|mut part| {
                part.transform.translation.0[0] *= -1.0;
                part
            })
            .collect();
        let (one, other) = (bind(one), bind(other));
        let edge = self.ridge();
        let mut all = Vec::new();
        for e in [-1.0, 1.0] {
            let [front, back] = if e > 0.0 {
                [&other, &one]
            } else {
                [&one, &other]
            };
            // Turned half round, a slope that looked back looks to the front.
            let half_turn = quat_y(PI);
            if self.ends != Ends::Lean {
                all.extend(carried(back.clone(), [e * edge, 0.0, 0.0], id_quat(), 1.0));
            }
            // A hair aside, or the two would share their sides at the peak.
            let at = [e * edge + 0.003, 0.0, 0.0];
            all.extend(carried(front.clone(), at, half_turn, 1.0));
        }
        if !gable {
            all.extend(self.gable_walls(w - deep, deep, out));
        }
        all
    }

    /// The wall under a gable at `x`, on both ends.
    fn gable_walls(&self, x: f32, deep: f32, out: f32) -> Vec<Generator> {
        let far = self.reach.max(self.half[0]);
        let foot = self.height(deep, far) - 0.10;
        let wide = self.half[1] - deep;
        let edge: Vec<[f32; 2]> = (0..=8)
            .map(|k| k as f32 / 4.0 - 1.0)
            .map(|t| [t * wide, self.height(self.run - t.abs() * wide, far) - foot])
            .collect();
        let mut outline = vec![[wide, 0.0], [-wide, 0.0]];
        outline.extend(edge);
        let high = self.top() - foot;
        let mut one = vec![sheet(&outline, self.tips)];
        // A lattice before it, its bars ending under the boards.
        let under = |z: f32| self.height(self.run - z.abs(), far) - foot - 0.22;
        let count = (wide / 0.30).floor() as i32;
        for i in -count..=count {
            let z = i as f32 * 0.30;
            let top = under(z);
            if top > 0.15 {
                one.push(bar(
                    [z, 0.0, -0.04],
                    [z, top, -0.04],
                    [0.055, 0.05],
                    self.frame,
                ));
            }
        }
        for k in 1..6 {
            let y = 0.28 * k as f32;
            // How far out the slope is still over this bar.
            let reach = (0..60)
                .map(|i| wide * (1.0 - i as f32 / 60.0))
                .find(|z| under(*z) > y);
            if let Some(z) = reach.filter(|z| *z > 0.2) {
                one.push(bar(
                    [-z, y, -0.032],
                    [z, y, -0.032],
                    [0.05, 0.05],
                    self.frame,
                ));
            }
        }
        // The pendant hangs from the boards' own peak.
        let peak = high - 0.30;
        one.extend(pendant([0.0, peak, -out - 0.078], 0.34));
        let one = bind(one);
        let mut all = Vec::new();
        for e in [-1.0, 1.0] {
            all.extend(carried(
                one.clone(),
                [e * x, foot, 0.0],
                quat_y(-e * FRAC_PI_2),
                1.0,
            ));
        }
        all
    }

    /// What stands on the ridge and is no box: tails, straw rolls, poles.
    fn crests(&self) -> Vec<Generator> {
        let long = self.ridge();
        let up = 0.10 + 0.05 * long;
        let mut parts = Vec::new();
        if let Crest::Tail(coat) = self.crest {
            for (e, turn) in [(-1.0, PI), (1.0, 0.0)] {
                let run = [
                    [0.0, 0.0, 0.15],
                    [0.10, 0.20, 0.20],
                    [0.17, 0.45, 0.17],
                    [0.10, 0.72, 0.115],
                    [-0.08, 0.92, 0.055],
                    [-0.24, 0.98, 0.012],
                ];
                let tail = blade(turn, &run, 0.95, [8, 4], coat.into());
                let foot = [e * (long - 0.12), self.top() + up + 0.32, 0.0];
                parts.extend(carried(vec![tail], foot, id_quat(), 1.0));
            }
        }
        if matches!(self.skin, Skin::Straw | Skin::OldStraw) {
            parts.extend(self.straw_rolls());
        }
        parts
    }

    /// Its straw and the cut edge of it.
    fn straw(&self) -> [Coat; 2] {
        if self.skin == Skin::OldStraw {
            [Coat::OldThatch, Coat::OldEdge]
        } else {
            [Coat::Thatch, Coat::ThatchEdge]
        }
    }

    /// Straw laid thick over the corners' lines and the ridge.
    fn straw_rolls(&self) -> Vec<Generator> {
        let [w, d] = self.half;
        let [deep, out] = self.sides();
        let [coat, edge] = self.straw();
        let mut parts = Vec::new();
        if !self.plain() {
            let end = deep - out + 0.05;
            for (e, f) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
                let line: Vec<[f32; 4]> = (0..=5)
                    .map(|k| end * k as f32 / 5.0 + 0.12)
                    .map(|s| [e * (w - s), self.height(s, s) - 0.10, f * (d - s), 0.24])
                    .collect();
                parts.push(limb(&line, [8, 2], coat));
            }
        }
        let long = self.ridge();
        let top = self.top();
        let line: Vec<[f32; 4]> = [-1.0, -0.6, 0.0, 0.6, 1.0]
            .map(|t: f32| {
                let y = top + 0.02 + 0.10 * t * t;
                [(long + 0.05) * t, y, 0.0, 0.29]
            })
            .to_vec();
        parts.push(limb(&line, [10, 3], edge));
        // Bamboo along both sides of it, tied down, and crossed poles.
        let mut bars = Vec::new();
        for z in [-0.36_f32, 0.36] {
            bars.push(bar(
                [-long, top - 0.08, z * 0.85],
                [long, top - 0.08, z * 0.85],
                [0.08, 0.08],
                Coat::OldBamboo,
            ));
        }
        if self.crest == Crest::Poles {
            let count = (long / 0.75).floor().max(1.0);
            for i in 0..=(2.0 * count) as usize {
                let x = long * 0.92 * (i as f32 / count - 1.0);
                let y = top + 0.10 * (x / long).powi(2);
                for (s, off) in [(-1.0, 0.0), (1.0, 0.09)] {
                    bars.push(bar(
                        [x + off, y - 0.45, s * 0.66],
                        [x + off, y + 0.86, -s * 0.30],
                        [0.085, 0.085],
                        Coat::SilverPlain,
                    ));
                }
            }
        }
        parts.extend(bind(bars));
        parts
    }
}

const SQRT_2: f32 = std::f32::consts::SQRT_2;

/// A grammar of its own as an ornament that [`bind`] can take: its rules
/// start at `Lot`, `coats` name its slots, and it fills `room`.
pub(super) fn motif(rules: &str, coats: &[(&str, Coat)], room: [f32; 3]) -> Generator {
    let kind = GeneratorKind::Shape {
        grammar_source: rules.to_string(),
        root_rule: "Lot".to_string(),
        footprint: Fp3(room.map(|side| (side.max(0.2) * 100.0).round() / 100.0)),
        seed: 1,
        materials: coats
            .iter()
            .map(|(slot, coat)| (slot.to_string(), SovereignMaterialSettings::from(*coat)))
            .collect(),
        round_meshes: Vec::new(),
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, [0.0; 3], id_quat())
}

/// A flat sheet cut to `outline`, points of the plane that looks to the
/// front. It is seen from both sides.
pub(super) fn sheet(outline: &[[f32; 2]], coat: Coat) -> Generator {
    let ends = |k: usize| {
        let all = outline.iter().map(|p| p[k]);
        all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
    };
    let [[x0, x1], [y0, y1]] = [ends(0), ends(1)];
    let points: Vec<String> = outline
        .iter()
        .map(|&[x, y]| {
            let [x, y] = [(x - x0) / (x1 - x0), (y - y0) / (y1 - y0)];
            format!("({},{})", number(x), number(y))
        })
        .collect();
    let rule = format!(
        "Lot-->Translate({},{},0) Size({},{},0) Polygon({}) Mat(\"A\") I(\"Sheet\")",
        number(x0),
        number(y0),
        number(x1 - x0),
        number(y1 - y0),
        points.join(",")
    );
    motif(&rule, &[("A", coat)], [x1 - x0, y1 - y0, 0.2])
}

/// The turn whose Z runs along `along` and whose Y stays upright.
fn level(along: Vec3) -> Fp4 {
    let z = along.normalize();
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Fp4(Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).to_array())
}

/// A bar from `a` to `b`, `wide` and `high`, its sides upright.
pub(in crate::items) fn bar(
    a: [f32; 3],
    b: [f32; 3],
    [wide, high]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let (a, b) = (Vec3::from(a), Vec3::from(b));
    let size = [wide, high, a.distance(b)];
    prim(
        cuboid_tapered_xz(size, [0.0; 2], coat.into()),
        ((a + b) / 2.0).to_array(),
        level(b - a),
    )
}

/// Bars from point to point of `path`, `up` over it: a ridge's course, a
/// curved board. Neighbours differ by a hair, for they lap.
pub(in crate::items) fn course(
    path: &[[f32; 3]],
    [wide, high]: [f32; 2],
    up: f32,
    coat: Coat,
) -> Vec<Generator> {
    path.windows(2)
        .enumerate()
        .map(|(i, ends)| {
            let [a, b] = [ends[0], ends[1]].map(Vec3::from);
            let along = (b - a).normalize();
            let lap = along * high * 0.18;
            let normal = Quat::from_array(level(along).0) * Vec3::Y * up;
            let less = 0.005 * (i % 2) as f32;
            bar(
                (a - lap + normal).to_array(),
                (b + lap + normal).to_array(),
                [wide - less, high - less],
                coat,
            )
        })
        .collect()
}

/// The tile that closes a ridge, `size` high, looking along +Z: a shield
/// with a round boss and two horns.
fn end_tile(at: [f32; 3], size: f32) -> Vec<Generator> {
    let s = size;
    let part = |x: f32, y: f32, z: f32, size: [f32; 3], coat: Coat| {
        let at = plus(at, [x * s, y * s, z * s]);
        prim(
            cuboid_tapered_xz(size.map(|v| v * s), [0.0; 2], coat.into()),
            at,
            id_quat(),
        )
    };
    let round: Vec<[f32; 2]> = (0..10)
        .map(|i| (TAU * i as f32 / 10.0).sin_cos())
        .map(|(b, a)| [a * 0.19 * s, b * 0.19 * s])
        .collect();
    let mut boss = sheet(&round, Coat::TileEnd);
    boss.transform.translation = Fp3(plus(at, [0.0, 0.02 * s, 0.125 * s]));
    vec![
        part(0.0, 0.0, 0.0, [0.74, 0.80, 0.22], Coat::Tile),
        part(0.0, 0.46, 0.0, [0.42, 0.18, 0.19], Coat::Tile),
        part(-0.30, -0.36, 0.0, [0.34, 0.18, 0.18], Coat::Rib),
        part(0.30, -0.36, 0.0, [0.34, 0.18, 0.17], Coat::Rib),
        bar(
            plus(at, [-0.20 * s, 0.44 * s, 0.0]),
            plus(at, [-0.42 * s, 0.76 * s, 0.04 * s]),
            [0.12 * s, 0.12 * s],
            Coat::Rib,
        ),
        bar(
            plus(at, [0.20 * s, 0.44 * s, 0.0]),
            plus(at, [0.42 * s, 0.76 * s, 0.04 * s]),
            [0.12 * s, 0.12 * s],
            Coat::Rib,
        ),
        boss,
    ]
}

/// The gilt pendant under a gable's peak, `size` high, looking along -Z.
pub(super) fn pendant(at: [f32; 3], size: f32) -> Vec<Generator> {
    let s = size;
    let leaf = [
        [0.0, 0.55],
        [0.30, 0.42],
        [0.62, 0.12],
        [0.52, -0.16],
        [0.26, -0.10],
        [0.22, -0.36],
        [0.0, -0.72],
        [-0.22, -0.36],
        [-0.26, -0.10],
        [-0.52, -0.16],
        [-0.62, 0.12],
        [-0.30, 0.42],
    ]
    .map(|[x, y]: [f32; 2]| [x * s, y * s]);
    let round: Vec<[f32; 2]> = (0..8)
        .map(|i| (TAU * i as f32 / 8.0).sin_cos())
        .map(|(b, a)| [a * 0.17 * s, b * 0.17 * s])
        .collect();
    [
        (sheet(&leaf, Coat::Gold), 0.0),
        (sheet(&round, Coat::Black), 0.02),
    ]
    .into_iter()
    .map(|(mut part, out)| {
        part.transform.translation = Fp3(plus(at, [0.0, 0.0, -out]));
        part
    })
    .collect()
}

/// The undulating gable over a front door: high and round in the middle,
/// hollow towards its ends. `half` is half its width, `deep` how far it
/// reaches back from its face, `rise` how much its middle stands over its
/// ends; its ends lie at `at`'s height, its face at `at`'s z.
pub(in crate::items) fn cusped_gable(
    at: [f32; 3],
    [half, deep, rise]: [f32; 3],
    frame: Coat,
) -> Vec<Generator> {
    let wave = |x: f32| {
        let t = (x / half).abs().min(1.0);
        // Round over the middle, hollow at the shoulders, up at the ends.
        rise * ((0.5 + 0.5 * (PI * (t / 0.86).min(1.0)).cos()) + 0.16 * (t - 0.72).max(0.0) / 0.28)
    };
    let line = |n: usize, out: f32| -> Vec<[f32; 3]> {
        (0..=n)
            .map(|k| half * out * (2.0 * k as f32 / n as f32 - 1.0))
            .map(|x| plus(at, [x, wave(x), 0.0]))
            .collect()
    };
    let path = line(14, 1.0);
    let back = |z: f32| {
        path.iter()
            .map(|p| plus(*p, [0.0, 0.0, z]))
            .collect::<Vec<_>>()
    };
    let mut parts = Vec::new();
    // Its tiles, its front boards, its rows of ribs with their ends.
    parts.extend(course(&back(deep / 2.0), [deep, 0.09], 0.05, Coat::Tile));
    parts.extend(course(&back(0.05), [0.14, 0.26], -0.13, frame));
    parts.extend(course(&back(0.05), [0.20, 0.05], -0.015, Coat::Gold));
    parts.extend(course(&back(0.22), [0.18, 0.07], -0.05, Coat::Mortar));
    let ribs = (2.0 * half / 0.34).round() as usize;
    for i in 0..=ribs {
        let x = half * (2.0 * i as f32 / ribs as f32 - 1.0) * 0.985;
        let p = plus(at, [x, wave(x) + 0.12, 0.0]);
        parts.push(bar(
            plus(p, [0.0, 0.0, -0.06]),
            plus(p, [0.0, 0.0, deep - 0.02]),
            [0.11, 0.09],
            Coat::Rib,
        ));
        let round: Vec<[f32; 2]> = (0..8)
            .map(|i| (TAU * (i as f32 + 0.5) / 8.0).sin_cos())
            .map(|(b, a)| [a * 0.072, b * 0.072])
            .collect();
        let mut end = sheet(&round, Coat::TileEnd);
        end.transform.translation = Fp3(plus(p, [0.0, 0.0, -0.07]));
        parts.push(end);
    }
    // The field under the wave, and the pendant.
    let mut field: Vec<[f32; 2]> = line(12, 0.9)
        .iter()
        .map(|p| [p[0] - at[0], p[1] - at[1] - 0.12])
        .collect();
    field.push([half * 0.9, -0.16]);
    field.push([-half * 0.9, -0.16]);
    let mut wall = sheet(&field, Coat::White);
    wall.transform.translation = Fp3(plus(at, [0.0, 0.0, 0.16]));
    parts.push(wall);
    parts.extend(pendant(
        plus(at, [0.0, rise - 0.34, -0.035]),
        0.30 + 0.06 * half,
    ));
    parts
}
