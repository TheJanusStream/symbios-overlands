//! #2074: every gateway of the catalogue can be walked into - a person at the
//! head of the path to it, the W key held, over the gate's own steps and
//! threshold to its pane - and an open window stops them there.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::footing::Footing;
use super::footing_tests::person;
use super::sim::{BENCH_HZ, WalkBench};
use crate::catalogue::{StructureRole, entries};
use crate::mesher::solid_parts;
use crate::pds::{Generator, GeneratorKind};
use crate::world_builder::GatewayMarker;
use crate::world_builder::gateway::{AtGateway, HeldAt, HeldAtGateway};

/// How far a seeded world sinks its gate into the ground (m,
/// `overlands_worlds::room::build`).
const SUNK_M: f32 = 0.35;

/// The pane of `tree`, and where it stands under the tree's origin.
fn pane(tree: &Generator) -> Option<(GatewayMarker, Transform)> {
    fn find(node: &Generator, under: Transform) -> Option<(GatewayMarker, Transform)> {
        let at = under * Transform::from(&node.transform);
        if let GeneratorKind::Gateway { size } = &node.kind {
            let size = Vec3::from_array(size.0);
            return Some((GatewayMarker { size }, at));
        }
        node.children.iter().find_map(|child| find(child, at))
    }
    find(tree, Transform::IDENTITY)
}

/// `tree` stood `sunk` into the bench's floor, its pane 6 m ahead of the body
/// and its front toward it.
fn before_a_gate(tree: &Generator, sunk: f32) -> (WalkBench, HeldAt) {
    let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
    let (gateway, inside) = pane(tree).expect("a gateway has a pane");
    let turn = Quat::from_rotation_y(std::f32::consts::PI);
    let middle = turn * inside.translation;
    let gate = Transform::from_xyz(-middle.x, -sunk, -6.0 - middle.z).with_rotation(turn);
    for (at, collider) in solid_parts(tree) {
        bench
            .world_mut()
            .spawn((RigidBody::Static, collider, gate * at));
    }
    bench.step();
    let at = GlobalTransform::from(gate * inside);
    (bench, HeldAt { gateway, at })
}

/// Walk at the gate for ten seconds, or until the body is at the pane: where
/// it came to be, and whether it was ever on its way in.
fn walk_at(bench: &mut WalkBench, held: &HeldAt) -> (AtGateway, bool) {
    bench.hold(&[KeyCode::KeyW]);
    let mut on_the_way = false;
    let seen = |bench: &WalkBench| held.gateway.seen_from(&held.at, bench.position());
    for _ in 0..(10.0 * BENCH_HZ) as usize {
        bench.step();
        let at = seen(bench);
        on_the_way |= at.walking_in(bench.velocity());
        if at.distance() < 0.3 {
            break;
        }
    }
    (seen(bench), on_the_way)
}

/// The catalogue's gateways, as built.
fn gateways() -> Vec<(&'static str, Generator)> {
    let all: Vec<_> = entries()
        .iter()
        .filter(|entry| entry.role() == StructureRole::Gateway)
        .map(|entry| (entry.slug(), entry.build("did:plc:gatewayfit")))
        .collect();
    assert!(all.len() >= 33, "only {} gateways", all.len());
    all
}

/// Each of them, as a seeded world stands it and stood on level ground by
/// hand.
#[test]
fn every_gateway_can_be_walked_into() {
    let mut shut = Vec::new();
    for (name, tree) in gateways() {
        for sunk in [SUNK_M, 0.0] {
            let (mut bench, held) = before_a_gate(&tree, sunk);
            let (at, on_the_way) = walk_at(&mut bench, &held);
            println!(
                "{name:<28} sunk {sunk:.2}: {:.2} m from the pane, {:+.2} m up, counted {on_the_way}",
                at.distance(),
                bench.position().y - 0.9
            );
            if !on_the_way || at.distance() >= 0.3 {
                shut.push(format!(
                    "{name} sunk {sunk}: stopped {:.2} m short",
                    at.distance()
                ));
            }
        }
    }
    assert!(
        shut.is_empty(),
        "not to be walked into:\n  {}",
        shut.join("\n  ")
    );
}

/// The window open, a held key brings a walker and a runner to the pane and
/// not through it, and the way back is free.
#[test]
fn an_open_window_stops_the_walk_at_the_pane() {
    let (_, tree) = gateways().remove(0);
    for keys in [&[KeyCode::KeyW][..], &[KeyCode::KeyW, KeyCode::ShiftLeft]] {
        let (mut bench, held) = before_a_gate(&tree, SUNK_M);
        let seen = |bench: &WalkBench| held.gateway.seen_from(&held.at, bench.position());
        bench.hold(keys);
        while !seen(&bench).walking_in(bench.velocity()) {
            bench.step();
            assert!(bench.elapsed() < 10.0, "never on the way in");
        }
        bench.world_mut().insert_resource(HeldAtGateway(Some(held)));
        bench.run(4.0);
        let at = seen(&bench);
        assert!(at.ahead > 0.0, "went through: {at:?}");
        assert!(at.distance() < 0.6, "stopped far off: {at:?}");
        assert!(bench.velocity().length() < 0.05, "{:?}", bench.velocity());
        bench.hold(&[KeyCode::KeyS]);
        bench.run(1.5);
        assert!(seen(&bench).distance() > at.distance() + 1.0, "held back");
    }
}

/// Where the ground falls away before a gate its base is higher than a step.
/// Whoever comes at it at a slant is stopped by it, on a way that would miss
/// the pane: pushing on opens the window, and nothing before that does, nor
/// standing there afterwards.
#[test]
fn a_gateway_with_a_high_base_opens_to_whoever_pushes_at_it() {
    let gateway = GatewayMarker {
        size: Vec3::new(2.0, 3.0, 0.2),
    };
    for side in [-1.0f32, 1.0] {
        for keys in [&[KeyCode::KeyW][..], &[KeyCode::KeyW, KeyCode::ShiftLeft]] {
            let mut bench = WalkBench::standing(&person(), 0.0, 0.0);
            // Its front toward the body, turned by 45 degrees; the body's way
            // meets the line of the pane 1.5 m beside its middle.
            let turn = Quat::from_rotation_y(std::f32::consts::PI + side * 45f32.to_radians());
            let out = turn * Vec3::NEG_Z;
            let base = Vec3::new(0.0, 0.0, -5.0) - out * 1.5;
            bench.block(
                Transform::from_translation(base + Vec3::Y * 0.3).with_rotation(turn),
                Vec3::new(2.0, 0.3, 1.2),
            );
            let at = GlobalTransform::from(
                Transform::from_translation(base + Vec3::Y * 2.1).with_rotation(turn),
            );
            let opens = |bench: &mut WalkBench| {
                let body = bench.body();
                let pushes = bench
                    .world_mut()
                    .get::<Footing>(body)
                    .and_then(Footing::pushes);
                let seen = gateway.seen_from(&at, bench.position());
                (
                    seen.opens_to(bench.velocity(), pushes),
                    seen.walking_in(bench.velocity()),
                )
            };
            bench.hold(keys);
            let mut opened = None;
            for _ in 0..(6.0 * BENCH_HZ) as usize {
                bench.step();
                let (open, on_its_way) = opens(&mut bench);
                assert!(!on_its_way, "side {side}: the way was to miss the pane");
                if open {
                    opened = Some(bench.position());
                    break;
                }
            }
            let stood = opened
                .unwrap_or_else(|| panic!("side {side} {keys:?}: shut, at {}", bench.position()));
            assert!(stood.y < 1.0, "on the base: {stood}");
            bench.hold(&[]);
            bench.run(0.5);
            assert!(!opens(&mut bench).0, "standing there");
        }
    }
}
