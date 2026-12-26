//! How a shape grammar is read: derived to its terminals ([`ShapeDef::derive`]),
//! and each of them meshed and placed ([`ShapeDef::bake`]), with no world and
//! nothing remembered.
//!
//! It is written once, here. The spawner (`world_builder::shape`) keeps, merges
//! and pays for what it draws; the checks, the measuring of an item and the
//! vehicles' own tests read the same terminals through
//! [`GeneratorKind::shape_def`], so what they judge is what the world draws
//! (#1503). [`crate::growing`] is the same for an L-system.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_symbios_shape::cache::{MeshCacheKey, ProfileKey};
use bevy_symbios_shape::{mesh::build_profiled_mesh_with, transform::scope_to_transform};
use symbios_shape::grammar::{Statement, parse_statement};
use symbios_shape::{
    FaceProfile, Interpreter, Quat as SQuat, Scope, ShapeModel, Terminal, Vec3 as SVec3,
};

use crate::pds::instances::shape_variant_key;
use crate::pds::{Fp3, GeneratorKind, GrammarParams, SovereignMaterialSettings};

/// The `GeneratorKind::Shape` payload, borrowed for the duration of one
/// build. Grouping it keeps the derivation entry points to a handful of
/// arguments now that the material map is a geometry input too (#939) -
/// these always travel together and always come from the same node.
#[derive(Clone, Copy)]
pub(crate) struct ShapeDef<'a> {
    pub(crate) grammar_source: &'a str,
    pub(crate) root_rule: &'a str,
    pub(crate) footprint: Fp3,
    pub(crate) seed: u64,
    /// The values a placement gives the grammar (#1643); `None` for none.
    pub(crate) params: Option<&'a GrammarParams>,
    pub(crate) materials: &'a HashMap<String, SovereignMaterialSettings>,
    pub(crate) round_meshes: &'a [String],
    pub(crate) solid_meshes: &'a [String],
}

impl GeneratorKind {
    /// This node's grammar, borrowed, when it is a [`GeneratorKind::Shape`].
    ///
    /// The one door to a grammar, the spawner's too, so whoever else reads
    /// one - the agent's z-fighting check (#1503), the measuring of an item -
    /// derives and meshes a node's terminals exactly as the world does rather
    /// than through a copy that could drift.
    pub(crate) fn shape_def(&self) -> Option<ShapeDef<'_>> {
        let GeneratorKind::Shape {
            grammar_source,
            root_rule,
            footprint,
            seed,
            materials,
            round_meshes,
            solid_meshes,
        } = self
        else {
            return None;
        };
        Some(ShapeDef {
            grammar_source,
            root_rule,
            footprint: *footprint,
            seed: *seed,
            params: None,
            materials,
            round_meshes,
            solid_meshes,
        })
    }
}

/// A grammar that gave the world nothing to draw (#829).
pub(crate) struct Underived {
    /// What the editor's grammar forge shows, line-numbered where the
    /// parser knows the line.
    pub(crate) message: String,
    /// Whether the spawner logs it. A fault in the grammar's text or in its
    /// derivation is logged; a grammar with no rules, or with rules that
    /// emit no terminal, is not, as it never was.
    pub(crate) logged: bool,
    /// Whether it drew nothing because it was stopped: more pieces than a
    /// derivation may hold, or than were asked for.
    pub(crate) too_many: bool,
}

impl Underived {
    fn fault(message: String) -> Self {
        Self {
            message,
            logged: true,
            too_many: false,
        }
    }

    fn quiet(message: &str) -> Self {
        Self {
            message: message.to_string(),
            logged: false,
            too_many: false,
        }
    }

    /// Why the grammar drew nothing, as the editor's grammar forge shows
    /// it, as the agent's `room set` answers it (#1507), as a street
    /// building's check reports it (#1598), and as an instance set's
    /// section says of a variant that draws nothing (#1644).
    pub(crate) fn message(&self) -> &str {
        &self.message
    }
}

impl<'a> ShapeDef<'a> {
    /// This grammar as a placement with `seed` of its own draws it (#1505):
    /// `seed` in place of the node's own when there is one - REPLACED, not
    /// mixed in, so a placement whose seed is the node's own draws exactly
    /// what an unseeded placement draws - and the node's own when there is
    /// none. `params`, when there are any, are the values the grammar reads
    /// over its own (#1643).
    pub(crate) fn variant(self, seed: Option<u64>, params: Option<&'a GrammarParams>) -> Self {
        Self {
            seed: seed.unwrap_or(self.seed),
            params: params.filter(|params| !params.is_empty()),
            ..self
        }
    }

    /// The key this variant's derivation is cached under: its seed, or its
    /// seed and values hashed together where it has values (#1643).
    pub(crate) fn key(&self) -> u64 {
        self.params
            .map_or(self.seed, |params| shape_variant_key(self.seed, params))
    }

    /// Parse the multi-line grammar source line by line, populate the
    /// interpreter and derive the model from the node's footprint with the
    /// node's seed. `Err` on a parse or derive failure or an empty model.
    ///
    /// Mirrors the line-based authoring convention used by sibling editors
    /// (`symbios-ground-lab`): one *statement* per line, blank lines and
    /// `// …` lines ignored. A line that does not parse aborts the whole
    /// derivation - partial rule tables produce confusing terminal layouts
    /// that look like silent bugs in the grammar.
    ///
    /// Since symbios-shape 0.3 a line may also be an `attr` / `const` /
    /// `style` declaration, so a room's grammar can expose its own knobs and
    /// prosperity registers rather than hard-coding every dimension.
    pub(crate) fn derive(&self) -> Result<ShapeModel, Underived> {
        self.derive_within(usize::MAX)
    }

    /// [`Self::derive`], stopped at more than `pieces` terminals, or at the
    /// interpreter's own cap where that is lower.
    pub(crate) fn derive_within(&self, pieces: usize) -> Result<ShapeModel, Underived> {
        let mut interpreter = Interpreter::new();
        interpreter.max_terminals = interpreter.max_terminals.min(pieces);
        interpreter.seed = self.seed;

        let mut rule_count: u32 = 0;
        for (i, raw) in self.grammar_source.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            match parse_statement(line) {
                Ok(statement) => {
                    // Only productions count toward "has rules" - a grammar of
                    // pure declarations derives nothing.
                    let is_rule = matches!(statement, Statement::Rule(_));
                    if let Err(e) = interpreter.add_statement(statement) {
                        return Err(Underived::fault(format!("line {}: {}", i + 1, e)));
                    }
                    if is_rule {
                        rule_count += 1;
                    }
                }
                Err(e) => return Err(Underived::fault(format!("line {}: {}", i + 1, e))),
            }
        }

        if rule_count == 0 {
            return Err(Underived::quiet("grammar has no rules"));
        }
        // A placement's values, over the grammar's own (#1643).
        for (name, value) in self.params.into_iter().flat_map(GrammarParams::attrs) {
            interpreter.set_attr(name, value);
        }
        if !interpreter.has_rule(self.root_rule) {
            return Err(Underived::fault(format!(
                "root rule `{}` not defined in grammar",
                self.root_rule
            )));
        }

        let root_scope = Scope::new(
            SVec3::ZERO,
            SQuat::IDENTITY,
            SVec3::new(
                self.footprint.0[0] as f64,
                self.footprint.0[1] as f64,
                self.footprint.0[2] as f64,
            ),
        );

        let model = interpreter
            .derive(root_scope, self.root_rule)
            .map_err(|e| Underived {
                too_many: matches!(e, symbios_shape::ShapeError::CapacityOverflow),
                ..Underived::fault(format!("derivation error: {}", e))
            })?;

        if model.terminals.is_empty() {
            return Err(Underived::quiet(
                "grammar produced no geometry (no terminal shapes)",
            ));
        }
        Ok(model)
    }

    /// How the world draws `terminal`, one of this grammar's derived
    /// terminals: its profile, extents and UV and roundness choices, which
    /// make its unit mesh, and the transform that places that mesh in the
    /// node's frame.
    pub(crate) fn bake<'t>(&self, terminal: &'t Terminal) -> TerminalBake<'t> {
        let size = Vec3::new(
            terminal.scope.size.x as f32,
            terminal.scope.size.y as f32,
            terminal.scope.size.z as f32,
        );
        // Alpha cards must span their face exactly once; every other surface
        // tiles in world space (#939). The shape mesher's `stretch_uvs` is
        // the grammar-side equivalent of `UvMapping::Fit` on a prim `Plane`,
        // and without it a `Window` card on a 4 m wall repeats four times
        // instead of glazing it. Derived from the material rather than
        // registered by name so it cannot drift from the texture's own
        // clamp-vs-repeat sampling.
        let stretch_uvs = terminal
            .material
            .as_ref()
            .and_then(|m| self.materials.get(&m.id))
            .is_some_and(|s| s.texture.is_card());
        // Turned terminals (columns, silos, spires) bake as elliptical
        // prisms; the grammar still derived them as boxes, so splits and
        // occlusion are unaffected. Keyed on the mesh id emitted by
        // `I("...")` - a colonnade's shafts and its flat entablature
        // usually share one stone material.
        let round_segments = if self.round_meshes.contains(&terminal.mesh_id) {
            round_segments(size)
        } else {
            0
        };
        TerminalBake {
            profile: &terminal.face_profile,
            transform: scope_to_transform(&terminal.scope),
            size,
            stretch_uvs,
            round_segments,
        }
    }
}

/// One derived terminal as the world draws it: a unit mesh, and the
/// transform that stretches and places it.
pub(crate) struct TerminalBake<'t> {
    pub(crate) profile: &'t FaceProfile,
    /// Where the terminal's unit mesh sits in its node's frame: the scope's
    /// centre, turn and extents. A negative extent keeps its sign and
    /// mirrors the mesh.
    pub(crate) transform: Transform,
    pub(crate) size: Vec3,
    pub(crate) stretch_uvs: bool,
    pub(crate) round_segments: u32,
}

impl<'t> TerminalBake<'t> {
    /// This terminal with no more than `sides` sides where it is turned.
    pub(crate) fn with_sides(&self, sides: u32) -> TerminalBake<'t> {
        TerminalBake {
            round_segments: self.round_segments.min(sides),
            ..*self
        }
    }

    /// The key the spawner shares this terminal's mesh under: two terminals
    /// with the same key draw one mesh.
    pub(crate) fn cache_key(&self) -> MeshCacheKey {
        MeshCacheKey {
            profile: ProfileKey::from_profile(self.profile),
            size_x_bits: self.size.x.to_bits(),
            size_y_bits: self.size.y.to_bits(),
            size_z_bits: self.size.z.to_bits(),
            stretch_uvs: self.stretch_uvs,
            round_segments: self.round_segments,
        }
    }

    /// The terminal's unit mesh, as the spawner uploads it.
    pub(crate) fn mesh(&self) -> Mesh {
        build_profiled_mesh_with(
            self.profile,
            self.size,
            self.stretch_uvs,
            self.round_segments,
        )
    }
}

/// What solid a terminal's unit mesh draws, for a reader that asks where a
/// craft is rather than how she looks (the vehicle guards' touch helper).
#[cfg(test)]
pub(crate) enum TerminalSolid {
    /// A box whose upper end is narrower by this share.
    Block(f32),
    /// A prism of so many sides, its first corner toward +X, whose upper end
    /// is narrower by this share.
    Turned(f32, u32),
    /// A sheet cut to these corners across and up its scope, `0..1`, in the
    /// plane at half its depth.
    Sheet(Vec<Vec2>),
}

#[cfg(test)]
impl TerminalBake<'_> {
    /// The solid [`Self::mesh`] draws, in the same unit frame.
    pub(crate) fn solid(&self) -> TerminalSolid {
        let taper = match self.profile {
            FaceProfile::Rectangle => 0.0,
            FaceProfile::Taper(t) => (*t as f32).clamp(0.0, 1.0),
            FaceProfile::Triangle { peak_offset } => {
                let peak = Vec2::new((*peak_offset as f32).clamp(0.0, 1.0), 1.0);
                return TerminalSolid::Sheet(vec![Vec2::ZERO, Vec2::X, peak]);
            }
            FaceProfile::Trapezoid {
                top_width,
                offset_x,
            } => {
                let wide = (*top_width as f32).clamp(0.0, 1.0);
                let from = (*offset_x as f32).clamp(0.0, 1.0 - wide);
                let top = [Vec2::new(from + wide, 1.0), Vec2::new(from, 1.0)];
                return TerminalSolid::Sheet(vec![Vec2::ZERO, Vec2::X, top[0], top[1]]);
            }
            FaceProfile::Polygon(points) => {
                let points = points.iter().map(|p| Vec2::new(p.x as f32, p.y as f32));
                return TerminalSolid::Sheet(points.collect());
            }
        };
        if self.round_segments >= 3 {
            TerminalSolid::Turned(taper, self.round_segments)
        } else {
            TerminalSolid::Block(taper)
        }
    }
}

#[cfg(test)]
impl ShapeDef<'_> {
    /// Every triangle this grammar draws, in its node's frame.
    pub(crate) fn triangles(&self) -> Vec<[Vec3; 3]> {
        let model = self
            .derive()
            .unwrap_or_else(|e| panic!("a grammar that draws nothing: {}", e.message()));
        let mut out = Vec::new();
        for terminal in &model.terminals {
            let bake = self.bake(terminal);
            let mesh = bake.mesh();
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("a terminal's mesh has positions");
            };
            let at: Vec<Vec3> = at
                .iter()
                .map(|p| bake.transform.transform_point(Vec3::from_array(*p)))
                .collect();
            let corners: Vec<usize> = mesh.indices().expect("indexed").iter().collect();
            out.extend(corners.chunks(3).map(|c| [at[c[0]], at[c[1]], at[c[2]]]));
        }
        out
    }
}

/// The most sides a round terminal is drawn with, matching the upstream
/// plugin's default: fine enough that a silo reads as turned at walking
/// distance without multiplying the vertex count of a dense colonnade.
pub(crate) const ROUND_SEGMENTS: u32 = 24;

/// The fewest: under this a tube reads as a bar.
pub(crate) const ROUND_SEGMENTS_MIN: u32 = 8;

/// How far a round terminal's flat sides may lie inside the ellipse they
/// stand for (m), before it is given more of them.
pub(crate) const ROUND_SLACK_M: f64 = 0.015;

/// How many sides a round terminal of `size` is drawn with (#972): the
/// fewest that keep every side within [`ROUND_SLACK_M`] of its ellipse, so
/// that a tooth does not cost what a silo does. Always a multiple of four,
/// so the prism still reaches all four sides of its scope, which is what a
/// grammar seats its neighbours on.
pub(crate) fn round_segments(size: Vec3) -> u32 {
    let (a, b) = (f64::from(size.x.abs()) / 2.0, f64::from(size.z.abs()) / 2.0);
    // The side whose middle is seen at `mid` from the centre, of `n` alike:
    // its distance from the ellipse. The furthest is one at an end of the
    // longer axis.
    let slack = |n: u32| {
        let half = std::f64::consts::PI / f64::from(n);
        let (long, short) = (a.max(b), a.min(b));
        let run = (long * half.sin()).hypot(short * half.cos());
        if run > 0.0 {
            (1.0 - half.cos()) * long * short / run
        } else {
            0.0
        }
    };
    (ROUND_SEGMENTS_MIN..ROUND_SEGMENTS)
        .step_by(4)
        .find(|&n| slack(n) <= ROUND_SLACK_M)
        .unwrap_or(ROUND_SEGMENTS)
}
