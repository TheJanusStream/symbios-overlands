//! The World Editor's course and hunt checks (#1990, Group 30 slice D): a
//! pure function of the room record that says what is missing or wrong
//! for the selected zone's course, or the selected collectible's hunt.
//!
//! The check reads the record as the runtime will run it: the pieces placed
//! by `Absolute` placements, met in the compile's own order, as
//! [`PlayRoster`] meets them, each standing where the compile stands it
//! (the placement's pose, its ground where it snaps, then each node's pose
//! down the tree). Every finding is a [`Finding`] of one of two
//! [`Severity`]s:
//!
//! - **Problems** stop the course from running as written, or the world
//!   from being saved: no start, no finish, a course past the per-world cap
//!   ([`MAX_COURSES_PER_WORLD`]), a piece holding a field or a value this
//!   build does not know (which stops the save, #1111, and makes the piece
//!   do nothing - but an unknown look alone only draws no frame or ring), a piece
//!   with no course or hunt name. The panel says "Ready to run." only
//!   without one.
//! - **Warnings** name what runs but likely not as the author means: a gap
//!   in the gate order (a run goes on to the next gate) or a repeat (a
//!   fork: a run passes whichever it reaches first), a ground zone too thin
//!   to be entered on foot ([`THIN_ZONE_M`]), a course with no gates whose
//!   start and finish overlap (a time of about 0 s), a piece that is not
//!   placed on its own, a collectible past the per-world cap
//!   ([`MAX_COLLECTIBLES_PER_WORLD`]), a hunt of one piece (found, not
//!   timed).
//!
//! Not checked: a piece under a node that never builds (a refused grammar,
//! a failed shape, a room past its entity budget) still takes its course's
//! or its token's place in the roster (`play::roster`); that is known only
//! once the world is built, and this check reads the record alone.
//!
//! [`renumber_gates`] is the check's one helper that writes: it closes the
//! gaps and repeats in a course's gate orders, keeping their current order.
//!
//! A piece stands as the compile stands it: an absolute placement's scale
//! sizes only its footprint for the snap (the executor anchors it at scale
//! 1), so a zone's volume is never scaled by its placement (#1990 critic
//! L1).

use std::fmt;

use bevy::math::{Affine3A, Vec3};
use bevy::prelude::Transform;

use crate::pds::limits::{MAX_COLLECTIBLES_PER_WORLD, MAX_COURSES_PER_WORLD, MAX_GATE_ORDER};
use crate::pds::{
    CollectibleParams, CollectibleToken, Generator, GeneratorKind, Placement, RoomRecord, ZoneLook,
    ZoneParams, ZoneRole, ZoneShape, ZoneVehicles,
};

use super::PlayRoster;
use super::geometry::ZoneVolume;

/// Below this height (m) a zone standing on the ground is never entered by
/// a body on the ground: a zone is entered by the body's centre, about a
/// metre up for a walker (slice B critic L5). The sanitiser allows 0.25 m.
pub const THIN_ZONE_M: f32 = 1.2;

/// How many pieces a finding names before it counts the rest.
const NAMED: usize = 4;

/// How much a [`Finding`] matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// The course does not run as written, or the world cannot be saved.
    Problem,
    /// It runs, but likely not as meant.
    Warning,
}

/// One thing the check found, in a sentence for the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub severity: Severity,
    pub text: String,
}

impl Finding {
    fn problem(text: impl Into<String>) -> Self {
        Self {
            severity: Severity::Problem,
            text: text.into(),
        }
    }

    fn warning(text: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            text: text.into(),
        }
    }
}

/// Where a piece is in the record: its item (the root generator's name)
/// and its node's path from that root, `[]` for the root.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PieceAt {
    pub item: String,
    pub path: Vec<usize>,
}

impl PieceAt {
    pub fn new(item: impl Into<String>, path: Vec<usize>) -> Self {
        Self {
            item: item.into(),
            path,
        }
    }
}

impl fmt::Display for PieceAt {
    /// `` `gate3` `` for a root, `` `arch` /0/1 `` for a part, as the
    /// editor's tree names a part by its path.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`", self.item)?;
        if !self.path.is_empty() {
            let path: Vec<String> = self.path.iter().map(usize::to_string).collect();
            write!(f, " /{}", path.join("/"))?;
        }
        Ok(())
    }
}

/// A course as its running zones make it up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CourseSummary {
    /// Running starts.
    pub starts: usize,
    /// The distinct gate orders that run, ascending.
    pub gates: Vec<u32>,
    /// Running finishes.
    pub finishes: usize,
}

impl CourseSummary {
    /// "1 start, 3 gates, 1 finish".
    pub fn line(&self) -> String {
        let count =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        format!(
            "{}, {}, {}",
            count(self.starts, "start", "starts"),
            count(self.gates.len(), "gate", "gates"),
            count(self.finishes, "finish", "finishes")
        )
    }
}

/// What the check says about the selected piece and its course or hunt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayReport {
    /// The course or hunt, empty when the piece has none.
    pub name: String,
    /// A one-line count of the course or hunt as it runs, when it has a
    /// name: "1 start, 3 gates, 1 finish", "12 pieces".
    pub summary: Option<String>,
    /// What is missing or wrong, problems first.
    pub findings: Vec<Finding>,
}

impl PlayReport {
    /// Whether nothing at all was found.
    pub fn is_clear(&self) -> bool {
        self.findings.is_empty()
    }

    /// Whether no problem was found: the course runs as written (or the
    /// hunt), whatever the warnings say. When the panel says it is ready.
    pub fn is_ready(&self) -> bool {
        !self
            .findings
            .iter()
            .any(|finding| finding.severity == Severity::Problem)
    }

    fn sort(&mut self) {
        // Stable: problems first, each kind in the order it was found.
        self.findings
            .sort_by_key(|finding| finding.severity == Severity::Warning);
    }
}

/// One play piece as a placement stands it in the world.
struct Placed<'a> {
    at: PieceAt,
    kind: &'a GeneratorKind,
    /// The node's world transform, as the compile composes it.
    world: Affine3A,
    /// Whether this build runs it ([`PlayRoster::is_active`]).
    runs: bool,
}

/// Every play piece the record's `Absolute` placements stand, in the order
/// the compile meets them, each where it stands. `ground` is the world's
/// heightmap, for a placement that snaps to it.
fn placed_pieces<'a>(
    record: &'a RoomRecord,
    roster: &PlayRoster,
    ground: Option<&bevy_symbios_ground::HeightMap>,
) -> Vec<Placed<'a>> {
    let mut placed = Vec::new();
    for (index, placement) in record.placements.iter().enumerate() {
        let Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            ..
        } = placement
        else {
            continue;
        };
        let Some(root) = record.generators.get(generator_ref) else {
            continue;
        };
        // The anchor as the compile stands it: an absolute placement's Y is
        // a lift above its ground where it snaps (the executor's rule), and
        // with no ground built yet it stands at 0. Its scale sizes only the
        // footprint (the executor anchors at scale 1, critic L1).
        let mut anchor = Transform::from(transform).with_scale(Vec3::ONE);
        if *snap_to_terrain {
            anchor.translation.y = match ground {
                Some(hm) => {
                    crate::world_builder::snapped_ground_y(
                        hm,
                        anchor.translation.x,
                        anchor.translation.z,
                        crate::world_builder::snap_footprint_radius(placement),
                    ) + anchor.translation.y
                }
                None => 0.0,
            };
        }
        let mut path = Vec::new();
        walk_placed(
            &mut placed,
            roster,
            index,
            generator_ref,
            root,
            anchor.compute_affine(),
            &mut path,
        );
    }
    placed
}

fn walk_placed<'a>(
    out: &mut Vec<Placed<'a>>,
    roster: &PlayRoster,
    index: usize,
    item: &str,
    node: &'a Generator,
    parent: Affine3A,
    path: &mut Vec<usize>,
) {
    if !super::roster::spawns(&node.kind, path.is_empty()) {
        return;
    }
    let world = parent * Transform::from(&node.transform).compute_affine();
    if matches!(
        node.kind,
        GeneratorKind::Zone(_) | GeneratorKind::Collectible(_)
    ) {
        out.push(Placed {
            at: PieceAt::new(item, path.clone()),
            kind: &node.kind,
            world,
            runs: roster.is_active(index, path),
        });
    }
    for (i, child) in node.children.iter().enumerate() {
        path.push(i);
        walk_placed(out, roster, index, item, child, world, path);
        path.pop();
    }
}

/// Every play piece in the record's items, placed or not, by where it is.
fn every_piece(record: &RoomRecord) -> Vec<(PieceAt, &GeneratorKind)> {
    fn walk<'a>(
        out: &mut Vec<(PieceAt, &'a GeneratorKind)>,
        item: &str,
        node: &'a Generator,
        path: &mut Vec<usize>,
    ) {
        if matches!(
            node.kind,
            GeneratorKind::Zone(_) | GeneratorKind::Collectible(_)
        ) {
            out.push((PieceAt::new(item, path.clone()), &node.kind));
        }
        for (i, child) in node.children.iter().enumerate() {
            path.push(i);
            walk(out, item, child, path);
            path.pop();
        }
    }
    let mut names: Vec<&String> = record.generators.keys().collect();
    names.sort_unstable();
    let mut out = Vec::new();
    for name in names {
        let mut path = Vec::new();
        walk(&mut out, name, &record.generators[name], &mut path);
    }
    out
}

/// The node at `at`, if the record has it.
fn node_at<'a>(record: &'a RoomRecord, at: &PieceAt) -> Option<&'a Generator> {
    let mut node = record.generators.get(&at.item)?;
    for &i in &at.path {
        node = node.children.get(i)?;
    }
    Some(node)
}

/// Every course name the world's zones carry, placed or not, sorted: what
/// the zone panel's course picker offers.
pub fn course_names(record: &RoomRecord) -> Vec<String> {
    let mut names: Vec<String> = every_piece(record)
        .into_iter()
        .filter_map(|(_, kind)| match kind {
            GeneratorKind::Zone(params) if !params.course.is_empty() => Some(params.course.clone()),
            _ => None,
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Every hunt name the world's collectibles carry, placed or not, sorted:
/// what the collectible panel's hunt picker offers.
pub fn hunt_names(record: &RoomRecord) -> Vec<String> {
    let mut names: Vec<String> = every_piece(record)
        .into_iter()
        .filter_map(|(_, kind)| match kind {
            GeneratorKind::Collectible(params) if !params.hunt.is_empty() => {
                Some(params.hunt.clone())
            }
            _ => None,
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// `items` joined for a sentence, at most [`NAMED`] of them and the rest
/// counted: "`a`, `b` and 3 more".
fn named_list<T: fmt::Display>(items: &[T]) -> String {
    let shown: Vec<String> = items.iter().take(NAMED).map(T::to_string).collect();
    let rest = items.len().saturating_sub(NAMED);
    match (shown.len(), rest) {
        (0, _) => String::new(),
        (1, 0) => shown[0].clone(),
        (_, 0) => {
            let (last, first) = shown.split_last().expect("two or more");
            format!("{} and {last}", first.join(", "))
        }
        _ => format!("{} and {rest} more", shown.join(", ")),
    }
}

/// The unknown fields and values a zone holds, in the sentence that names
/// them, or `None` when it holds none.
fn zone_unknowns(params: &ZoneParams) -> Option<String> {
    let mut parts = Vec::new();
    if !params.unknown.is_empty() {
        let names: Vec<String> = params
            .unknown
            .names()
            .iter()
            .map(|name| format!("`{name}`"))
            .collect();
        let fields = if names.len() == 1 { "field" } else { "fields" };
        parts.push(format!("the {fields} {}", named_list(&names)));
    }
    for (unknown, what) in [
        (params.shape == ZoneShape::Unknown, "shape"),
        (params.role == ZoneRole::Unknown, "role"),
        (params.vehicles == ZoneVehicles::Unknown, "bodies"),
        (params.look == ZoneLook::Unknown, "look"),
    ] {
        if unknown {
            parts.push(format!("a {what} value"));
        }
    }
    (!parts.is_empty()).then(|| named_list(&parts))
}

/// [`zone_unknowns`] for a collectible.
fn collectible_unknowns(params: &CollectibleParams) -> Option<String> {
    let mut parts = Vec::new();
    if !params.unknown.is_empty() {
        let names: Vec<String> = params
            .unknown
            .names()
            .iter()
            .map(|name| format!("`{name}`"))
            .collect();
        let fields = if names.len() == 1 { "field" } else { "fields" };
        parts.push(format!("the {fields} {}", named_list(&names)));
    }
    if params.token == CollectibleToken::Unknown {
        parts.push("a token value".to_owned());
    }
    (!parts.is_empty()).then(|| named_list(&parts))
}

/// The sentence for a piece holding what this build does not know. `inert`
/// when it makes the piece do nothing; an unknown look alone leaves a zone
/// running with no frame drawn (`ZoneParams::is_inert`, critic L3).
fn unknown_finding(subject: &str, what: &str, inert: bool) -> Finding {
    let effect = if inert {
        "it does nothing here"
    } else {
        "it runs, but draws no frame or ring here"
    };
    Finding::problem(format!(
        "{subject} holds {what} this build does not know (misspelt, or written by a newer \
         version of Overlands): {effect}, and the world cannot be saved until they are \
         removed or replaced - in the Raw JSON tab, or by picking a value above."
    ))
}

/// What the selected piece's own placement says: placed on its own, only
/// copied, or not placed at all. `None` when it stands by an `Absolute`
/// placement.
fn placement_finding(
    record: &RoomRecord,
    placed: &[Placed<'_>],
    at: &PieceAt,
    noun: &str,
) -> Option<Finding> {
    if placed.iter().any(|piece| piece.at == *at) {
        return None;
    }
    let mut copies = false;
    let mut own = false;
    for placement in &record.placements {
        if placement.generator_ref() != Some(at.item.as_str()) {
            continue;
        }
        match placement {
            Placement::Absolute { .. } => own = true,
            _ => copies = true,
        }
    }
    Some(Finding::warning(if own {
        format!(
            "This {noun} hangs under a part the world never builds (water at the root, a \
             road network, a kind this build does not know), so it does nothing."
        )
    } else if copies {
        format!(
            "Only scattered, gridded or instanced copies of this item stand in the world, and \
             a copy runs nothing: give the {noun} a placement of its own."
        )
    } else {
        format!("This item is not placed in the world yet, so the {noun} does nothing.")
    }))
}

/// The check for the zone at `at`: its own fields, its placement, and its
/// course as the world's running zones make it up. `ground` is the world's
/// heightmap, where it has been built, for the placements that snap to it.
pub fn check_zone(
    record: &RoomRecord,
    at: &PieceAt,
    ground: Option<&bevy_symbios_ground::HeightMap>,
) -> PlayReport {
    let Some(GeneratorKind::Zone(params)) = node_at(record, at).map(|node| &node.kind) else {
        return PlayReport::default();
    };
    let roster = PlayRoster::of(record);
    let placed = placed_pieces(record, &roster, ground);
    let mut report = PlayReport {
        name: params.course.clone(),
        ..Default::default()
    };
    if let Some(what) = zone_unknowns(params) {
        report
            .findings
            .push(unknown_finding("This zone", &what, params.is_inert()));
    }
    if params.course.is_empty() {
        report.findings.push(Finding::problem(
            "No course: name one above. A zone without a course does nothing.",
        ));
        report.sort();
        return report;
    }
    if let Some(finding) = placement_finding(record, &placed, at, "zone") {
        report.findings.push(finding);
    }
    let course = params.course.as_str();
    // Past the cap only where the zone stands and none of its copies runs:
    // an unplaced zone's course is in no roster, whatever the cap (critic
    // M1). The whole course is then out, so it is a problem.
    let mine = placed.iter().filter(|piece| piece.at == *at);
    if !params.is_inert() && mine.clone().count() > 0 && !mine.clone().any(|piece| piece.runs) {
        report.findings.push(Finding::problem(format!(
            "This world already runs {MAX_COURSES_PER_WORLD} courses, met before this one in \
             the order its placements are listed: \"{course}\" does nothing. Rename it to one \
             of them, or remove another course."
        )));
    }
    course_findings(record, &placed, Some(at), course, &mut report);
    report.sort();
    report
}

/// The check for the course `course` as a whole, with no zone selected
/// (#2012, the agent's `play check`): the findings the World Editor shows a
/// zone of it, its own aside - every piece of the course is named alike -
/// and the per-world cap said of the course itself. `ground` as
/// [`check_zone`] takes it.
pub fn check_course(
    record: &RoomRecord,
    course: &str,
    ground: Option<&bevy_symbios_ground::HeightMap>,
) -> PlayReport {
    let roster = PlayRoster::of(record);
    let placed = placed_pieces(record, &roster, ground);
    let mut report = PlayReport {
        name: course.to_owned(),
        ..Default::default()
    };
    if course.is_empty() {
        return report;
    }
    let ours = || {
        placed.iter().filter(|piece| {
            matches!(piece.kind, GeneratorKind::Zone(p) if p.course == course && !p.is_inert())
        })
    };
    if ours().next().is_some() && !ours().any(|piece| piece.runs) {
        report.findings.push(Finding::problem(format!(
            "This world already runs {MAX_COURSES_PER_WORLD} courses, met before this one in \
             the order its placements are listed: \"{course}\" does nothing. Rename it to one \
             of them, or remove another course."
        )));
    }
    course_findings(record, &placed, None, course, &mut report);
    report.sort();
    report
}

/// The course-wide findings for `course`, and its summary.
fn course_findings(
    record: &RoomRecord,
    placed: &[Placed<'_>],
    selected: Option<&PieceAt>,
    course: &str,
    report: &mut PlayReport,
) {
    let zones: Vec<(&Placed<'_>, &ZoneParams)> = placed
        .iter()
        .filter_map(|piece| match piece.kind {
            GeneratorKind::Zone(params) if piece.runs && params.course == course => {
                Some((piece, params))
            }
            _ => None,
        })
        .collect();
    let starts: Vec<_> = zones
        .iter()
        .filter(|(_, p)| p.role == ZoneRole::Start)
        .collect();
    let finishes: Vec<_> = zones
        .iter()
        .filter(|(_, p)| p.role == ZoneRole::Finish)
        .collect();
    let mut gate_orders: Vec<(u32, &PieceAt)> = zones
        .iter()
        .filter(|(_, p)| p.role == ZoneRole::Gate)
        .map(|(piece, p)| (p.order, &piece.at))
        .collect();
    gate_orders.sort_by_key(|(order, _)| *order);
    let mut distinct: Vec<u32> = gate_orders.iter().map(|(order, _)| *order).collect();
    distinct.dedup();
    report.summary = Some(
        CourseSummary {
            starts: starts.len(),
            gates: distinct.clone(),
            finishes: finishes.len(),
        }
        .line(),
    );

    // The selected zone's role while it runs nothing, which the course's
    // counts above leave out: "no start" would read wrong on a start.
    let idle_role = selected.and_then(|selected| match &node_at(record, selected)?.kind {
        GeneratorKind::Zone(params)
            if !placed
                .iter()
                .any(|piece| piece.at == *selected && piece.runs) =>
        {
            Some(params.role)
        }
        _ => None,
    });
    for (missing, role, name, label) in [
        (starts.is_empty(), ZoneRole::Start, "start", "Start"),
        (finishes.is_empty(), ZoneRole::Finish, "finish", "Finish"),
    ] {
        if !missing {
            continue;
        }
        report
            .findings
            .push(Finding::problem(if idle_role == Some(role) {
                format!(
                    "No {name} runs: this zone is the {name}, but it does nothing yet (see below)."
                )
            } else {
                format!("No {name}: give a zone of \"{course}\" the role {label}.")
            }));
    }
    // Gaps: every order below the highest that no gate has.
    let highest = distinct.last().copied().unwrap_or(0);
    let missing: Vec<u32> = (1..highest).filter(|o| !distinct.contains(o)).collect();
    for range in ranges(&missing) {
        let text = match range {
            (a, b) if a == b => format!(
                "No gate {a}: the gate order skips it, and a run goes on to the next gate. If a \
                 gate is missing, add it; if not, Renumber the gates to close the gap."
            ),
            (a, b) => format!(
                "No gates {a} to {b}: the gate order skips them, and a run goes on to the next \
                 gate. If gates are missing, add them; if not, Renumber the gates to close the \
                 gap."
            ),
        };
        report.findings.push(Finding::warning(text));
    }
    // Repeats: an order more than one running zone carries.
    for &order in &distinct {
        let holders: Vec<&PieceAt> = gate_orders
            .iter()
            .filter(|(o, _)| *o == order)
            .map(|(_, at)| *at)
            .collect();
        if holders.len() < 2 {
            continue;
        }
        let one_node = holders.iter().all(|at| *at == holders[0]);
        report.findings.push(Finding::warning(if one_node {
            format!(
                "Gate {order} is one zone placed {} times: a run passes it at whichever copy it \
                 reaches first. Copy the item to give each its own order.",
                holders.len()
            )
        } else {
            format!(
                "Gate {order} is used {} times, a fork: a run passes whichever it reaches \
                 first. If that is not meant, Renumber the gates to give each its own place.",
                holders.len()
            )
        }));
    }
    // Pieces of the course this build cannot run, beyond the selected one
    // (its own finding is above).
    let mut unknown: Vec<&PieceAt> = Vec::new();
    let mut unknown_look: Vec<&PieceAt> = Vec::new();
    let mut unplaced: Vec<&PieceAt> = Vec::new();
    let all = every_piece(record);
    for (at, kind) in &all {
        let GeneratorKind::Zone(params) = kind else {
            continue;
        };
        if params.course != course || Some(at) == selected {
            continue;
        }
        if zone_unknowns(params).is_some() {
            if params.is_inert() {
                unknown.push(at);
            } else {
                unknown_look.push(at);
            }
        } else if !placed.iter().any(|piece| piece.at == *at) {
            unplaced.push(at);
        }
    }
    if !unknown.is_empty() {
        report.findings.push(Finding::problem(format!(
            "{} of this course {} a field or a value this build does not know: {} nothing \
             here, and the world cannot be saved until it is fixed.",
            zone_count(unknown.len()),
            if unknown.len() == 1 { "holds" } else { "hold" },
            if unknown.len() == 1 {
                format!("{} does", named_list(&unknown))
            } else {
                format!("{} do", named_list(&unknown))
            },
        )));
    }
    if !unknown_look.is_empty() {
        report.findings.push(Finding::problem(format!(
            "{} of this course {} a look value this build does not know: {} no frame or ring \
             here, and the world cannot be saved until it is fixed.",
            zone_count(unknown_look.len()),
            if unknown_look.len() == 1 {
                "holds"
            } else {
                "hold"
            },
            if unknown_look.len() == 1 {
                format!("{} runs but draws", named_list(&unknown_look))
            } else {
                format!("{} run but draw", named_list(&unknown_look))
            },
        )));
    }
    if !unplaced.is_empty() {
        report.findings.push(Finding::warning(format!(
            "{} of this course {} not placed on {} own, so {} nothing: {}.",
            zone_count(unplaced.len()),
            if unplaced.len() == 1 { "is" } else { "are" },
            if unplaced.len() == 1 { "its" } else { "their" },
            if unplaced.len() == 1 {
                "it does"
            } else {
                "they do"
            },
            named_list(&unplaced)
        )));
    }

    // Thin zones on the ground, unless only flying bodies run the course.
    let only_air =
        !starts.is_empty() && starts.iter().all(|(_, p)| p.vehicles == ZoneVehicles::Air);
    if !only_air {
        let thin: Vec<String> = zones
            .iter()
            .filter_map(|(piece, p)| {
                let height = world_height(&piece.world, p);
                (height < THIN_ZONE_M).then(|| format!("{} ({height:.2} m)", piece.at))
            })
            .collect();
        if !thin.is_empty() {
            report.findings.push(Finding::warning(format!(
                "Too thin to walk or drive into: {}. A body enters a zone with its centre, \
                 about 1 m up for a walker, so a zone on the ground under {THIN_ZONE_M} m tall \
                 is never entered. Make it taller, unless only flying bodies pass it.",
                named_list(&thin)
            )));
        }
    }
    // No gates, and a start overlapping a finish: a run starts and ends in
    // one step (slice B critic L6).
    if distinct.is_empty()
        && starts.iter().any(|(start, sp)| {
            finishes
                .iter()
                .any(|(finish, fp)| volumes_overlap(start.world, sp, finish.world, fp))
        })
    {
        report.findings.push(Finding::warning(
            "The start and the finish overlap, and the course has no gates, so a run ends almost \
             as soon as it begins: entering the start begins a run and the finish ends it at \
             once - or, where the two are one volume, a step out and back in counts as a lap. \
             Move them apart, or add a gate between them.",
        ));
    }
}

/// "1 zone", "3 zones".
fn zone_count(n: usize) -> String {
    format!("{n} zone{}", if n == 1 { "" } else { "s" })
}

/// Runs of consecutive numbers in ascending `numbers`, as `(first, last)`.
fn ranges(numbers: &[u32]) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for &n in numbers {
        match out.last_mut() {
            Some((_, last)) if *last + 1 == n => *last = n,
            _ => out.push((n, n)),
        }
    }
    out
}

/// A zone's volume, as the runtime builds it from its params.
fn volume_of(params: &ZoneParams) -> ZoneVolume {
    ZoneVolume {
        shape: params.shape,
        size: Vec3::from_array(params.size.0),
    }
}

/// How tall a zone stands in the world (m): its height along its node's
/// up, through every scale above it.
fn world_height(world: &Affine3A, params: &ZoneParams) -> f32 {
    world.matrix3.mul_vec3(Vec3::Y).length() * params.size.0[1]
}

/// The eight corners of a zone's volume in the world (a cylinder by its
/// bounding box), and its three edge directions.
fn corners_and_edges(world: Affine3A, params: &ZoneParams) -> ([Vec3; 8], [Vec3; 3]) {
    let volume = volume_of(params);
    let half = volume.size * 0.5;
    let centre = volume.centre_local();
    let mut corners = [Vec3::ZERO; 8];
    for (i, corner) in corners.iter_mut().enumerate() {
        let sign = Vec3::new(
            if i & 1 == 0 { -1.0 } else { 1.0 },
            if i & 2 == 0 { -1.0 } else { 1.0 },
            if i & 4 == 0 { -1.0 } else { 1.0 },
        );
        *corner = world.transform_point3(centre + half * sign);
    }
    let edges = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| world.matrix3.mul_vec3(axis));
    (corners, edges)
}

/// Whether two zones' volumes touch or overlap in the world: the
/// separating-axis test on the two (possibly sheared) boxes, a cylinder
/// taken as its bounding box - so two cylinders whose boxes overlap at a
/// corner count as overlapping, which errs towards a warning.
fn volumes_overlap(a_world: Affine3A, a: &ZoneParams, b_world: Affine3A, b: &ZoneParams) -> bool {
    let (a_corners, a_edges) = corners_and_edges(a_world, a);
    let (b_corners, b_edges) = corners_and_edges(b_world, b);
    let normals = |e: &[Vec3; 3]| [e[1].cross(e[2]), e[2].cross(e[0]), e[0].cross(e[1])];
    let mut axes: Vec<Vec3> = Vec::with_capacity(15);
    axes.extend(normals(&a_edges));
    axes.extend(normals(&b_edges));
    for ea in a_edges {
        for eb in b_edges {
            axes.push(ea.cross(eb));
        }
    }
    let span = |corners: &[Vec3; 8], axis: Vec3| {
        corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| {
            let d = c.dot(axis);
            (lo.min(d), hi.max(d))
        })
    };
    !axes
        .into_iter()
        .filter(|axis| axis.length_squared() > 1e-10)
        .any(|axis| {
            let (a_lo, a_hi) = span(&a_corners, axis);
            let (b_lo, b_hi) = span(&b_corners, axis);
            a_hi < b_lo || b_hi < a_lo
        })
}

/// The check for the collectible at `at`: its own fields, its placement,
/// the per-world cap, and its hunt as the world's running pieces make it
/// up.
pub fn check_collectible(record: &RoomRecord, at: &PieceAt) -> PlayReport {
    let Some(GeneratorKind::Collectible(params)) = node_at(record, at).map(|node| &node.kind)
    else {
        return PlayReport::default();
    };
    let roster = PlayRoster::of(record);
    let placed = placed_pieces(record, &roster, None);
    let mut report = PlayReport {
        name: params.hunt.clone(),
        ..Default::default()
    };
    if let Some(what) = collectible_unknowns(params) {
        report
            .findings
            .push(unknown_finding("This piece", &what, params.is_inert()));
    }
    if params.hunt.is_empty() {
        report.findings.push(Finding::problem(
            "No hunt: name one above. A piece without a hunt does nothing.",
        ));
        report.sort();
        return report;
    }
    if let Some(finding) = placement_finding(record, &placed, at, "piece") {
        report.findings.push(finding);
    }
    let hunt = params.hunt.as_str();
    let mine = placed.iter().filter(|piece| piece.at == *at);
    if !params.is_inert() && mine.clone().count() > 0 && !mine.clone().any(|piece| piece.runs) {
        report.findings.push(Finding::warning(format!(
            "This world already runs {MAX_COLLECTIBLES_PER_WORLD} collectibles, met before this \
             one in the order its placements are listed: this piece does nothing."
        )));
    }
    let running = placed
        .iter()
        .filter(|piece| {
            piece.runs && matches!(piece.kind, GeneratorKind::Collectible(p) if p.hunt == hunt)
        })
        .count();
    report.summary = Some(format!(
        "{running} piece{} in the world",
        if running == 1 { "" } else { "s" }
    ));
    if running == 1 {
        report.findings.push(Finding::warning(
            "A hunt of one piece is found, not timed: add more pieces to give it a best time.",
        ));
    }
    let unknown: Vec<PieceAt> = every_piece(record)
        .into_iter()
        .filter(|(other, kind)| {
            other != at
                && matches!(kind, GeneratorKind::Collectible(p)
                    if p.hunt == hunt && collectible_unknowns(p).is_some())
        })
        .map(|(other, _)| other)
        .collect();
    if !unknown.is_empty() {
        report.findings.push(Finding::problem(format!(
            "{} of this hunt {} a field or a value this build does not know: {} nothing here, \
             and the world cannot be saved until it is fixed.",
            if unknown.len() == 1 {
                "1 piece".to_owned()
            } else {
                format!("{} pieces", unknown.len())
            },
            if unknown.len() == 1 { "holds" } else { "hold" },
            if unknown.len() == 1 {
                format!("{} does", named_list(&unknown))
            } else {
                format!("{} do", named_list(&unknown))
            },
        )));
    }
    report.sort();
    report
}

/// The check for the hunt `hunt` as a whole, with no piece selected
/// (#2012, the agent's `play check`): what the World Editor shows a piece
/// of it, its own aside - every piece is named alike - with the pieces past
/// the per-world cap counted, the pieces not placed on their own named, and
/// a hunt of which no piece runs a problem: it cannot be played.
pub fn check_hunt(record: &RoomRecord, hunt: &str) -> PlayReport {
    let roster = PlayRoster::of(record);
    let placed = placed_pieces(record, &roster, None);
    let mut report = PlayReport {
        name: hunt.to_owned(),
        ..Default::default()
    };
    if hunt.is_empty() {
        return report;
    }
    let ours = || {
        placed
            .iter()
            .filter(|piece| matches!(piece.kind, GeneratorKind::Collectible(p) if p.hunt == hunt))
    };
    let running = ours().filter(|piece| piece.runs).count();
    let past_cap = ours()
        .filter(|piece| {
            !piece.runs && matches!(piece.kind, GeneratorKind::Collectible(p) if !p.is_inert())
        })
        .count();
    report.summary = Some(format!(
        "{running} piece{} in the world",
        if running == 1 { "" } else { "s" }
    ));
    if running == 0 {
        report.findings.push(Finding::problem(
            "No piece of this hunt runs in the world, so there is nothing to find.",
        ));
    } else if running == 1 {
        report.findings.push(Finding::warning(
            "A hunt of one piece is found, not timed: add more pieces to give it a best time.",
        ));
    }
    if past_cap > 0 {
        report.findings.push(Finding::warning(format!(
            "This world already runs {MAX_COLLECTIBLES_PER_WORLD} collectibles, met before {} \
             of this hunt in the order its placements are listed: {} nothing.",
            if past_cap == 1 {
                "1 piece".to_owned()
            } else {
                format!("{past_cap} pieces")
            },
            if past_cap == 1 { "it does" } else { "they do" },
        )));
    }
    let mut unknown: Vec<PieceAt> = Vec::new();
    let mut unplaced: Vec<PieceAt> = Vec::new();
    for (at, kind) in every_piece(record) {
        let GeneratorKind::Collectible(params) = kind else {
            continue;
        };
        if params.hunt != hunt {
            continue;
        }
        if collectible_unknowns(params).is_some() {
            unknown.push(at);
        } else if !placed.iter().any(|piece| piece.at == at) {
            unplaced.push(at);
        }
    }
    if !unknown.is_empty() {
        report.findings.push(Finding::problem(format!(
            "{} of this hunt {} a field or a value this build does not know: {} nothing here, \
             and the world cannot be saved until it is fixed.",
            if unknown.len() == 1 {
                "1 piece".to_owned()
            } else {
                format!("{} pieces", unknown.len())
            },
            if unknown.len() == 1 { "holds" } else { "hold" },
            if unknown.len() == 1 {
                format!("{} does", named_list(&unknown))
            } else {
                format!("{} do", named_list(&unknown))
            },
        )));
    }
    if !unplaced.is_empty() {
        report.findings.push(Finding::warning(format!(
            "{} of this hunt {} not placed on {} own, so {} nothing: {}.",
            if unplaced.len() == 1 {
                "1 piece".to_owned()
            } else {
                format!("{} pieces", unplaced.len())
            },
            if unplaced.len() == 1 { "is" } else { "are" },
            if unplaced.len() == 1 { "its" } else { "their" },
            if unplaced.len() == 1 {
                "it does"
            } else {
                "they do"
            },
            named_list(&unplaced)
        )));
    }
    report.sort();
    report
}

/// Whether `generator`'s tree holds a course gate: a zone of the role Gate
/// at its root or anywhere under it (#1991). Such a tree is never shared
/// between placements by a drop or by the agent's `place`, because a gate's
/// order is its generator's (see [`renumber_gates`]).
pub fn holds_a_course_gate(generator: &Generator) -> bool {
    matches!(&generator.kind, GeneratorKind::Zone(zone) if zone.role == ZoneRole::Gate)
        || generator.children.iter().any(holds_a_course_gate)
}

/// Number the gates of `course` 1, 2, 3 and on in their current order,
/// closing the gaps and giving each repeat a place of its own: the zone
/// panel's renumber helper. Whether anything changed.
///
/// The gates renumbered are the zones of `course` with the role Gate that
/// an `Absolute` placement stands and that this build can read (a zone
/// holding what it does not know is left alone), each once however often it
/// is placed. Their current order is their gate order, then the order the
/// compile meets them in (placements in record order, each tree depth
/// first). A zone not placed on its own runs nothing and keeps its order.
/// Past [`MAX_GATE_ORDER`] gates the rest share the last order.
///
/// Two placements of ONE gate generator are one gate at one order, so this
/// cannot set them apart: that is why a drop of a gate piece and the
/// agent's `place` of one each copy in a generator of its own
/// ([`holds_a_course_gate`], #1991).
pub fn renumber_gates(record: &mut RoomRecord, course: &str) -> bool {
    if course.is_empty() {
        return false;
    }
    let roster = PlayRoster::of(record);
    let mut gates: Vec<(u32, usize, PieceAt)> = Vec::new();
    for (met, piece) in placed_pieces(record, &roster, None).into_iter().enumerate() {
        let GeneratorKind::Zone(params) = piece.kind else {
            continue;
        };
        if params.course != course
            || params.role != ZoneRole::Gate
            || params.is_inert()
            || gates.iter().any(|(_, _, at)| *at == piece.at)
        {
            continue;
        }
        gates.push((params.order, met, piece.at));
    }
    gates.sort_by_key(|(order, met, _)| (*order, *met));
    let mut changed = false;
    for (place, (_, _, at)) in gates.into_iter().enumerate() {
        let order = (place as u32 + 1).min(MAX_GATE_ORDER);
        let Some(mut node) = record.generators.get_mut(&at.item) else {
            continue;
        };
        for &i in &at.path {
            match node.children.get_mut(i) {
                Some(child) => node = child,
                None => break,
            }
        }
        if let GeneratorKind::Zone(params) = &mut node.kind
            && params.order != order
        {
            params.order = order;
            changed = true;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp3, Fp4, TransformData};
    use crate::play::roster::tests::{absolute, record, scatter, token};

    fn zone(course: &str, role: ZoneRole, order: u32) -> Generator {
        Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            course: course.to_owned(),
            role,
            order,
            ..Default::default()
        }))
    }

    /// An absolute placement of `item` at `x` along X, not snapped.
    fn at_x(item: &str, x: f32) -> Placement {
        let mut placement = absolute(item);
        if let Placement::Absolute { transform, .. } = &mut placement {
            transform.translation = Fp3([x, 0.0, 0.0]);
        }
        placement
    }

    fn texts(report: &PlayReport, severity: Severity) -> Vec<&str> {
        report
            .findings
            .iter()
            .filter(|f| f.severity == severity)
            .map(|f| f.text.as_str())
            .collect()
    }

    /// A course of a start, gates 1 and 2 and a finish, each its own item
    /// placed 20 m apart.
    fn good_course() -> RoomRecord {
        record(
            vec![
                ("start", zone("loop", ZoneRole::Start, 1)),
                ("g1", zone("loop", ZoneRole::Gate, 1)),
                ("g2", zone("loop", ZoneRole::Gate, 2)),
                ("finish", zone("loop", ZoneRole::Finish, 1)),
            ],
            vec![
                at_x("start", 0.0),
                at_x("g1", 20.0),
                at_x("g2", 40.0),
                at_x("finish", 60.0),
            ],
        )
    }

    #[test]
    fn a_whole_course_is_clear() {
        let report = check_zone(&good_course(), &PieceAt::new("g1", vec![]), None);
        assert!(report.is_clear(), "{report:#?}");
        assert_eq!(report.name, "loop");
        assert_eq!(
            report.summary.as_deref(),
            Some("1 start, 2 gates, 1 finish")
        );
    }

    #[test]
    fn a_course_without_a_start_or_a_finish_says_so() {
        let mut record = good_course();
        record
            .placements
            .retain(|p| !matches!(p.generator_ref(), Some("start") | Some("finish")));
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        let problems = texts(&report, Severity::Problem);
        assert!(
            problems.iter().any(|t| t.starts_with("No start")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|t| t.starts_with("No finish")),
            "{problems:?}"
        );
        // And the two unplaced zones are named as not placed.
        let warnings = texts(&report, Severity::Warning);
        assert!(
            warnings
                .iter()
                .any(|t| t.starts_with("2 zones of this course are not placed")
                    && t.contains("`finish`")
                    && t.contains("`start`")),
            "{warnings:?}"
        );
    }

    /// A gap and a repeat run (a run goes on to the next gate; a repeat is a
    /// fork), so they are warnings, and the course is still ready (critic
    /// L2).
    #[test]
    fn a_gap_and_a_repeat_in_the_gate_order_are_warnings() {
        let mut record = good_course();
        // Gates 1, 2, 2 (a second item) and 5: a repeat of 2, no 3 or 4.
        record
            .generators
            .insert("g2b".into(), zone("loop", ZoneRole::Gate, 2));
        record
            .generators
            .insert("g5".into(), zone("loop", ZoneRole::Gate, 5));
        record.placements.push(at_x("g2b", 45.0));
        record.placements.push(at_x("g5", 50.0));
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        let warnings = texts(&report, Severity::Warning);
        assert!(
            warnings.contains(
                &"No gates 3 to 4: the gate order skips them, and a run goes on to the next \
                  gate. If gates are missing, add them; if not, Renumber the gates to close the \
                  gap."
            ),
            "{warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|t| t.starts_with("Gate 2 is used 2 times, a fork")),
            "{warnings:?}"
        );
        assert!(report.is_ready() && !report.is_clear(), "{report:#?}");
        assert_eq!(
            report.summary.as_deref(),
            Some("1 start, 3 gates, 1 finish")
        );
    }

    /// One item placed twice is a repeat the renumber cannot split: the
    /// finding says so.
    #[test]
    fn one_gate_placed_twice_is_named_as_one_zone() {
        let mut record = good_course();
        record.placements.push(at_x("g1", 25.0));
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("Gate 1 is one zone placed 2 times")),
            "{report:#?}"
        );
    }

    #[test]
    fn a_missing_first_gate_is_a_gap() {
        let mut record = good_course();
        if let GeneratorKind::Zone(p) = &mut record.generators.get_mut("g1").unwrap().kind {
            p.order = 3;
        }
        // Gates 2 and 3: no 1.
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        assert!(
            texts(&report, Severity::Warning).contains(
                &"No gate 1: the gate order skips it, and a run goes on to the next gate. If a \
                  gate is missing, add it; if not, Renumber the gates to close the gap."
            ),
            "{report:#?}"
        );
    }

    #[test]
    fn a_zone_without_a_course_is_told_to_name_one() {
        let record = record(
            vec![("z", zone("", ZoneRole::Gate, 1))],
            vec![absolute("z")],
        );
        let report = check_zone(&record, &PieceAt::new("z", vec![]), None);
        assert_eq!(report.summary, None);
        assert_eq!(
            texts(&report, Severity::Problem),
            vec!["No course: name one above. A zone without a course does nothing."]
        );
    }

    /// Slice A critic: a piece with fields this build does not know names
    /// them; so does a course's other zone.
    #[test]
    fn unknown_fields_are_named() {
        let mut record = good_course();
        let odd: ZoneParams = serde_json::from_value(serde_json::json!({
            "course": "loop", "role": "finish", "laps": 3, "corse": "x"
        }))
        .expect("an odd zone reads");
        assert!(!odd.unknown.is_empty());
        record.generators.get_mut("finish").unwrap().kind = GeneratorKind::Zone(odd);
        let own = check_zone(&record, &PieceAt::new("finish", vec![]), None);
        assert!(
            texts(&own, Severity::Problem).iter().any(|t| t.starts_with(
                "This zone holds the fields `corse` and `laps` this build does not know"
            )),
            "{own:#?}"
        );
        let other = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        let problems = texts(&other, Severity::Problem);
        assert!(
            problems.iter().any(|t| t.starts_with(
                "1 zone of this course holds a field or a value this build does not know: \
                 `finish` does nothing"
            )),
            "{problems:?}"
        );
        // It no longer runs, so the course has no finish either.
        assert!(
            problems.iter().any(|t| t.starts_with("No finish")),
            "{problems:?}"
        );
    }

    #[test]
    fn an_unknown_role_is_named() {
        let mut record = good_course();
        if let GeneratorKind::Zone(p) = &mut record.generators.get_mut("g2").unwrap().kind {
            p.role = ZoneRole::Unknown;
        }
        let report = check_zone(&record, &PieceAt::new("g2", vec![]), None);
        assert!(
            texts(&report, Severity::Problem)
                .iter()
                .any(|t| t.starts_with("This zone holds a role value this build does not know")),
            "{report:#?}"
        );
    }

    /// Slice B critic L5: a zone under about 1.2 m tall on a course a
    /// walker may run is named, with its height through its scale; an air
    /// course's is not.
    #[test]
    fn a_thin_zone_is_named_unless_only_flying_bodies_run() {
        let mut record = good_course();
        if let GeneratorKind::Zone(p) = &mut record.generators.get_mut("g2").unwrap().kind {
            p.size = Fp3([6.0, 2.0, 2.0]);
        }
        // Flattened to 0.5 of its 2 m by its node's scale: 1 m tall.
        record.generators.get_mut("g2").unwrap().transform.scale = Fp3([1.0, 0.5, 1.0]);
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        let warnings = texts(&report, Severity::Warning);
        assert!(
            warnings
                .iter()
                .any(|t| t.starts_with("Too thin to walk or drive into: `g2` (1.00 m)")),
            "{warnings:?}"
        );
        if let GeneratorKind::Zone(p) = &mut record.generators.get_mut("start").unwrap().kind {
            p.vehicles = ZoneVehicles::Air;
        }
        let air = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        assert!(air.is_clear(), "{air:#?}");
    }

    /// Slice B critic L6: with no gates, a start overlapping its finish
    /// is warned about; set apart, it is not.
    #[test]
    fn a_start_on_its_finish_without_gates_is_warned() {
        let mut record = record(
            vec![
                ("start", zone("dash", ZoneRole::Start, 1)),
                ("finish", zone("dash", ZoneRole::Finish, 1)),
            ],
            vec![at_x("start", 0.0), at_x("finish", 3.0)],
        );
        let report = check_zone(&record, &PieceAt::new("start", vec![]), None);
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("The start and the finish overlap")),
            "{report:#?}"
        );
        // 6 m wide each, 7 m apart: clear.
        if let Placement::Absolute { transform, .. } = &mut record.placements[1] {
            transform.translation = Fp3([7.0, 0.0, 0.0]);
        }
        let apart = check_zone(&record, &PieceAt::new("start", vec![]), None);
        assert!(apart.is_clear(), "{apart:#?}");
        // Turned a quarter about Y, the 2 m deep finish no longer reaches.
        if let Placement::Absolute { transform, .. } = &mut record.placements[1] {
            let q = bevy::math::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
            transform.translation = Fp3([4.5, 0.0, 0.0]);
            transform.rotation = Fp4(q.to_array());
        }
        let turned = check_zone(&record, &PieceAt::new("start", vec![]), None);
        assert!(turned.is_clear(), "{turned:#?}");
    }

    /// The overlap test reads volumes standing on their origins: one stood
    /// on top of another touches it, one lifted clear does not.
    #[test]
    fn volumes_overlap_where_they_stand() {
        let p = ZoneParams::default(); // 6 x 4 x 2, standing on its origin.
        let at =
            |x: f32, y: f32| Transform::from_translation(Vec3::new(x, y, 0.0)).compute_affine();
        assert!(
            volumes_overlap(at(0.0, 0.0), &p, at(0.0, 4.0), &p),
            "stacked: touching"
        );
        assert!(
            !volumes_overlap(at(0.0, 0.0), &p, at(0.0, 4.1), &p),
            "lifted clear"
        );
        assert!(
            !volumes_overlap(at(0.0, 0.0), &p, at(6.1, 0.0), &p),
            "side by side"
        );
    }

    #[test]
    fn a_scattered_zone_is_told_it_runs_nothing() {
        let mut record = good_course();
        record.placements[1] = scatter("g1");
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("Only scattered, gridded or instanced copies")),
            "{report:#?}"
        );
        let mut unplaced = good_course();
        unplaced.placements.remove(1);
        let report = check_zone(&unplaced, &PieceAt::new("g1", vec![]), None);
        assert!(
            texts(&report, Severity::Warning)
                .contains(&"This item is not placed in the world yet, so the zone does nothing."),
            "{report:#?}"
        );
    }

    /// The ninth course met is told it does nothing.
    #[test]
    fn the_ninth_course_is_told_it_does_nothing() {
        let names: Vec<String> = (0..9).map(|i| format!("c{i}")).collect();
        let generators: Vec<(&str, Generator)> = names
            .iter()
            .map(|n| (n.as_str(), zone(n, ZoneRole::Start, 1)))
            .collect();
        let placements = names.iter().map(|n| absolute(n)).collect();
        let record = record(generators, placements);
        let report = check_zone(&record, &PieceAt::new("c8", vec![]), None);
        assert!(
            texts(&report, Severity::Problem)
                .iter()
                .any(|t| t.starts_with("This world already runs 8 courses")),
            "{report:#?}"
        );
        let first = check_zone(&record, &PieceAt::new("c0", vec![]), None);
        assert!(
            !first
                .findings
                .iter()
                .any(|f| f.text.contains("already runs")),
            "{first:#?}"
        );
    }

    /// A zone not placed on its own is in no roster, and is not told its
    /// course is past the cap (critic M1): only that it is not placed. As a
    /// start that runs nothing, it is told so rather than "no start".
    #[test]
    fn an_unplaced_zone_is_not_past_the_cap() {
        let unplaced = record(vec![("solo", zone("solo", ZoneRole::Start, 1))], vec![]);
        let scattered = record(
            vec![("solo", zone("solo", ZoneRole::Start, 1))],
            vec![scatter("solo")],
        );
        for record in [unplaced, scattered] {
            let report = check_zone(&record, &PieceAt::new("solo", vec![]), None);
            assert!(
                !report
                    .findings
                    .iter()
                    .any(|f| f.text.contains("already runs")),
                "{report:#?}"
            );
            let problems = texts(&report, Severity::Problem);
            assert!(
                problems.contains(
                    &"No start runs: this zone is the start, but it does nothing yet (see below)."
                ),
                "{problems:?}"
            );
            assert!(
                problems.contains(&"No finish: give a zone of \"solo\" the role Finish."),
                "{problems:?}"
            );
        }
    }

    /// A placement's scale sizes only its footprint: the zone stands at
    /// scale 1, as the compile stands it (critic L1), so a 1 m zone placed
    /// at scale 2 is still too thin.
    #[test]
    fn a_placements_scale_does_not_size_the_zone() {
        let mut thin = zone("loop", ZoneRole::Start, 1);
        if let GeneratorKind::Zone(p) = &mut thin.kind {
            p.size = Fp3([6.0, 1.0, 2.0]);
        }
        let mut placement = at_x("start", 0.0);
        if let Placement::Absolute { transform, .. } = &mut placement {
            transform.scale = Fp3([2.0, 2.0, 2.0]);
        }
        let record = record(
            vec![
                ("start", thin),
                ("finish", zone("loop", ZoneRole::Finish, 1)),
            ],
            vec![placement, at_x("finish", 60.0)],
        );
        let report = check_zone(&record, &PieceAt::new("start", vec![]), None);
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("Too thin to walk or drive into: `start` (1.00 m)")),
            "{report:#?}"
        );
    }

    /// An unknown look alone leaves a zone running, so the check says it
    /// draws no frame rather than that it does nothing (critic L3); the save
    /// is still refused, so it stays a problem.
    #[test]
    fn an_unknown_look_alone_runs_without_a_frame() {
        let mut odd = good_course();
        if let GeneratorKind::Zone(p) = &mut odd.generators.get_mut("g2").unwrap().kind {
            p.look = ZoneLook::Unknown;
        }
        let own = check_zone(&odd, &PieceAt::new("g2", vec![]), None);
        assert!(
            texts(&own, Severity::Problem)
                .iter()
                .any(|t| t.contains("a look value this build does not know")
                    && t.contains("it runs, but draws no frame or ring here")),
            "{own:#?}"
        );
        assert_eq!(own.summary.as_deref(), Some("1 start, 2 gates, 1 finish"));
        let other = check_zone(&odd, &PieceAt::new("g1", vec![]), None);
        assert!(
            texts(&other, Severity::Problem).contains(
                &"1 zone of this course holds a look value this build does not know: `g2` runs \
                  but draws no frame or ring here, and the world cannot be saved until it is \
                  fixed."
            ),
            "{other:#?}"
        );
    }

    /// A nested zone is found where its parent stands it.
    #[test]
    fn a_nested_zone_stands_where_its_parents_put_it() {
        let mut arch = Generator::default_cuboid();
        let mut finish = zone("loop", ZoneRole::Finish, 1);
        finish.transform = TransformData {
            translation: Fp3([0.0, 0.0, 0.0]),
            rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
            scale: Fp3([1.0, 0.25, 1.0]),
        };
        arch.children.push(finish);
        let mut record = good_course();
        record.generators.insert("finish".into(), arch);
        let report = check_zone(&record, &PieceAt::new("finish", vec![0]), None);
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.contains("`finish` /0 (1.00 m)")),
            "{report:#?}"
        );
    }

    #[test]
    fn the_world_offers_its_course_and_hunt_names() {
        let mut record = good_course();
        record
            .generators
            .insert("other".into(), zone("ridge", ZoneRole::Start, 1));
        record
            .generators
            .insert("unnamed".into(), zone("", ZoneRole::Start, 1));
        record.generators.insert("coin".into(), token("gold"));
        record.generators.insert("coin2".into(), token("gold"));
        assert_eq!(course_names(&record), vec!["loop", "ridge"]);
        assert_eq!(hunt_names(&record), vec!["gold"]);
    }

    #[test]
    fn a_hunt_counts_its_running_pieces() {
        let record = record(
            vec![("coin", token("gold")), ("lone", token("solo"))],
            vec![absolute("coin"), absolute("coin"), absolute("lone")],
        );
        let gold = check_collectible(&record, &PieceAt::new("coin", vec![]));
        assert!(gold.is_clear(), "{gold:#?}");
        assert_eq!(gold.summary.as_deref(), Some("2 pieces in the world"));
        let solo = check_collectible(&record, &PieceAt::new("lone", vec![]));
        assert_eq!(
            texts(&solo, Severity::Warning),
            vec![
                "A hunt of one piece is found, not timed: add more pieces to give it a best time."
            ]
        );
    }

    #[test]
    fn a_collectible_without_a_hunt_or_past_the_cap_says_so() {
        let unnamed = record(vec![("coin", token(""))], vec![absolute("coin")]);
        let report = check_collectible(&unnamed, &PieceAt::new("coin", vec![]));
        assert_eq!(
            texts(&report, Severity::Problem),
            vec!["No hunt: name one above. A piece without a hunt does nothing."]
        );
        let mut full = record(
            vec![("coin", token("gold")), ("late", token("gold"))],
            (0..MAX_COLLECTIBLES_PER_WORLD)
                .map(|_| absolute("coin"))
                .collect(),
        );
        full.placements.push(absolute("late"));
        let late = check_collectible(&full, &PieceAt::new("late", vec![]));
        assert!(
            texts(&late, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("This world already runs 120 collectibles")),
            "{late:#?}"
        );
    }

    #[test]
    fn a_collectible_with_an_unknown_field_is_named() {
        let odd: CollectibleParams =
            serde_json::from_value(serde_json::json!({"hunt": "gold", "glow": true}))
                .expect("an odd piece reads");
        let record = record(
            vec![
                ("coin", token("gold")),
                ("odd", Generator::from_kind(GeneratorKind::Collectible(odd))),
            ],
            vec![absolute("coin"), absolute("coin"), absolute("odd")],
        );
        let own = check_collectible(&record, &PieceAt::new("odd", vec![]));
        assert!(
            texts(&own, Severity::Problem)
                .iter()
                .any(|t| t.starts_with("This piece holds the field `glow`")),
            "{own:#?}"
        );
        let other = check_collectible(&record, &PieceAt::new("coin", vec![]));
        assert!(
            texts(&other, Severity::Problem)
                .iter()
                .any(|t| t.starts_with("1 piece of this hunt holds")),
            "{other:#?}"
        );
    }

    /// The renumber closes gaps and splits repeats, keeping the gates'
    /// order (ties in the order the compile meets them), and leaves an
    /// unplaced gate and another course alone.
    #[test]
    fn renumbering_closes_gaps_and_repeats_in_order() {
        let mut record = good_course();
        let set = |record: &mut RoomRecord, item: &str, order: u32| {
            if let GeneratorKind::Zone(p) = &mut record.generators.get_mut(item).unwrap().kind {
                p.order = order;
            }
        };
        set(&mut record, "g1", 4);
        set(&mut record, "g2", 9);
        record
            .generators
            .insert("g4b".into(), zone("loop", ZoneRole::Gate, 4));
        record
            .generators
            .insert("loose".into(), zone("loop", ZoneRole::Gate, 9));
        record
            .generators
            .insert("other".into(), zone("ridge", ZoneRole::Gate, 7));
        // g4b is met after g1, so it follows it.
        record.placements.push(at_x("g4b", 30.0));
        record.placements.push(at_x("other", 90.0));
        assert!(renumber_gates(&mut record, "loop"));
        let order = |record: &RoomRecord, item: &str| match &record.generators[item].kind {
            GeneratorKind::Zone(p) => p.order,
            _ => unreachable!(),
        };
        assert_eq!(order(&record, "g1"), 1);
        assert_eq!(order(&record, "g4b"), 2);
        assert_eq!(order(&record, "g2"), 3);
        assert_eq!(
            order(&record, "loose"),
            9,
            "an unplaced gate keeps its order"
        );
        assert_eq!(order(&record, "other"), 7, "another course is left alone");
        assert!(
            !renumber_gates(&mut record, "loop"),
            "a second pass changes nothing"
        );
        let report = check_zone(&record, &PieceAt::new("g1", vec![]), None);
        assert!(texts(&report, Severity::Problem).is_empty(), "{report:#?}");
    }

    /// #2012: a course checked as a whole names every piece alike - with
    /// none selected, an unplaced start is "No start" and is named among the
    /// zones not placed - and a whole course is clear, as from any zone.
    #[test]
    fn a_course_checked_whole_names_every_piece_alike() {
        let whole = check_course(&good_course(), "loop", None);
        assert!(whole.is_clear(), "{whole:#?}");
        assert_eq!(whole.name, "loop");
        assert_eq!(whole.summary.as_deref(), Some("1 start, 2 gates, 1 finish"));
        assert_eq!(
            whole,
            check_zone(&good_course(), &PieceAt::new("g1", vec![]), None)
        );

        let mut record = good_course();
        record
            .placements
            .retain(|p| p.generator_ref() != Some("start"));
        let report = check_course(&record, "loop", None);
        assert!(!report.is_ready());
        assert!(
            texts(&report, Severity::Problem)
                .contains(&"No start: give a zone of \"loop\" the role Start."),
            "{report:#?}"
        );
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("1 zone of this course is not placed")
                    && t.contains("`start`")),
            "{report:#?}"
        );
    }

    /// #2012: past the per-world cap a whole course does nothing, and its
    /// check says so of the course itself.
    #[test]
    fn a_course_past_the_cap_is_a_problem_of_its_own() {
        let mut generators = Vec::new();
        let mut placements = Vec::new();
        let names: Vec<String> = (0..=MAX_COURSES_PER_WORLD)
            .map(|i| format!("c{i}"))
            .collect();
        for name in &names {
            generators.push((name.as_str(), zone(name, ZoneRole::Start, 1)));
            placements.push(absolute(name));
        }
        let record = record(generators, placements);
        let last = names.last().expect("a course");
        assert!(
            texts(&check_course(&record, last, None), Severity::Problem)
                .iter()
                .any(|t| t.starts_with("This world already runs")),
        );
        assert!(
            !texts(&check_course(&record, "c0", None), Severity::Problem)
                .iter()
                .any(|t| t.starts_with("This world already runs")),
        );
    }

    /// #2012: a hunt checked as a whole counts its running pieces, names one
    /// not placed on its own, and says a hunt of which none runs is no hunt.
    #[test]
    fn a_hunt_checked_whole_counts_and_names_its_pieces() {
        let record = record(
            vec![("coin", token("gold")), ("loose", token("gold"))],
            vec![absolute("coin"), at_x("coin", 5.0), scatter("loose")],
        );
        let report = check_hunt(&record, "gold");
        assert_eq!(report.summary.as_deref(), Some("2 pieces in the world"));
        assert!(report.is_ready(), "{report:#?}");
        assert!(
            texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.starts_with("1 piece of this hunt is not placed")
                    && t.contains("`loose`")),
            "{report:#?}"
        );
        let one = record_of_one();
        assert!(
            texts(&check_hunt(&one, "gold"), Severity::Warning)
                .iter()
                .any(|t| t.starts_with("A hunt of one piece")),
        );
        let none = check_hunt(&record, "silver");
        assert!(!none.is_ready(), "{none:#?}");
        assert_eq!(none.summary.as_deref(), Some("0 pieces in the world"));
    }

    fn record_of_one() -> RoomRecord {
        record(vec![("coin", token("gold"))], vec![absolute("coin")])
    }

    #[test]
    fn a_named_list_counts_past_four() {
        assert_eq!(named_list(&["a"]), "a");
        assert_eq!(named_list(&["a", "b"]), "a and b");
        assert_eq!(named_list(&["a", "b", "c"]), "a, b and c");
        assert_eq!(
            named_list(&["a", "b", "c", "d", "e", "f"]),
            "a, b, c, d and 2 more"
        );
        assert_eq!(PieceAt::new("arch", vec![0, 2]).to_string(), "`arch` /0/2");
    }
}
