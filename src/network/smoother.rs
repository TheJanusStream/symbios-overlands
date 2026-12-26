//! Per-peer transform playout: hands the buffered samples to the upstream
//! `bevy_symbios_multiuser::smoother` evaluator.
//!
//! When `LocalSettings::smooth_kinematics` is on we read the cubic-Hermite
//! interpolated playout via [`TransformBuffer::smoothed_at`]; when it's off
//! we snap straight to the most recent sample via
//! [`TransformBuffer::latest_snap`] for raw network-quality debugging.

use bevy::prelude::*;
use bevy_symbios_multiuser::prelude::*;

use crate::state::{LocalSettings, RemotePeer};

use super::SmootherConfigRes;
use super::presence::PeerResolve;

pub(super) fn smooth_remote_transforms(
    time: Res<Time>,
    settings: Res<LocalSettings>,
    cfg: Res<SmootherConfigRes>,
    mut peers: Query<(&mut Transform, &mut TransformBuffer, &mut PeerResolve), With<RemotePeer>>,
    mut metrics: ResMut<crate::diagnostics::MetricsRegistry>,
) {
    let now = time.elapsed_secs_f64();
    let mut smoothed_any = false;
    for (mut tf, mut buf, mut resolve) in peers.iter_mut() {
        let pose = if settings.smooth_kinematics {
            played_out(&mut buf, now, &cfg.0)
        } else {
            buf.latest_snap()
        };
        if let Some((position, rotation)) = pose {
            tf.translation = position;
            tf.rotation = rotation;
            smoothed_any = true;
            // The first pose is what makes a peer drawable at all (#1217
            // f329) - before it, the chassis is still at its spawn pose,
            // the map centre ten metres up, and `sync_mute_visibility`
            // (which runs immediately after this) keeps it hidden. Guarded
            // so a peer standing still does not flag the component every
            // frame.
            PeerResolve::mark_placed(&mut resolve);
        }
    }
    // Sample the jitter-buffer playout latency (E-4) while remote peers are
    // actually being played out. The upstream `TransformBuffer` doesn't expose a
    // played-out sample's age, so this records the configured `render_delay_secs`
    // (the delay the buffer deliberately introduces to absorb jitter) rather than
    // a measured per-peer staleness.
    if smoothed_any {
        crate::diagnostics::samplers::jitter_playout_latency_secs(
            &mut metrics,
            cfg.0.render_delay_secs,
        );
    }
}

/// Faster than this between two samples (m/s), and farther than so many metres,
/// nobody went: they were set there. Half again as fast as the fastest thing
/// here falls.
const NOBODY_GOES_M_S: f32 = 120.0;
const NOBODY_GOES_M: f32 = 2.0;

/// The buffer's playout, but for a peer that went through an opening or was set
/// down somewhere (#2101): there the history line is cut. Drawn through both
/// ends of such a jump, the peer slid across the region between two samples,
/// and overshot at both of them. Now it goes on to its last pose on this side
/// and then stands at its first on the other.
fn played_out(buf: &mut TransformBuffer, now: f64, cfg: &SmootherConfig) -> Option<(Vec3, Quat)> {
    let cursor = now - cfg.render_delay_secs;
    let cut_after = |samples: &std::collections::VecDeque<TransformSample>| {
        samples
            .iter()
            .zip(samples.iter().skip(1))
            .position(|(a, b)| {
                let far = a.position.distance(b.position);
                let long = (b.timestamp - a.timestamp).max(cfg.expected_send_interval_secs) as f32;
                far > NOBODY_GOES_M && far > NOBODY_GOES_M_S * long
            })
    };
    while let Some(last) = cut_after(&buf.samples) {
        if buf.samples[last + 1].timestamp > cursor {
            let mut before = TransformBuffer::default();
            before
                .samples
                .extend(buf.samples.iter().take(last + 1).copied());
            return before.smoothed_at(now, cfg);
        }
        // Over there already: this side is over.
        buf.samples.drain(..=last);
    }
    buf.smoothed_at(now, cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A peer that walks through an opening 60 m off is drawn on this side of
    /// it or on that, going at its own pace, and never on the way between.
    #[test]
    fn a_peer_that_crosses_over_is_never_drawn_on_the_way() {
        let cfg = SmootherConfig::default();
        let step = cfg.expected_send_interval_secs;
        let mut buf = TransformBuffer::default();
        let pace = 3.0;
        for tick in 0..120 {
            let along = pace * (tick as f64 * step) as f32;
            let there = if tick < 40 { 0.0 } else { 60.0 };
            let at = Vec3::new(there, 0.0, -along);
            assert!(buf.push_sample(at, Quat::IDENTITY, tick as f64 * step, &cfg));
            let now = tick as f64 * step;
            let Some((drawn, _)) = played_out(&mut buf, now, &cfg) else {
                panic!("nothing drawn at {tick}");
            };
            assert!(
                drawn.x.abs() < 1e-4 || (drawn.x - 60.0).abs() < 1e-4,
                "drawn on its way at {tick}: {drawn}"
            );
            let due = -pace * (now - cfg.render_delay_secs).max(0.0) as f32;
            assert!(
                (drawn.z - due).abs() < pace * step as f32 * 1.1,
                "{drawn}, due {due}"
            );
        }
        assert!(buf.samples.len() < 32);
    }

    /// Fast, and after a gap, is still going.
    #[test]
    fn a_fast_peer_and_a_lost_second_are_no_jump() {
        let cfg = SmootherConfig::default();
        let mut buf = TransformBuffer::default();
        for (at, time) in [(0.0, 0.0), (0.9, 1.0 / 60.0), (40.0, 1.0), (40.8, 1.02)] {
            buf.push_sample(Vec3::X * at, Quat::IDENTITY, time, &cfg);
        }
        let (drawn, _) = played_out(&mut buf, 0.6, &cfg).expect("drawn");
        assert!(drawn.x > 5.0 && drawn.x < 35.0, "{drawn}");
    }
}
