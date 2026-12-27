//! What the tests of the game ask of the seeded worlds beside their build.

/// The generator name the seeder wires each building of `plan` under
/// (`overlands_worlds::room::build`), with the catalogue entry it was
/// built from: a cluster's landmark, its secondaries and its props, a
/// prop slug sharing one generator.
pub fn settlement_names(plan: &crate::SettlementPlan) -> Vec<(String, &'static str)> {
    let mut names = Vec::new();
    for (ci, cluster) in plan.clusters.iter().enumerate() {
        if let Some(landmark) = &cluster.landmark {
            let name = match ci {
                0 => "landmark".to_string(),
                _ => format!("landmark_{ci}"),
            };
            names.push((name, landmark.slug));
        }
        for (i, member) in cluster.secondaries.iter().enumerate() {
            let name = match ci {
                0 => format!("settlement_secondary_{i}"),
                _ => format!("settlement_c{ci}_secondary_{i}"),
            };
            names.push((name, member.slug));
        }
        for member in &cluster.props {
            names.push((format!("settlement_prop_{}", member.slug), member.slug));
        }
    }
    names.sort();
    names.dedup();
    names
}
