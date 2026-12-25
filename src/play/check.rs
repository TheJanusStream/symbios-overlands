//! The World Editor's course and hunt checks (#1990, Group 30 slice D): a
//! pure function of the room record that says what is missing or wrong
//! for the selected zone's course, or the selected collectible's hunt -
//! and of a game's rules (#2019, [`check_game`]), and what an area ignores.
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
//! A game is checked by its item's name, as a whole: what its rules name
//! that the world does not have, what they ask that cannot happen, and the
//! loops it can see ([`check_game`] lists them). An area belongs to no
//! course, and the course checks pass it by.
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
    CollectibleParams, CollectibleToken, Generator, GeneratorKind, Placement, RoomRecord, Rule,
    RuleAction, RuleTrigger, RulesParams, ZoneLook, ZoneParams, ZoneRole, ZoneShape, ZoneVehicles,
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
            size,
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
                        crate::world_builder::snap_footing(placement),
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
            // Its own size goes on the tree under the anchor (#2080).
            anchor.with_scale(Vec3::splat(size.0)).compute_affine(),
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
/// the zone panel's course picker offers. An area's course name is none
/// (#2019): an area belongs to no course.
pub fn course_names(record: &RoomRecord) -> Vec<String> {
    let mut names: Vec<String> = every_piece(record)
        .into_iter()
        .filter_map(|(_, kind)| match kind {
            GeneratorKind::Zone(params) if !params.course.is_empty() && !params.is_area() => {
                Some(params.course.clone())
            }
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
    // An area (#2019) belongs to no course: what it ignores, and whether it
    // stands where it can be entered.
    if params.is_area() {
        if let Some(set) = area_ignores(&[params]) {
            report.findings.push(Finding::warning(format!(
                "This area has {set} set, which an area ignores: kept, and doing nothing."
            )));
        }
        if let Some(finding) = placement_finding(record, &placed, at, "area") {
            report.findings.push(finding);
        }
        report.name.clear();
        report.sort();
        return report;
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
            matches!(piece.kind, GeneratorKind::Zone(p) if p.course == course && p.joins_a_course())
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
        if params.course != course || params.is_area() || Some(at) == selected {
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

/// What areas hold that an area ignores (#2019) - a course name, a gate
/// order, a choice of bodies - as "a course name and a gate order", or
/// `None` when none of `zones` holds any of them.
fn area_ignores(zones: &[&ZoneParams]) -> Option<String> {
    let mut set = Vec::new();
    if zones.iter().any(|zone| !zone.course.is_empty()) {
        set.push("a course name");
    }
    if zones.iter().any(|zone| zone.order != 1) {
        set.push("a gate order");
    }
    if zones.iter().any(|zone| zone.vehicles != ZoneVehicles::Any) {
        set.push("a choice of bodies");
    }
    (!set.is_empty()).then(|| named_list(&set))
}

/// Whether `node`'s tree holds a zone of the role Area (#2019): what a
/// rule's area name must name. Such a tree is keyed an item of its own by
/// each drop and `place` (#2021,
/// `crate::catalogue::items::play::keeps_its_own_item`), so a rule names
/// each plate apart.
pub fn holds_area(node: &Generator) -> bool {
    matches!(&node.kind, GeneratorKind::Zone(zone) if zone.is_area())
        || node.children.iter().any(holds_area)
}

/// The area zones of `node`'s tree.
fn area_zones(node: &Generator) -> Vec<&ZoneParams> {
    fn walk<'a>(node: &'a Generator, out: &mut Vec<&'a ZoneParams>) {
        if let GeneratorKind::Zone(zone) = &node.kind
            && zone.is_area()
        {
            out.push(zone);
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

/// Whether `node`'s tree holds a game's rules, at its root or below.
fn holds_rules(node: &Generator) -> bool {
    matches!(node.kind, GeneratorKind::Rules(_)) || node.children.iter().any(holds_rules)
}

/// The paths of the game's rules nested below `node`'s root.
fn nested_rules(node: &Generator, path: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    for (i, child) in node.children.iter().enumerate() {
        path.push(i);
        if matches!(child.kind, GeneratorKind::Rules(_)) {
            out.push(path.clone());
        }
        nested_rules(child, path, out);
        path.pop();
    }
}

/// Every game of the world, sorted (#2019): the items that are a game's
/// rules, and those holding one nested inside them, where it does nothing
/// and [`check_game`] says so. What the agent's `play check` reports.
pub fn game_names(record: &RoomRecord) -> Vec<String> {
    let mut names: Vec<String> = record
        .generators
        .iter()
        .filter(|(_, root)| holds_rules(root))
        .map(|(name, _)| name.clone())
        .collect();
    names.sort();
    names
}

/// What a game's panel offers to pick (#2021), read from the world: its
/// areas, hunts, courses, the timers its games start, its games, and its
/// items - those placed one by one first (what a rule shows and hides
/// best), then the rest - each list sorted by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameChoices {
    pub areas: Vec<String>,
    pub hunts: Vec<String>,
    pub courses: Vec<String>,
    pub timers: Vec<String>,
    pub games: Vec<String>,
    /// Every item, those with an `Absolute` placement first.
    pub pieces: Vec<String>,
    /// How many of [`Self::pieces`] come first, placed one by one.
    pub placed: usize,
}

impl GameChoices {
    pub fn of(record: &RoomRecord) -> Self {
        let mut areas: Vec<String> = record
            .generators
            .iter()
            .filter(|(_, root)| holds_area(root))
            .map(|(name, _)| name.clone())
            .collect();
        areas.sort();
        // Only a game at an item's root runs (#2020), so only those are
        // offered to start over, and only their timers ever start (#2021
        // critic L9).
        let mut timers = std::collections::BTreeSet::new();
        let mut games = Vec::new();
        for (name, root) in &record.generators {
            if let GeneratorKind::Rules(game) = &root.kind {
                games.push(name.clone());
                for action in game.rules.iter().flat_map(|rule| rule.actions()) {
                    if let RuleAction::StartTimer(parts) = action
                        && !parts.timer.is_empty()
                    {
                        timers.insert(parts.timer.clone());
                    }
                }
            }
        }
        games.sort();
        let own: std::collections::BTreeSet<&str> = record
            .placements
            .iter()
            .filter(|placement| matches!(placement, crate::pds::Placement::Absolute { .. }))
            .filter_map(|placement| placement.generator_ref())
            .collect();
        let mut first: Vec<String> = Vec::new();
        let mut rest: Vec<String> = Vec::new();
        // A game draws nothing, so there is nothing of it to show or hide:
        // it is offered to start over instead (#2021 critic L9). Areas
        // stay: hiding one stops it being entered.
        for (name, root) in &record.generators {
            if matches!(root.kind, GeneratorKind::Rules(_)) {
                continue;
            }
            if own.contains(name.as_str()) {
                first.push(name.clone());
            } else {
                rest.push(name.clone());
            }
        }
        first.sort();
        rest.sort();
        let placed = first.len();
        first.extend(rest);
        Self {
            areas,
            hunts: hunt_names(record),
            courses: course_names(record),
            timers: timers.into_iter().collect(),
            games,
            pieces: first,
            placed,
        }
    }
}

/// An area of the world as the agent's `play check` lists it (#2019): its
/// item's name, the name rules use, and where each area zone of it that a
/// placement of its own stands is - the centre of its volume, as the
/// compile stands it - in the order the compile meets them. Empty where
/// none is placed so.
#[derive(Clone, Debug, PartialEq)]
pub struct AreaSpot {
    pub name: String,
    pub at: Vec<Vec3>,
}

/// Every item of the world holding an area, placed or not, sorted by name,
/// each with where its areas stand ([`AreaSpot`]). `ground` as
/// [`check_zone`] takes it.
pub fn area_spots(
    record: &RoomRecord,
    ground: Option<&bevy_symbios_ground::HeightMap>,
) -> Vec<AreaSpot> {
    let roster = PlayRoster::of(record);
    let placed = placed_pieces(record, &roster, ground);
    let mut names: Vec<&String> = record
        .generators
        .iter()
        .filter(|(_, root)| holds_area(root))
        .map(|(name, _)| name)
        .collect();
    names.sort_unstable();
    names
        .into_iter()
        .map(|name| AreaSpot {
            name: name.clone(),
            at: placed
                .iter()
                .filter_map(|piece| match piece.kind {
                    GeneratorKind::Zone(zone) if zone.is_area() && piece.at.item == *name => {
                        Some(piece.world.transform_point3(volume_of(zone).centre_local()))
                    }
                    _ => None,
                })
                .collect(),
        })
        .collect()
}

/// A name a game's rules use, with the rules (counted from 1) that use it.
type Used = (String, Vec<usize>);

/// The names a game's rules use of one kind, each with the rules that use
/// it, in the order first met.
#[derive(Default)]
struct Uses(Vec<Used>);

impl Uses {
    fn add(&mut self, name: &str, rule: usize) {
        match self.0.iter_mut().find(|(held, _)| held == name) {
            Some((_, rules)) => {
                if rules.last() != Some(&rule) {
                    rules.push(rule);
                }
            }
            None => self.0.push((name.to_owned(), vec![rule])),
        }
    }

    /// The names used, each with its rules, the empty name aside: the rules
    /// that left the name out, if any.
    fn split(self) -> (Vec<Used>, Option<Vec<usize>>) {
        let mut unnamed = None;
        let mut named = Vec::new();
        for (name, rules) in self.0 {
            if name.is_empty() {
                unnamed = Some(rules);
            } else {
                named.push((name, rules));
            }
        }
        (named, unnamed)
    }
}

/// "rule 2", "rules 1 and 3", "rules 1, 2 and 5".
fn rule_list(rules: &[usize]) -> String {
    let numbers: Vec<String> = rules.iter().map(usize::to_string).collect();
    match numbers.split_last() {
        Some((last, [])) => format!("rule {last}"),
        Some((last, first)) => format!("rules {} and {last}", first.join(", ")),
        None => String::new(),
    }
}

/// The games `params`' "visit began" rules start over, each once.
fn started_on_arrival(params: &RulesParams) -> Vec<&str> {
    let mut games: Vec<&str> = params
        .rules
        .iter()
        .filter(|rule| matches!(rule.when, RuleTrigger::VisitBegan(_)))
        .flat_map(Rule::live_actions)
        .filter_map(RuleAction::game)
        .collect();
    games.sort_unstable();
    games.dedup();
    games
}

/// The shortest round of games that start each other over when the visit
/// begins, from `game` back to it through at least one other game: `[game,
/// b, ..., game]`, or `None` where there is none. A game that starts only
/// itself over is said apart.
fn arrival_loop<'a>(record: &'a RoomRecord, game: &'a str) -> Option<Vec<&'a str>> {
    let starts = |name: &str| -> Vec<&'a str> {
        match record.generators.get_key_value(name) {
            Some((_, root)) => match &root.kind {
                GeneratorKind::Rules(params) => started_on_arrival(params)
                    .into_iter()
                    .filter_map(|next| record.generators.get_key_value(next))
                    .map(|(key, _)| key.as_str())
                    .collect(),
                _ => Vec::new(),
            },
            None => Vec::new(),
        }
    };
    let mut came_from: std::collections::BTreeMap<&str, &str> = Default::default();
    let mut queue = std::collections::VecDeque::new();
    for next in starts(game) {
        if next != game && !came_from.contains_key(next) {
            came_from.insert(next, game);
            queue.push_back(next);
        }
    }
    while let Some(at) = queue.pop_front() {
        for next in starts(at) {
            if next == game {
                let mut round = vec![game, at];
                let mut back = at;
                while let Some(&before) = came_from.get(back) {
                    if before == game {
                        break;
                    }
                    round.push(before);
                    back = before;
                }
                round[1..].reverse();
                round.push(game);
                return Some(round);
            }
            if !came_from.contains_key(next) {
                came_from.insert(next, at);
                queue.push_back(next);
            }
        }
    }
    None
}

/// The check for the game `game` as a whole (#2019, the agent's `play
/// check` and the World Editor's Rules piece): the item of that name, read
/// as the runtime runs it (#2020).
///
/// - **Problems** - it will not work: it holds what this build does not
///   know (named), or no rules; a rule names a piece that is not in the
///   world, an area that holds no zone of the role Area, a game that is no
///   game, a hunt or a course no piece of the world carries, or a timer no
///   game starts; an `entered` or `left` trigger names no area; a game's
///   rules are nested inside another piece, where they do nothing; a hunt's
///   piece it hides as the visit begins can never be found
///   ([`unfindable_tokens`], #2021).
/// - **Warnings** - it may not do what was meant: a piece it shows or hides
///   is not placed, or not placed one by one; an order of one area;
///   actions for a wrong step on a trigger that has none; an area with a
///   course, a gate order or bodies set, which it ignores; parts hung under
///   the game, which are never built; a loop it can see - the game starting
///   itself over when the visit begins, or games starting each other over
///   then in a round; a move when the visit begins, which moves only when
///   the game is started over; the land shown or hidden, whose ground and
///   lakes stay (#2021, #2023).
///
/// Empty for a name the world has no item of, or an item holding no game.
pub fn check_game(record: &RoomRecord, game: &str) -> PlayReport {
    let mut report = PlayReport {
        name: game.to_owned(),
        ..Default::default()
    };
    let Some(root) = record.generators.get(game) else {
        return report;
    };
    let mut nested = Vec::new();
    nested_rules(root, &mut Vec::new(), &mut nested);
    if !nested.is_empty() {
        let at: Vec<PieceAt> = nested
            .into_iter()
            .map(|path| PieceAt::new(game, path))
            .collect();
        let one = at.len() == 1;
        report.findings.push(Finding::problem(format!(
            "A game's rules nested inside another piece do nothing: {} {} here. A game is an \
             item of its own in the World Editor's list - move {} out to one.",
            named_list(&at),
            if one { "is" } else { "are" },
            if one { "it" } else { "them" },
        )));
    }
    let GeneratorKind::Rules(params) = &root.kind else {
        report.sort();
        return report;
    };
    let count = params.rules.len();
    report.summary = Some(format!("{count} rule{}", if count == 1 { "" } else { "s" }));
    let unknowns = params.unknowns();
    if !unknowns.is_empty() {
        report.findings.push(Finding::problem(format!(
            "This game holds what this build does not know (misspelt, or written by a newer \
             version of Overlands): {}. It does nothing here, and the world cannot be saved \
             until that is removed or replaced - in the Raw JSON tab.",
            named_list(&unknowns)
        )));
    }
    if params.rules.is_empty() {
        report.findings.push(Finding::problem(
            "This game has no rules, so it does nothing.",
        ));
    }
    if !root.children.is_empty() {
        let parts = root.children.len();
        report.findings.push(Finding::warning(format!(
            "This game carries {parts} part{} under it, never built: a game draws nothing. \
             Move {} to an item of its own.",
            if parts == 1 { "" } else { "s" },
            if parts == 1 { "it" } else { "them" },
        )));
    }

    // What the rules name, and the rules' own shape.
    let mut pieces = Uses::default();
    let mut areas = Uses::default();
    let mut games = Uses::default();
    let mut hunts = Uses::default();
    let mut courses = Uses::default();
    let mut timers = Uses::default();
    let mut unnamed_timers = Vec::new();
    let mut no_area = Vec::new();
    let mut lone_orders = Vec::new();
    let mut idle_wrong = Vec::new();
    for (i, rule) in params.rules.iter().enumerate() {
        let n = i + 1;
        let when = &rule.when;
        if matches!(when, RuleTrigger::Entered(_) | RuleTrigger::Left(_)) && when.areas().is_empty()
        {
            no_area.push(n);
        }
        if when.is_order() && when.areas().len() == 1 {
            lone_orders.push(n);
        }
        if !rule.wrong.is_empty() && !when.is_order() {
            idle_wrong.push(n);
        }
        for area in when.areas() {
            areas.add(area, n);
        }
        if let Some(hunt) = when.hunt() {
            hunts.add(hunt, n);
        }
        if let Some(course) = when.course() {
            courses.add(course, n);
        }
        if let Some(timer) = when.timer() {
            timers.add(timer, n);
        }
        for action in rule.actions() {
            if let Some(piece) = action.piece() {
                pieces.add(piece, n);
            }
            if let Some(area) = action.area() {
                areas.add(area, n);
            }
            if let Some(game) = action.game() {
                games.add(game, n);
            }
            if let Some(course) = action.course() {
                courses.add(course, n);
            }
            match action {
                RuleAction::StopTimer(parts) => timers.add(&parts.timer, n),
                RuleAction::StartTimer(parts) if parts.timer.is_empty() => unnamed_timers.push(n),
                _ => {}
            }
        }
    }
    if !no_area.is_empty() {
        report.findings.push(Finding::problem(format!(
            "An entered or left trigger names no area, in {}: it never fires.",
            rule_list(&no_area)
        )));
    }
    let missing = |name: &str, rules: &[usize], as_what: &str| {
        Finding::problem(format!(
            "No piece `{name}` is in this world, but it is named {as_what} in {}.",
            rule_list(rules)
        ))
    };

    let (named, unnamed) = pieces.split();
    if let Some(rules) = unnamed {
        report.findings.push(Finding::problem(format!(
            "A show or hide in {} names no piece.",
            rule_list(&rules)
        )));
    }
    for (name, rules) in named {
        let Some(item) = record.generators.get(&name) else {
            report
                .findings
                .push(missing(&name, &rules, "to show or hide"));
            continue;
        };
        // A piece's water goes with it, but the land's ground and lakes stand
        // on their own (#2023).
        if matches!(item.kind, GeneratorKind::Terrain(..)) {
            report.findings.push(Finding::warning(format!(
                "`{name}`, shown or hidden in {}, is the world's land: its ground and its lakes \
                 stay while it is hidden, and only its sea goes.",
                rule_list(&rules)
            )));
        }
        let mut own = false;
        let mut copies = false;
        for placement in &record.placements {
            if placement.generator_ref() != Some(name.as_str()) {
                continue;
            }
            match placement {
                Placement::Absolute { .. } => own = true,
                _ => copies = true,
            }
        }
        let rules = rule_list(&rules);
        let text = match (own, copies) {
            (false, false) => format!(
                "`{name}`, shown or hidden in {rules}, is not placed in the world, so there is \
                 nothing to show or hide."
            ),
            (false, true) => format!(
                "Only scattered, gridded or instanced copies of `{name}` stand in the world, and \
                 a rule shows or hides only pieces placed one by one: showing or hiding it in \
                 {rules} changes nothing."
            ),
            (true, true) => format!(
                "`{name}`, shown or hidden in {rules}, is also scattered, gridded or instanced: \
                 those copies stay as they are, and only its placements of its own are shown or \
                 hidden."
            ),
            (true, false) => continue,
        };
        report.findings.push(Finding::warning(text));
    }

    let (named, unnamed) = areas.split();
    if let Some(rules) = unnamed {
        report.findings.push(Finding::problem(format!(
            "An area in {} has no name.",
            rule_list(&rules)
        )));
    }
    // Only an area zone built on a placement of its own is ever entered
    // (critic L1 of #2019): not one of an unplaced item, nor of scattered,
    // gridded or instanced copies, nor one hung under a part that is never
    // built, nor an inert one.
    let placed = if named.is_empty() {
        Vec::new()
    } else {
        placed_pieces(record, &PlayRoster::of(record), None)
    };
    for (name, rules) in named {
        let Some(item) = record.generators.get(&name) else {
            report.findings.push(missing(&name, &rules, "as an area"));
            continue;
        };
        if !holds_area(item) {
            report.findings.push(Finding::problem(format!(
                "`{name}` is named as an area in {}, but holds no zone with the role Area: it is \
                 never entered, left or moved to.",
                rule_list(&rules)
            )));
            continue;
        }
        let stands = placed.iter().any(|piece| {
            piece.at.item == name
                && matches!(piece.kind, GeneratorKind::Zone(zone) if zone.is_area() && !zone.is_inert())
        });
        if !stands {
            let own = record.placements.iter().any(|placement| {
                matches!(placement, Placement::Absolute { generator_ref, .. } if *generator_ref == name)
            });
            let rules = rule_list(&rules);
            report.findings.push(Finding::warning(if own {
                format!(
                    "`{name}`, named as an area in {rules}, stands in the world, but none of its \
                     area zones is built there - an inert one, or one under a part that is never \
                     built, is never entered: see that zone's own check."
                )
            } else {
                format!(
                    "`{name}`, named as an area in {rules}, is not placed one by one in the \
                     world, so it is never entered, left or moved to."
                )
            }));
        }
        if let Some(set) = area_ignores(&area_zones(item)) {
            report.findings.push(Finding::warning(format!(
                "The area `{name}` has {set} set, which an area ignores: kept, and doing \
                 nothing."
            )));
        }
    }

    let (named, unnamed) = games.split();
    if let Some(rules) = unnamed {
        report.findings.push(Finding::problem(format!(
            "A start over in {} names no game.",
            rule_list(&rules)
        )));
    }
    for (name, rules) in named {
        match record.generators.get(&name).map(|item| &item.kind) {
            None => report
                .findings
                .push(missing(&name, &rules, "as a game to start over")),
            Some(GeneratorKind::Rules(_)) => {}
            Some(_) => report.findings.push(Finding::problem(format!(
                "`{name}` is started over as a game in {}, but it is not a game (a Rules \
                 piece): nothing starts over.",
                rule_list(&rules)
            ))),
        }
    }

    for (uses, known, noun, carried_by) in [
        (
            hunts,
            hunt_names(record),
            "hunt",
            "No piece of this world belongs to the hunt",
        ),
        (
            courses,
            course_names(record),
            "course",
            "No zone of this world belongs to the course",
        ),
    ] {
        let (named, unnamed) = uses.split();
        if let Some(rules) = unnamed {
            report.findings.push(Finding::problem(format!(
                "A {noun} in {} has no name.",
                rule_list(&rules)
            )));
        }
        for (name, rules) in named {
            if !known.contains(&name) {
                report.findings.push(Finding::problem(format!(
                    "{carried_by} \"{name}\", which is named in {}.",
                    rule_list(&rules)
                )));
            }
        }
    }

    let started: Vec<&str> = record
        .generators
        .values()
        .filter_map(|item| match &item.kind {
            GeneratorKind::Rules(params) => Some(params),
            _ => None,
        })
        .flat_map(|params| params.rules.iter())
        .flat_map(Rule::live_actions)
        .filter_map(|action| match action {
            RuleAction::StartTimer(parts) => Some(parts.timer.as_str()),
            _ => None,
        })
        .collect();
    let (named, unnamed) = timers.split();
    let mut unnamed = unnamed.unwrap_or_default();
    unnamed.extend(unnamed_timers);
    unnamed.sort_unstable();
    unnamed.dedup();
    if !unnamed.is_empty() {
        report.findings.push(Finding::problem(format!(
            "A timer in {} has no name.",
            rule_list(&unnamed)
        )));
    }
    for (name, rules) in named {
        if !started.contains(&name.as_str()) {
            report.findings.push(Finding::problem(format!(
                "No rule of any game starts the timer \"{name}\", which is waited for or stopped \
                 in {}.",
                rule_list(&rules)
            )));
        }
    }

    if !lone_orders.is_empty() {
        report.findings.push(Finding::warning(format!(
            "An order of one area, in {}, is a plain entry: name two or more areas, or set the \
             mode to any.",
            rule_list(&lone_orders)
        )));
    }
    if !idle_wrong.is_empty() {
        report.findings.push(Finding::warning(format!(
            "The actions for a wrong step in {} never run: only an order of areas has a wrong \
             step.",
            rule_list(&idle_wrong)
        )));
    }
    let restarts_itself: Vec<usize> = params
        .rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| {
            matches!(rule.when, RuleTrigger::VisitBegan(_))
                && rule
                    .live_actions()
                    .any(|action| action.game() == Some(game))
        })
        .map(|(i, _)| i + 1)
        .collect();
    if !restarts_itself.is_empty() {
        report.findings.push(Finding::warning(format!(
            "This game starts itself over when the visit begins, in {}, and starting over \
             begins the visit again: a loop, cut short in every step.",
            rule_list(&restarts_itself)
        )));
    }
    let moves_on_arrival: Vec<usize> = params
        .rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| {
            matches!(rule.when, RuleTrigger::VisitBegan(_))
                && rule.live_actions().any(|action| {
                    matches!(action, RuleAction::MoveTo(_) | RuleAction::BackToGate(_))
                })
        })
        .map(|(i, _)| i + 1)
        .collect();
    if !moves_on_arrival.is_empty() {
        report.findings.push(Finding::warning(format!(
            "A move in {}, which runs as the visit begins, moves the visitor only when the game \
             is started over - never on arrival, nor after an edit.",
            rule_list(&moves_on_arrival)
        )));
    }
    let hidden = crate::play::rules::hidden_when_the_visit_begins(record);
    for (piece, hunt) in unfindable_tokens(record, &hidden) {
        if hidden.get(&piece).map(String::as_str) == Some(game) {
            report.findings.push(Finding::problem(format!(
                "`{piece}`, a piece of the hunt \"{hunt}\", is hidden when the visit begins, and \
                 only finding the hunt's pieces or completing it shows it again - which needs it \
                 found first: it can never be found."
            )));
        }
    }
    if let Some(round) = arrival_loop(record, game) {
        let mut chain = format!("`{}` starts `{}` over", round[0], round[1]);
        for name in &round[2..] {
            chain.push_str(&format!(", which starts `{name}` over"));
        }
        report.findings.push(Finding::warning(format!(
            "When the visit begins, games start each other over in a loop: {chain}. Each start \
             over begins the visit again, so the loop is cut short in every step."
        )));
    }
    report.sort();
    report
}

/// The hunt tokens that can never be found (#2021), each item with its
/// hunt: hidden when the visit begins (`hidden`, as
/// [`crate::play::rules::hidden_when_the_visit_begins`] gives it) and shown
/// again only by rules that fire when a piece of that same hunt is found -
/// none of which can be, the hunt's other pieces being as hidden - or when
/// that hunt is completed, which needs this piece found first. A show on
/// any other trigger is taken to be able to happen.
pub fn unfindable_tokens(
    record: &RoomRecord,
    hidden: &std::collections::BTreeMap<String, String>,
) -> Vec<(String, String)> {
    use std::collections::{BTreeMap, BTreeSet};
    // Each hunt's items.
    let mut hunts: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (name, root) in &record.generators {
        let mut nodes = vec![root];
        while let Some(node) = nodes.pop() {
            if let GeneratorKind::Collectible(params) = &node.kind
                && !params.hunt.is_empty()
            {
                hunts.entry(&params.hunt).or_default().insert(name);
            }
            nodes.extend(&node.children);
        }
    }
    // Every show, with what fires it.
    let mut shows: Vec<(&str, &RuleTrigger)> = Vec::new();
    for root in record.generators.values() {
        if let GeneratorKind::Rules(game) = &root.kind {
            for rule in &game.rules {
                for action in rule.live_actions() {
                    if let RuleAction::Show(parts) = action {
                        shows.push((&parts.piece, &rule.when));
                    }
                }
            }
        }
    }
    let mut never = Vec::new();
    for (hunt, items) in hunts {
        let of_this_hunt = |when: &RuleTrigger| {
            matches!(
                when,
                RuleTrigger::PieceFound(_) | RuleTrigger::HuntCompleted(_)
            ) && when.hunt() == Some(hunt)
        };
        let mut findable: BTreeSet<&str> = items
            .iter()
            .copied()
            .filter(|item| {
                !hidden.contains_key(*item)
                    || shows
                        .iter()
                        .any(|(piece, when)| piece == item && !of_this_hunt(when))
            })
            .collect();
        if !findable.is_empty() {
            findable.extend(shows.iter().filter_map(|(piece, when)| {
                matches!(when, RuleTrigger::PieceFound(_) if when.hunt() == Some(hunt))
                    .then_some(*piece)
            }));
        }
        never.extend(
            items
                .into_iter()
                .filter(|item| !findable.contains(item))
                .map(|item| (item.to_owned(), hunt.to_owned())),
        );
    }
    never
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

    // -----------------------------------------------------------------
    // A game's rules and areas (#2019)
    // -----------------------------------------------------------------

    use crate::pds::{
        AreaParts, CourseParts, EnterMode, EnteredParts, GameParts, HuntParts, LeftParts, NoParts,
        PieceParts, SoundParts, StartTimerParts, TimerParts,
    };

    fn game(rules: Vec<Rule>) -> Generator {
        Generator::from_kind(GeneratorKind::Rules(RulesParams {
            rules,
            ..Default::default()
        }))
    }

    fn area() -> Generator {
        zone("", ZoneRole::Area, 1)
    }

    fn visit() -> RuleTrigger {
        RuleTrigger::VisitBegan(NoParts::default())
    }

    fn entered(areas: &[&str], mode: EnterMode) -> RuleTrigger {
        RuleTrigger::Entered(EnteredParts {
            areas: areas.iter().map(|a| a.to_string()).collect(),
            mode,
            ..Default::default()
        })
    }

    fn show(piece: &str) -> RuleAction {
        RuleAction::Show(PieceParts {
            piece: piece.into(),
            ..Default::default()
        })
    }

    fn hide(piece: &str) -> RuleAction {
        RuleAction::Hide(PieceParts {
            piece: piece.into(),
            ..Default::default()
        })
    }

    fn start_over(game: &str) -> RuleAction {
        RuleAction::StartOver(GameParts {
            game: game.into(),
            ..Default::default()
        })
    }

    /// One finding of `severity` holds `needle`, or the failure says what
    /// was found.
    fn says(report: &PlayReport, severity: Severity, needle: &str) {
        assert!(
            texts(report, severity).iter().any(|t| t.contains(needle)),
            "no {severity:?} saying {needle:?} in {:#?}",
            report.findings
        );
    }

    /// The locked garden (#2011 game 2): placed pieces, a hunt of two seeds,
    /// a gate and a golden seed shown and hidden. Ready, with nothing to say.
    fn garden() -> RoomRecord {
        record(
            vec![
                (
                    "Garden",
                    game(vec![
                        Rule::new(visit(), vec![hide("golden_seed")]),
                        Rule::new(
                            RuleTrigger::HuntCompleted(HuntParts {
                                hunt: "Seeds".into(),
                                ..Default::default()
                            }),
                            vec![
                                hide("garden_gate"),
                                show("golden_seed"),
                                RuleAction::Sound(SoundParts::default()),
                            ],
                        ),
                    ]),
                ),
                ("seed", token("Seeds")),
                ("golden_seed", token("Golden")),
                ("garden_gate", Generator::default_cuboid()),
            ],
            vec![
                at_x("seed", 0.0),
                at_x("seed", 5.0),
                at_x("golden_seed", 10.0),
                at_x("garden_gate", 20.0),
            ],
        )
    }

    #[test]
    fn a_game_whose_names_all_stand_is_ready() {
        let record = garden();
        assert_eq!(game_names(&record), ["Garden"]);
        let report = check_game(&record, "Garden");
        assert!(report.is_clear(), "{:#?}", report.findings);
        assert_eq!(report.summary.as_deref(), Some("2 rules"));
        assert_eq!(report.name, "Garden");
        assert!(check_game(&record, "nowhere").is_clear());
        assert!(
            check_game(&record, "seed").is_clear(),
            "no game, nothing said"
        );
    }

    /// Each problem: the game will not work as written.
    #[test]
    fn each_problem_of_a_game_is_named() {
        let mut record = garden();
        let lamp_gate = record.generators["garden_gate"].clone();
        record.generators.insert("lamp".into(), lamp_gate);
        record.placements.push(absolute("lamp"));
        record.generators.insert(
            "Broken".into(),
            game(vec![
                Rule::new(RuleTrigger::Unknown, vec![show("ghost")]),
                Rule::new(entered(&["lamp"], EnterMode::Any), vec![start_over("lamp")]),
                Rule::new(
                    RuleTrigger::PieceFound(HuntParts {
                        hunt: "Gold".into(),
                        ..Default::default()
                    }),
                    vec![RuleAction::BackToGate(CourseParts {
                        course: "Nowhere".into(),
                        ..Default::default()
                    })],
                ),
                Rule::new(
                    RuleTrigger::TimerRanOut(TimerParts {
                        timer: "Escape".into(),
                        ..Default::default()
                    }),
                    vec![start_over("Gone")],
                ),
                Rule::new(RuleTrigger::Left(LeftParts::default()), vec![]),
            ]),
        );
        let report = check_game(&record, "Broken");
        assert!(!report.is_ready());
        for needle in [
            "holds what this build does not know (misspelt, or written by a newer version of \
             Overlands): an `on` value (rule 1's trigger)",
            "No piece `ghost` is in this world, but it is named to show or hide in rule 1.",
            "`lamp` is named as an area in rule 2, but holds no zone with the role Area",
            "`lamp` is started over as a game in rule 2, but it is not a game",
            "No piece of this world belongs to the hunt \"Gold\", which is named in rule 3.",
            "No zone of this world belongs to the course \"Nowhere\", which is named in rule 3.",
            "No rule of any game starts the timer \"Escape\", which is waited for or stopped in \
             rule 4.",
            "No piece `Gone` is in this world, but it is named as a game to start over in rule 4.",
            "An entered or left trigger names no area, in rule 5: it never fires.",
        ] {
            says(&report, Severity::Problem, needle);
        }
        assert!(texts(&report, Severity::Warning).is_empty(), "{report:#?}");

        // A timer another game starts is started; a game of no rules does
        // nothing; a game's rules nested in another item do nothing there.
        record.generators.insert(
            "Clock".into(),
            game(vec![Rule::new(
                visit(),
                vec![RuleAction::StartTimer(StartTimerParts {
                    timer: "Escape".into(),
                    ..Default::default()
                })],
            )]),
        );
        assert!(
            !texts(&check_game(&record, "Broken"), Severity::Problem)
                .iter()
                .any(|t| t.contains("Escape")),
            "started by another game"
        );
        record.generators.insert("Empty".into(), game(vec![]));
        says(
            &check_game(&record, "Empty"),
            Severity::Problem,
            "This game has no rules, so it does nothing.",
        );
        let mut holder = Generator::default_cuboid();
        holder.children.push(game(vec![]));
        record.generators.insert("holder".into(), holder);
        assert!(game_names(&record).iter().any(|name| name == "holder"));
        says(
            &check_game(&record, "holder"),
            Severity::Problem,
            "A game's rules nested inside another piece do nothing: `holder` /0 is here.",
        );
    }

    /// Each warning: the game works, but likely not as meant.
    #[test]
    fn each_warning_of_a_game_is_named() {
        let mut record = garden();
        for (name, generator) in [
            ("plate_1", area()),
            ("plate_2", {
                let mut plate = zone("loop", ZoneRole::Area, 3);
                if let GeneratorKind::Zone(params) = &mut plate.kind {
                    params.vehicles = ZoneVehicles::Air;
                }
                plate
            }),
            ("unplaced", Generator::default_cuboid()),
            ("scattered", Generator::default_cuboid()),
            ("both", Generator::default_cuboid()),
        ] {
            record.generators.insert(name.into(), generator);
        }
        record.placements.extend([
            at_x("plate_1", 30.0),
            at_x("plate_2", 40.0),
            scatter("scattered"),
            scatter("both"),
            absolute("both"),
        ]);
        let mut parted = game(vec![
            Rule::new(entered(&["plate_1"], EnterMode::Order), vec![]),
            {
                let mut rule = Rule::new(entered(&["plate_2"], EnterMode::All), vec![]);
                rule.wrong = vec![hide("unplaced")];
                rule
            },
            Rule::new(
                visit(),
                vec![show("scattered"), show("both"), start_over("Tower")],
            ),
        ]);
        parted.children.push(Generator::default_cuboid());
        record.generators.insert("Tower".into(), parted);
        let report = check_game(&record, "Tower");
        assert!(report.is_ready(), "{report:#?}");
        for needle in [
            "`unplaced`, shown or hidden in rule 2, is not placed in the world",
            "Only scattered, gridded or instanced copies of `scattered` stand in the world",
            "`both`, shown or hidden in rule 3, is also scattered, gridded or instanced",
            "An order of one area, in rule 1, is a plain entry",
            "The actions for a wrong step in rule 2 never run",
            "The area `plate_2` has a course name, a gate order and a choice of bodies set",
            "This game starts itself over when the visit begins, in rule 3",
            "This game carries 1 part under it, never built",
        ] {
            says(&report, Severity::Warning, needle);
        }
        assert!(
            !texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.contains("`plate_1` has")),
            "an area with nothing set is not warned of"
        );
    }

    /// Games that start each other over when the visit begins, in a round
    /// of three, are a loop to each of them; a chain that ends is none.
    #[test]
    fn games_starting_each_other_over_on_arrival_are_a_loop() {
        let mut record = garden();
        for (name, next) in [("A", "B"), ("B", "C"), ("C", "A"), ("D", "A")] {
            record.generators.insert(
                name.into(),
                game(vec![Rule::new(visit(), vec![start_over(next)])]),
            );
        }
        says(
            &check_game(&record, "B"),
            Severity::Warning,
            "games start each other over in a loop: `B` starts `C` over, which starts `A` over, \
             which starts `B` over.",
        );
        assert!(
            !texts(&check_game(&record, "D"), Severity::Warning)
                .iter()
                .any(|t| t.contains("loop")),
            "D starts the round but is not in it"
        );
    }

    /// Actions for a wrong step that never runs (a trigger that is not an
    /// order) start nothing (critic L2 of #2019): no loop of their own, and
    /// no timer counted as started.
    #[test]
    fn a_wrong_step_that_never_runs_starts_nothing() {
        let mut record = garden();
        let mut arrival = Rule::new(visit(), vec![]);
        arrival.wrong = vec![
            start_over("Idle"),
            RuleAction::StartTimer(StartTimerParts {
                timer: "Never".into(),
                ..Default::default()
            }),
        ];
        let waits = Rule::new(
            RuleTrigger::TimerRanOut(TimerParts {
                timer: "Never".into(),
                ..Default::default()
            }),
            vec![],
        );
        record
            .generators
            .insert("Idle".into(), game(vec![arrival, waits]));
        let report = check_game(&record, "Idle");
        assert!(
            !texts(&report, Severity::Warning)
                .iter()
                .any(|t| t.contains("loop")),
            "{report:#?}"
        );
        says(
            &report,
            Severity::Problem,
            "No rule of any game starts the timer \"Never\"",
        );
        says(
            &report,
            Severity::Warning,
            "The actions for a wrong step in rule 1 never run",
        );
    }

    /// An area named in a rule that never stands built on a placement of
    /// its own is warned of (critic L1 of #2019): one not placed, one placed
    /// only as scattered copies, and one placed whose area zone hangs under
    /// a part this build never builds.
    #[test]
    fn an_area_that_never_stands_is_warned_of() {
        let mut record = garden();
        let mut buried = Generator::default_cuboid();
        let mut never_built = Generator::from_kind(GeneratorKind::Unknown);
        never_built.children.push(area());
        buried.children.push(never_built);
        for (name, generator) in [("pool", area()), ("copies", area()), ("buried", buried)] {
            record.generators.insert(name.into(), generator);
        }
        record
            .placements
            .extend([scatter("copies"), absolute("buried")]);
        record.generators.insert(
            "Paths".into(),
            game(vec![Rule::new(
                entered(&["pool", "copies", "buried"], EnterMode::Any),
                vec![hide("garden_gate")],
            )]),
        );
        let report = check_game(&record, "Paths");
        assert!(report.is_ready(), "{report:#?}");
        for needle in [
            "`pool`, named as an area in rule 1, is not placed one by one in the world",
            "`copies`, named as an area in rule 1, is not placed one by one in the world",
            "`buried`, named as an area in rule 1, stands in the world, but none of its area \
             zones is built there",
        ] {
            says(&report, Severity::Warning, needle);
        }

        // Placed one by one, the area stands, and nothing is said of it.
        record.placements.push(at_x("pool", 50.0));
        assert!(
            !texts(&check_game(&record, "Paths"), Severity::Warning)
                .iter()
                .any(|t| t.contains("`pool`")),
            "a placed area is not warned of"
        );
    }

    /// An area belongs to no course: it needs no course name, takes no place
    /// in a course or its picker however its course is set, and its own
    /// check warns of what it ignores. Its positions are listed by name.
    #[test]
    fn an_area_belongs_to_no_course() {
        let mut record = good_course();
        record
            .generators
            .insert("pool".into(), zone("loop", ZoneRole::Area, 1));
        record.generators.insert("plate".into(), area());
        record.placements.push(at_x("pool", 80.0));
        assert_eq!(course_names(&record), ["loop"]);
        let course = check_course(&record, "loop", None);
        assert!(course.is_clear(), "{course:#?}");
        assert_eq!(
            course.summary.as_deref(),
            Some("1 start, 2 gates, 1 finish")
        );
        // It runs as an area (#2020), in no course.
        let roster = PlayRoster::of(&record);
        assert!(roster.is_active(4, &[]), "in the roster as an area");
        assert_eq!(roster.area_count(), 1);
        assert!(!renumber_gates(&mut record.clone(), "loop"));

        let pool = check_zone(&record, &PieceAt::new("pool", vec![]), None);
        assert!(pool.is_ready(), "{pool:#?}");
        assert_eq!(pool.name, "");
        says(
            &pool,
            Severity::Warning,
            "This area has a course name set, which an area ignores",
        );
        let plate = check_zone(&record, &PieceAt::new("plate", vec![]), None);
        assert!(plate.is_ready(), "no course is no problem: {plate:#?}");
        says(&plate, Severity::Warning, "not placed in the world yet");

        let spots = area_spots(&record, None);
        assert_eq!(
            spots,
            [
                AreaSpot {
                    name: "plate".into(),
                    at: vec![],
                },
                AreaSpot {
                    name: "pool".into(),
                    at: vec![Vec3::new(80.0, 2.0, 0.0)],
                },
            ]
        );
    }

    // -----------------------------------------------------------------
    // Round 3's findings and the panel's lists (#2021)
    // -----------------------------------------------------------------

    fn found(hunt: &str) -> RuleTrigger {
        RuleTrigger::PieceFound(HuntParts {
            hunt: hunt.into(),
            ..Default::default()
        })
    }

    fn completed(hunt: &str) -> RuleTrigger {
        RuleTrigger::HuntCompleted(HuntParts {
            hunt: hunt.into(),
            ..Default::default()
        })
    }

    /// A hunt's only piece hidden as the visit begins and shown when that
    /// hunt is completed can never be found: a problem of the game hiding
    /// it. Shown when a piece of a hunt is found, it can be found only
    /// while another piece of the hunt shows.
    #[test]
    fn a_token_shown_only_by_its_own_hunt_can_never_be_found() {
        let needle = "can never be found";
        let mut record = record(
            vec![
                (
                    "Vault",
                    game(vec![
                        Rule::new(visit(), vec![hide("relic")]),
                        Rule::new(completed("Relics"), vec![show("relic")]),
                    ]),
                ),
                ("relic", token("Relics")),
            ],
            vec![at_x("relic", 0.0)],
        );
        let report = check_game(&record, "Vault");
        says(&report, Severity::Problem, needle);
        says(
            &report,
            Severity::Problem,
            "`relic`, a piece of the hunt \"Relics\"",
        );
        assert_eq!(
            unfindable_tokens(
                &record,
                &crate::play::rules::hidden_when_the_visit_begins(&record)
            ),
            [("relic".to_owned(), "Relics".to_owned())]
        );

        // Shown when a piece is found, with no other piece to find first:
        // still never.
        let GeneratorKind::Rules(vault) = &mut record.generators.get_mut("Vault").unwrap().kind
        else {
            unreachable!()
        };
        vault.rules[1].when = found("Relics");
        says(&check_game(&record, "Vault"), Severity::Problem, needle);

        // Another piece of the hunt in sight: found, it shows the relic.
        record.generators.insert("coin".into(), token("Relics"));
        record.placements.push(at_x("coin", 5.0));
        let report = check_game(&record, "Vault");
        assert!(
            !texts(&report, Severity::Problem)
                .iter()
                .any(|t| t.contains(needle))
        );

        // Shown by anything else - a plate entered - it can be found.
        let mut record = garden();
        let GeneratorKind::Rules(garden) = &mut record.generators.get_mut("Garden").unwrap().kind
        else {
            unreachable!()
        };
        garden.rules[1].when = completed("Golden");
        says(&check_game(&record, "Garden"), Severity::Problem, needle);
        garden_shows_on_entry(&mut record);
        let report = check_game(&record, "Garden");
        assert!(
            !texts(&report, Severity::Problem)
                .iter()
                .any(|t| t.contains(needle))
        );
    }

    /// The garden's golden seed shown when a plate is entered too.
    fn garden_shows_on_entry(record: &mut RoomRecord) {
        record.generators.insert("plate".into(), area());
        record.placements.push(at_x("plate", 30.0));
        let GeneratorKind::Rules(garden) = &mut record.generators.get_mut("Garden").unwrap().kind
        else {
            unreachable!()
        };
        garden.rules.push(Rule::new(
            entered(&["plate"], EnterMode::Any),
            vec![show("golden_seed")],
        ));
    }

    /// A move when the visit begins moves only on a start over: a warning
    /// saying so, for a move to an area and a move back to a gate alike.
    #[test]
    fn a_move_when_the_visit_begins_is_warned_of() {
        let needle = "moves the visitor only when the game is started over";
        let mut record = garden();
        record.generators.insert("plate".into(), area());
        record.placements.push(at_x("plate", 30.0));
        assert!(
            !check_game(&record, "Garden")
                .findings
                .iter()
                .any(|f| f.text.contains(needle))
        );
        for action in [
            RuleAction::MoveTo(AreaParts {
                area: "plate".into(),
                ..Default::default()
            }),
            RuleAction::BackToGate(CourseParts::default()),
        ] {
            let mut record = record.clone();
            let GeneratorKind::Rules(garden) =
                &mut record.generators.get_mut("Garden").unwrap().kind
            else {
                unreachable!()
            };
            garden.rules[0].then.push(action);
            says(&check_game(&record, "Garden"), Severity::Warning, needle);
            says(
                &check_game(&record, "Garden"),
                Severity::Warning,
                "in rule 1",
            );
        }
    }

    /// A piece's water goes with it, so a piece holding some is no warning;
    /// the land hidden keeps its ground and its lakes (#2023), which is.
    #[test]
    fn the_land_hidden_is_warned_of_and_a_piece_with_water_is_not() {
        use crate::ui::room::construct::make_default_for_kind;
        let mut record = garden();
        let before = check_game(&record, "Garden");
        let gate = record.generators.get_mut("garden_gate").unwrap();
        gate.children
            .push(Generator::from_kind(make_default_for_kind("Water")));
        assert_eq!(check_game(&record, "Garden"), before);

        let land = Generator::from_kind(make_default_for_kind("Terrain"));
        record.generators.insert("garden_gate".into(), land);
        says(
            &check_game(&record, "Garden"),
            Severity::Warning,
            "`garden_gate`, shown or hidden in rule 2, is the world's land",
        );
    }

    /// The panel's lists: the world's areas, hunts, courses, the timers its
    /// games start, its games, and its items, those placed one by one first.
    /// A game nested in an item never runs, so it is no game to start over
    /// and its timers never start; and a game is no piece to show or hide
    /// (#2021 critic L9).
    #[test]
    fn a_games_choices_are_the_worlds() {
        let mut record = garden();
        record.generators.insert("plate".into(), area());
        let mut unplaced = Generator::default_cuboid();
        unplaced.children.push(game(vec![Rule::new(
            RuleTrigger::VisitBegan(NoParts::default()),
            vec![RuleAction::StartTimer(StartTimerParts {
                timer: "Nested".into(),
                ..Default::default()
            })],
        )]));
        record.generators.insert("unplaced".into(), unplaced);
        let GeneratorKind::Rules(garden) = &mut record.generators.get_mut("Garden").unwrap().kind
        else {
            unreachable!()
        };
        garden.rules[0]
            .then
            .push(RuleAction::StartTimer(StartTimerParts {
                timer: "Escape".into(),
                ..Default::default()
            }));
        let choices = GameChoices::of(&record);
        assert_eq!(choices.areas, ["plate"]);
        assert_eq!(choices.hunts, ["Golden", "Seeds"]);
        assert_eq!(choices.timers, ["Escape"], "not the nested game's");
        assert_eq!(choices.games, ["Garden"], "not the item holding one");
        assert_eq!(
            choices.pieces,
            ["garden_gate", "golden_seed", "seed", "plate", "unplaced"],
            "no game among them"
        );
        assert_eq!(choices.placed, 3);
    }

    /// The Tower escape in docs/agent/building.md is a game this build
    /// knows all of, and its plate an area: an agent copying it gets what
    /// the page says, not an inert game.
    #[test]
    fn the_games_example_in_the_agent_docs_decodes_whole() {
        const DOC: &str = include_str!("../../docs/agent/building.md");
        let json_of = |name: &str| -> Generator {
            let head = format!("A room set /generators/{name} '");
            let start = DOC
                .find(&head)
                .unwrap_or_else(|| panic!("{name} in the docs"))
                + head.len();
            let end = start + DOC[start..].find("'\n").expect("the closing quote");
            serde_json::from_str(&DOC[start..end]).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let GeneratorKind::Zone(plate) = json_of("plate_1").kind else {
            panic!("the plate is a zone");
        };
        assert!(plate.is_area() && !plate.is_inert(), "{plate:?}");
        let GeneratorKind::Rules(tower) = json_of("Tower").kind else {
            panic!("the Tower is a game");
        };
        assert!(!tower.is_inert(), "{:?}", tower.unknowns());
        assert_eq!(tower.rules.len(), 3);
    }
}
