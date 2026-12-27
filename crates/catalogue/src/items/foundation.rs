//! The catalogue held to the rule of [`overlands_records::foundation`]: how deep each piece's own foundation goes, and
//! whether that is deep enough.

use crate::StructureRole;
use crate::pds::Generator;

use crate::measure;
pub(in crate::items) use overlands_records::foundation::required_depth_expr;
pub use overlands_records::foundation::{
    FOOTPRINT_DROP_RATIO, is_settlement_structure, required_depth,
};

/// How far below its own origin a built entry's solid geometry actually
/// reaches. `0.0` for an entry that sits entirely at or above grade.
pub fn buried_depth(built: &Generator) -> f32 {
    measure::solids(built)
        .iter()
        .map(|s| s.bounds.min.y)
        .fold(0.0_f32, f32::min)
        .abs()
}

/// One entry's standing against the rule.
#[derive(Clone, Debug)]
pub struct FoundationReport {
    pub slug: &'static str,
    pub role: StructureRole,
    pub clearance: f32,
    pub required: f32,
    pub actual: f32,
}

impl FoundationReport {
    pub fn shortfall(&self) -> f32 {
        (self.required - self.actual).max(0.0)
    }

    pub fn passes(&self) -> bool {
        // A centimetre of tolerance forgives float drift in the mesher,
        // not a plinth that is genuinely too shallow.
        self.actual >= self.required - 0.01
    }
}

/// Measure every settlement-placeable entry against the rule.
pub fn audit() -> Vec<FoundationReport> {
    crate::ENTRIES
        .iter()
        .filter(|e| is_settlement_structure(**e))
        .map(|e| {
            let clearance = e.footprint().clearance;
            FoundationReport {
                slug: e.slug(),
                role: e.role(),
                clearance,
                required: required_depth(clearance),
                actual: buried_depth(&e.build("did:plc:foundationaudit")),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::util::{cuboid_tapered, foundation_block, id_quat, prim, solid};
    use crate::pds::SovereignMaterialSettings;

    #[test]
    fn buried_depth_reads_the_plinth_it_is_given() {
        let mut root = foundation_block(4.0, 4.0, [0.0, 0.0], 3.0);
        root.children.push(prim(
            solid(cuboid_tapered(
                [4.0, 2.0, 4.0],
                0.0,
                SovereignMaterialSettings::default(),
            )),
            [0.0, 1.0, 0.0],
            id_quat(),
        ));
        // `foundation_block` puts its underside at -depth.
        assert!(
            (buried_depth(&root) - 3.0).abs() < 0.02,
            "{}",
            buried_depth(&root)
        );
    }

    /// Every shipped building reaches deep enough for the ground it
    /// gets dropped on (#1009).
    ///
    /// The one that matters. Before this rule, 197 of 201 settlement
    /// buildings were too shallow for their own footprint and two thirds
    /// carried no plinth at all, so on any slope the downhill edge stood
    /// clear of the ground. Adding a building without a footing re-opens
    /// that, and this says so by name.
    #[test]
    fn every_shipped_building_is_founded_deep_enough() {
        let rows = audit();
        assert!(
            rows.len() >= 150,
            "only {} settlement buildings found - registry slipped?",
            rows.len()
        );
        let bad: Vec<String> = rows
            .iter()
            .filter(|r| !r.passes())
            .map(|r| {
                format!(
                    "{} ({:?}, clearance {:.1}) reaches {:.2} m, needs {:.2} m",
                    r.slug, r.role, r.clearance, r.actual, r.required
                )
            })
            .collect();
        assert!(
            bad.is_empty(),
            "{} building(s) are too shallow for their footprint:\n  {}\n\
             Give each a `util::footing(..)` sized to its own base, or \
             `footing_disc` for a round one. Run \
             `cargo run --bin render -- --foundation-audit` for the table.",
            bad.len(),
            bad.join("\n  ")
        );
    }

    #[test]
    fn a_structure_sitting_on_grade_reads_as_zero() {
        let above = prim(
            solid(cuboid_tapered(
                [2.0, 2.0, 2.0],
                0.0,
                SovereignMaterialSettings::default(),
            )),
            [0.0, 1.0, 0.0],
            id_quat(),
        );
        assert!(buried_depth(&above) < 0.01);
    }
}
