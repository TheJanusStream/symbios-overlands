//! What the grammars of one body or one world may cost to draw, counted
//! before anything is meshed (#2069).
//!
//! A record says how a plant or a building grows, not how big it gets: 285
//! bytes of L-system, inside every limit of the sanitiser, grow into 5.7
//! million triangles and stop every client that sees them for over a minute. A
//! peer's body is built on the frame, in one go, so whoever wears such a
//! thing stops the people beside them; a world with it stops its visitors.
//!
//! So a grammar is counted once it is derived and before it is meshed, and
//! one that is over what is left of its budget is drawn plainer: first with
//! fewer sides to its branches, then with fewer steps of growth, and last as
//! a plain box. A Shape grammar has no steps to take away, so it goes from
//! fewer sides to the box. The record is not touched, and its maker is told,
//! once in the log and at the grammar in the editor.
//!
//! The budgets stand well above everything that exists - the catalogue, the
//! seeded bodies and worlds, and the saved worlds they were measured on -
//! which `nothing_that_exists_is_near_its_budget` holds, so nothing real
//! looks different for them.
//!
//! **Who shares a budget** ([`Scope`]). A body's nodes share one, each worn
//! thing has a smaller one of its own, and a world's generators share one,
//! each counted once however often it stands: copies share their meshes, and
//! how many of them may stand is another bound
//! ([`MAX_ROOM_ENTITIES`](super::compile::MAX_ROOM_ENTITIES)).

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use super::compile::SpawnCtx;

/// What one body's grammars may cost together, in [`Cost`] units: about a
/// second of meshing on a desktop at 4 us a triangle, most of which went to
/// tangents and is less since #2067. The dearest of 3,000
/// seeds' craft costs 26,000, and the dearest building of the Catalogue, which
/// anyone may put on their craft, 138,000.
pub(crate) const BODY_BUDGET: u64 = 300_000;

/// What one worn thing's grammars may cost: a body wears at most sixteen.
/// Nothing the Catalogue has to wear holds a grammar at all.
pub(crate) const WORN_BUDGET: u64 = 25_000;

/// What a world's grammars may cost together. The dearest of 200 seeded
/// worlds costs 480,000, and of the saved ones 1,140,000.
pub(crate) const WORLD_BUDGET: u64 = 4_000_000;

/// What one grammar of a world may cost: one node is built on one frame,
/// however thinly the rest of the world is sliced. The dearest one is
/// 116,000, and the dearest template of an instance set 49,000.
pub(crate) const WORLD_GRAMMAR_BUDGET: u64 = 500_000;

/// How many symbols an L-system may rewrite for the price of a triangle.
/// Rewriting a plain one takes 13 ns, a three-hundredth of meshing a
/// triangle, and one with sums in it several times that; so a grammar that
/// grows a million symbols and draws none of them is not free either.
pub(crate) const SYMBOLS_PER_UNIT: u64 = 32;

/// The least a Shape terminal is counted as, in triangles: a box's, as each
/// one is an entity, a draw and a mesh key whatever it shows.
pub(crate) const TERMINAL_UNITS: u64 = 12;

/// The triangles of the plain box a grammar is drawn as when nothing of it
/// fits.
pub(crate) const STAND_IN_UNITS: u64 = 12;

/// What a grammar costs, in triangles or the like of them.
pub(crate) type Cost = u64;

/// Whose budget a grammar draws on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The nodes of one body.
    Body,
    /// The nodes of one worn thing.
    Worn,
    /// The generators a world places.
    World,
    /// A tree on its own: an instance set's template, or an item preview.
    /// Bounded as one of a world's grammars is, all its nodes together.
    Alone,
}

impl Scope {
    /// What its grammars may cost together, and one of them alone.
    fn budget(self) -> (Cost, Cost) {
        match self {
            Scope::Body => (BODY_BUDGET, BODY_BUDGET),
            Scope::Worn => (WORN_BUDGET, WORN_BUDGET),
            Scope::World => (WORLD_BUDGET, WORLD_GRAMMAR_BUDGET),
            Scope::Alone => (WORLD_GRAMMAR_BUDGET, WORLD_GRAMMAR_BUDGET),
        }
    }

    /// The whole, for a sentence to its maker.
    fn noun(self) -> &'static str {
        match self {
            Scope::Body => "body",
            Scope::Worn => "worn thing",
            Scope::World => "world",
            Scope::Alone => "thing",
        }
    }
}

/// How a grammar was made to fit, where it was not drawn as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reduced {
    /// Drawn with `sides` to a branch or a column, not `of`.
    Sides { sides: u32, of: u32 },
    /// Grown `steps` steps, not `of`, and with so many sides.
    Steps { steps: u32, of: u32, sides: u32 },
    /// Drawn as a plain box.
    StandIn,
}

impl Reduced {
    /// What the maker reads, in the editor and the log.
    pub(crate) fn sentence(&self, scope: Scope) -> String {
        let whole = scope.noun();
        let drawn = match self {
            Reduced::Sides { sides, of } => {
                format!("drawn with {sides} sides instead of {of}")
            }
            Reduced::Steps { steps, of, sides } => {
                format!("grown {steps} of its {of} iterations, with {sides} sides")
            }
            Reduced::StandIn => String::from("drawn as a plain box"),
        };
        format!(
            "too much to draw for one {whole}, so everybody sees it {drawn}. Fewer iterations, \
             a lower resolution or fewer pieces bring all of it back"
        )
    }
}

/// How a drawn grammar was paid for, kept with its cached meshes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Paid {
    /// What it cost as it is drawn.
    pub cost: Cost,
    /// What it was allowed when it was built.
    pub given: Cost,
    /// How it was made to fit, if it had to be.
    pub reduced: Option<Reduced>,
}

impl Paid {
    /// Whether building it again with `allowed` would draw the same: it still
    /// fits, and where it was reduced there is no more room than there was.
    pub(crate) fn still_holds(&self, allowed: Cost) -> bool {
        self.cost <= allowed && (self.reduced.is_none() || allowed <= self.given)
    }
}

/// One grammar's entry.
struct Entry {
    /// The key of the node, to tell what is no longer drawn.
    node: String,
    root: u64,
    cost: Cost,
}

/// What the grammars being drawn cost, by who shares a budget.
///
/// Kept in the Shape cache, which already keeps the other count a world's
/// compile runs by ([`room_drawn`](super::shape::ShapeMeshCache)) and is told
/// when one starts over.
#[derive(Default)]
pub(crate) struct GrammarLedger {
    /// By node and variant, hashed: a scattered copy looks itself up here.
    entries: HashMap<u64, Entry>,
    /// The sum of every root's entries. A world's all count under [`ROOM`].
    totals: HashMap<u64, Cost>,
    /// The roots whose log line has been written.
    told: HashSet<u64>,
}

/// The root every generator of a world counts under.
const ROOM: &str = "";

fn hashed(parts: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    hasher.finish()
}

impl GrammarLedger {
    /// Forget everything: a logout.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Everything drawn under `root` is about to be drawn anew: a body's
    /// spawn, or, for a world, a compile of all its placements.
    pub(crate) fn restart(&mut self, root: &str) {
        let root = hashed(root);
        if self.totals.remove(&root).is_some() {
            self.entries.retain(|_, entry| entry.root != root);
        }
    }

    /// [`Self::restart`] for the world itself.
    pub(crate) fn restart_room(&mut self) {
        self.restart(ROOM);
        self.told.remove(&hashed(ROOM));
    }

    /// Drop the entries of the world's nodes that `alive` no longer knows.
    fn prune_room(&mut self, alive: impl Fn(&str) -> bool) {
        let room = hashed(ROOM);
        let mut gone = 0;
        self.entries.retain(|_, entry| {
            let kept = entry.root != room || alive(&entry.node);
            if !kept {
                gone += entry.cost;
            }
            kept
        });
        if let Some(total) = self.totals.get_mut(&room) {
            *total -= gone;
        }
    }

    /// What the grammar `key` may cost: what the others under its root have
    /// left, and no more than one alone may.
    fn allowance(&self, at: &Account<'_>) -> Cost {
        let (whole, one) = at.scope.budget();
        let own = self.entries.get(&at.key).map_or(0, |entry| entry.cost);
        let spent = self.totals.get(&hashed(at.root)).copied().unwrap_or(0) - own;
        one.min(whole.saturating_sub(spent))
    }

    /// The grammar `at` is drawn, for `cost`.
    pub(crate) fn charge(&mut self, at: &Account<'_>, cost: Cost) {
        if let Some(entry) = self.entries.get(&at.key)
            && entry.cost == cost
        {
            return;
        }
        let root = hashed(at.root);
        let before = self
            .entries
            .insert(
                at.key,
                Entry {
                    node: at.node.to_owned(),
                    root,
                    cost,
                },
            )
            .map_or(0, |entry| entry.cost);
        let total = self.totals.entry(root).or_default();
        *total = *total - before + cost;
    }

    /// Whether the log is still to be told that something under `at`'s root
    /// is drawn plainer than written: once, however many nodes are.
    pub(crate) fn tell(&mut self, at: &Account<'_>) -> bool {
        self.told.insert(hashed(at.root))
    }
}

/// Where one grammar is counted.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Account<'a> {
    pub scope: Scope,
    /// Who shares the budget: a tree's cache root, or [`ROOM`].
    root: &'a str,
    node: &'a str,
    key: u64,
}

impl<'a> Account<'a> {
    /// The account of the node keyed `node`, `depth` children below its
    /// root, drawn as `variant`.
    pub(crate) fn of(
        ctx: &SpawnCtx<'_, '_, '_, '_, '_>,
        node: &'a str,
        depth: usize,
        variant: u64,
    ) -> Self {
        let scope = if !ctx.avatar_mode {
            Scope::World
        } else if ctx.weathers || !ctx.lights {
            // An instance set's template is drawn as the world's parts are,
            // and an item preview without its lights; no body is either.
            Scope::Alone
        } else if ctx.light_owner.prop.is_some() {
            Scope::Worn
        } else {
            Scope::Body
        };
        let root = if scope == Scope::World {
            ROOM
        } else {
            root_of(node, depth)
        };
        Self {
            scope,
            root,
            node,
            key: hashed((node, variant)),
        }
    }

    /// What it may cost now.
    ///
    /// A world edited for an hour leaves entries of what it no longer draws,
    /// as only a full compile starts the count over; they are looked for
    /// when they would cost this grammar something.
    pub(crate) fn allowance(&self, ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>) -> Cost {
        let (_, one) = self.scope.budget();
        let ledger = &mut ctx.shape_mesh_cache.grammars;
        let allowed = ledger.allowance(self);
        if allowed < one && self.scope == Scope::World {
            let record = ctx.record;
            ledger.prune_room(|node| draws(record, node));
            return ledger.allowance(self);
        }
        allowed
    }
}

/// The key of the root `depth` children above `node`: `synthetic_cache_key`
/// read the other way.
fn root_of(node: &str, depth: usize) -> &str {
    let mut root = node;
    for _ in 0..depth {
        root = root.rsplit_once('/').map_or(root, |(above, _)| above);
    }
    root
}

/// Whether `record` still places the grammar node keyed `node`.
fn draws(record: &crate::pds::RoomRecord, node: &str) -> bool {
    // No generator's name holds a `/`.
    let mut path = node.split('/');
    let Some(root) = path.next() else {
        return false;
    };
    let Some(mut at) = record.generators.get(root) else {
        return false;
    };
    for step in path {
        let Some(child) = step.parse().ok().and_then(|i: usize| at.children.get(i)) else {
            return false;
        };
        at = child;
    }
    matches!(
        at.kind,
        crate::pds::GeneratorKind::LSystem { .. } | crate::pds::GeneratorKind::Shape { .. }
    ) && record
        .placements
        .iter()
        .any(|placement| placement.generator_ref() == Some(root))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::pds::{Generator, GeneratorKind, GrammarParams, Placement, RoomRecord};

    /// What `kind` costs drawn as it is written, or `None` for a node that is
    /// no grammar, or one that draws nothing.
    pub(crate) fn whole_cost(
        kind: &GeneratorKind,
        seed: Option<u64>,
        params: Option<&GrammarParams>,
    ) -> Option<Cost> {
        match kind {
            GeneratorKind::LSystem { .. } => super::super::lsystem::whole_cost(kind),
            GeneratorKind::Shape { .. } => super::super::shape::whole_cost(kind, seed, params),
            _ => None,
        }
    }

    /// Every grammar of a tree with its path, as it is written.
    fn costs(
        tree: &Generator,
        path: &str,
        seed: Option<u64>,
        params: Option<&GrammarParams>,
        out: &mut Vec<(String, Cost)>,
    ) {
        if let Some(cost) = whole_cost(&tree.kind, seed, params) {
            out.push((path.to_owned(), cost));
        }
        for (i, child) in tree.children.iter().enumerate() {
            costs(child, &format!("{path}/{i}"), seed, params, out);
        }
    }

    fn tree_costs(tree: &Generator) -> (Cost, Cost) {
        let mut out = Vec::new();
        costs(tree, "", None, None, &mut out);
        (
            out.iter().map(|(_, cost)| cost).sum(),
            out.iter().map(|(_, cost)| *cost).max().unwrap_or(0),
        )
    }

    /// What a world's grammars cost, each variant once: together, the
    /// dearest one, and the dearest template of its instance sets.
    fn world_costs(record: &RoomRecord) -> (Cost, Cost, Cost) {
        let mut seen: HashMap<(String, u64), Cost> = HashMap::new();
        let mut template = 0;
        for placement in &record.placements {
            let Some(name) = placement.generator_ref() else {
                continue;
            };
            let Some(tree) = record.generators.get(name) else {
                continue;
            };
            if let Placement::Instances { variants, .. } = placement {
                let own = [crate::pds::InstanceVariant::default()];
                let variants = if variants.is_empty() {
                    &own[..]
                } else {
                    variants
                };
                for variant in variants {
                    let mut out = Vec::new();
                    costs(tree, name, variant.seed, Some(&variant.params), &mut out);
                    template = template.max(out.iter().map(|(_, cost)| cost).sum());
                }
                continue;
            }
            let (seed, params) = (placement.shape_seed(), placement.shape_params());
            let variant = hashed((
                seed,
                params.map(|p| p.wire().map(|(n, v)| (n.to_owned(), v)).collect::<Vec<_>>()),
            ));
            if seen.contains_key(&(name.to_owned(), variant)) {
                continue;
            }
            let mut out = vec![(name.to_owned(), 0)];
            costs(tree, name, seed, params, &mut out);
            for (path, cost) in out {
                // The root's own entry stands even when it is no grammar, so
                // that a tree is walked once.
                let at = seen.entry((path, variant)).or_default();
                *at = (*at).max(cost);
            }
        }
        (
            seen.values().sum(),
            seen.values().copied().max().unwrap_or(0),
            template,
        )
    }

    /// The account of a node, as [`Account::of`] makes it.
    fn account<'a>(scope: Scope, root: &'a str, node: &'a str) -> Account<'a> {
        Account {
            scope,
            root,
            node,
            key: hashed((node, 0u64)),
        }
    }

    /// A body's grammars share one budget, however many nodes they are cut
    /// into; another body's has its own, and a body built anew starts over.
    #[test]
    fn the_nodes_of_a_body_share_one_budget() {
        let mut ledger = GrammarLedger::default();
        let first = account(Scope::Body, "body", "body/0");
        let second = account(Scope::Body, "body", "body/1");
        let other = account(Scope::Body, "other", "other/0");
        assert_eq!(ledger.allowance(&first), BODY_BUDGET);
        ledger.charge(&first, BODY_BUDGET - 100);
        assert_eq!(ledger.allowance(&second), 100);
        assert_eq!(ledger.allowance(&first), BODY_BUDGET, "its own is its own");
        assert_eq!(ledger.allowance(&other), BODY_BUDGET);
        // Drawn again for less, it gives back.
        ledger.charge(&first, 1000);
        assert_eq!(ledger.allowance(&second), BODY_BUDGET - 1000);
        ledger.charge(&second, 500);
        ledger.restart("body");
        assert_eq!(ledger.allowance(&first), BODY_BUDGET);
        assert_eq!(ledger.allowance(&second), BODY_BUDGET);
    }

    /// No one grammar of a world may take all of it, and what is no longer
    /// drawn is given back.
    #[test]
    fn a_world_gives_back_what_it_no_longer_draws() {
        let mut ledger = GrammarLedger::default();
        let tree = account(Scope::World, ROOM, "tree");
        let gone = account(Scope::World, ROOM, "gone");
        assert_eq!(ledger.allowance(&tree), WORLD_GRAMMAR_BUDGET);
        ledger.charge(&gone, WORLD_BUDGET - 10);
        assert_eq!(ledger.allowance(&tree), 10);
        ledger.prune_room(|node| node != "gone");
        assert_eq!(ledger.allowance(&tree), WORLD_GRAMMAR_BUDGET);
        ledger.charge(&tree, 1000);
        ledger.restart_room();
        assert!(ledger.entries.is_empty());
    }

    /// The log hears of one body or one world once, however many of its
    /// nodes are drawn plainer.
    #[test]
    fn the_log_is_told_once() {
        let mut ledger = GrammarLedger::default();
        assert!(ledger.tell(&account(Scope::Body, "body", "body/0")));
        assert!(!ledger.tell(&account(Scope::Body, "body", "body/1")));
        assert!(ledger.tell(&account(Scope::Body, "other", "other/0")));
        ledger.restart("body");
        assert!(
            !ledger.tell(&account(Scope::Body, "body", "body/0")),
            "a body rebuilt every other second would fill the log"
        );
    }

    /// What was reduced is kept as it is while there is no more room for it,
    /// and what was whole while it still fits.
    #[test]
    fn a_drawn_grammar_holds_until_its_room_changes_what_it_would_draw() {
        let whole = Paid {
            cost: 100,
            given: 500,
            reduced: None,
        };
        assert!(whole.still_holds(100));
        assert!(whole.still_holds(5000));
        assert!(!whole.still_holds(99));
        let reduced = Paid {
            cost: 100,
            given: 120,
            reduced: Some(Reduced::StandIn),
        };
        assert!(reduced.still_holds(110));
        assert!(reduced.still_holds(120));
        assert!(!reduced.still_holds(121), "there is room for more of it");
    }

    #[test]
    fn the_root_of_a_node_is_its_trees() {
        assert_eq!(root_of("avatar:did/3/0", 2), "avatar:did");
        assert_eq!(root_of("avatar:did", 0), "avatar:did");
    }

    /// What its maker reads says what happened and what to do.
    #[test]
    fn a_maker_reads_what_became_of_their_grammar() {
        let sides = Reduced::Sides { sides: 6, of: 32 }.sentence(Scope::Body);
        assert!(sides.contains("one body"), "{sides}");
        assert!(sides.contains("6 sides instead of 32"), "{sides}");
        assert!(sides.contains("Fewer iterations"), "{sides}");
    }

    /// **Nothing that exists looks different for the budgets** (#2069): every
    /// item of the Catalogue, on a body or in a world, the seeded bodies and
    /// the seeded worlds come to no more than half of theirs.
    #[test]
    fn nothing_that_exists_is_near_its_budget() {
        for entry in crate::catalogue::ENTRIES {
            let (sum, one) = tree_costs(&entry.build("did:plc:budget"));
            let slug = entry.slug();
            assert!(2 * one <= WORLD_GRAMMAR_BUDGET, "{slug}: one costs {one}");
            assert!(2 * sum <= BODY_BUDGET, "{slug} costs a body {sum}");
            if entry.wear_socket().is_some() {
                assert!(2 * sum <= WORN_BUDGET, "{slug} costs its wearer {sum}");
            }
        }
        for seed in 0..200 {
            let record = crate::pds::AvatarRecord::default_for_seed(seed);
            let Some(body) = record.body.visuals() else {
                continue;
            };
            let (sum, _) = tree_costs(body);
            assert!(
                2 * sum <= BODY_BUDGET,
                "the body of seed {seed} costs {sum}"
            );
        }
        for entry in &crate::catalogue::worlds::WORLDS {
            let (_, record) = entry.build("did:plc:budget").expect("builds");
            let (sum, one, template) = world_costs(&record);
            let slug = entry.slug;
            assert!(2 * sum <= WORLD_BUDGET, "{slug} costs {sum}");
            assert!(2 * one <= WORLD_GRAMMAR_BUDGET, "{slug}: one costs {one}");
            assert!(
                2 * template <= WORLD_GRAMMAR_BUDGET,
                "{slug}: a template costs {template}"
            );
        }
    }

    /// What the numbers above were chosen from. Prints the dearest of
    /// everything; `OVERLANDS_SAVED_WORLDS` may name a folder of saved room
    /// records to count as well.
    ///
    /// `cargo test --lib what_the_grammars_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn what_the_grammars_cost() {
        let top = |what: &str, mut all: Vec<(String, Cost, Cost)>| {
            all.sort_by_key(|(_, sum, _)| std::cmp::Reverse(*sum));
            println!("{what}: {} counted", all.len());
            for (name, sum, one) in all.iter().take(8) {
                println!("  {sum:>9} together, {one:>9} the dearest  {name}");
            }
        };
        top(
            "catalogue",
            crate::catalogue::ENTRIES
                .iter()
                .map(|entry| {
                    let (sum, one) = tree_costs(&entry.build("did:plc:measure"));
                    (entry.slug().to_owned(), sum, one)
                })
                .collect(),
        );
        top(
            "seeded bodies",
            (0..3000u64)
                .filter_map(|seed| {
                    let record = crate::pds::AvatarRecord::default_for_seed(seed);
                    let (sum, one) = tree_costs(record.body.visuals()?);
                    Some((format!("seed {seed}"), sum, one))
                })
                .collect(),
        );
        let mut sets = Vec::new();
        let mut world = |name: String, record: &RoomRecord| {
            let (sum, one, template) = world_costs(record);
            sets.push((name.clone(), template, template));
            (name, sum, one)
        };
        let mut seeded = Vec::new();
        for seed in 0..200u64 {
            let record = RoomRecord::default_for_seed(seed, "did:plc:measure");
            seeded.push(world(format!("seed {seed}"), &record));
        }
        for entry in &crate::catalogue::worlds::WORLDS {
            let (_, record) = entry.build("did:plc:measure").expect("builds");
            seeded.push(world(entry.slug.to_owned(), &record));
        }
        top("seeded worlds", seeded);
        if let Some(folder) = std::env::var_os("OVERLANDS_SAVED_WORLDS") {
            let mut saved = Vec::new();
            for file in std::fs::read_dir(folder).expect("the folder of saved worlds") {
                let path = file.expect("a file").path();
                if path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("read");
                let mut record: RoomRecord = serde_json::from_str(&text).expect("a room record");
                record.sanitize();
                saved.push(world(path.display().to_string(), &record));
            }
            top("saved worlds", saved);
        }
        top("instance sets' templates", sets);
    }
}
