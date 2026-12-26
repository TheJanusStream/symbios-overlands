//! Opening the line again where somebody is here and nobody connects (#2112).
//!
//! On arriving, the relay's welcome names who is in the world already, and
//! each of them is connected to within a second or two. Now and then a
//! browser takes an offer and never gets round to its answer: it waits for
//! its own network to say that it is ready, and is not told. Neither side
//! tries again, so the two do not see each other for as long as they stay.
//! Going to another region and back helped, because that opens a new line.
//!
//! So a new line is opened without going anywhere: once nobody has connected
//! for [`PATIENCE`] after a welcome that named people, and again after
//! waiting longer, [`TRIES`] times at most. Where somebody did connect the
//! line is left alone, whoever else may be missing: closing it would take
//! away the people who are there.

use bevy::prelude::*;
use bevy_symbios_multiuser::prelude::*;

use super::link::{LinkNarration, LinkState};
use crate::protocol::OverlandsMessage;
use crate::state::RemotePeer;

/// How long nobody may connect, in seconds, before the line is opened anew
/// for the first time. A connection takes one or two; the warning that nobody
/// can be reached comes after ten.
const PATIENCE: f64 = 7.0;

/// How often a line is opened anew in one region before it is left at that.
/// Behind a network that lets no connection through, more would not help.
const TRIES: u32 = 3;

/// Whether to open a new line after `waited` seconds in which nobody
/// connected, `tries` new ones having been opened already: each is given
/// twice as long as the one before.
fn try_again(waited: f64, tries: u32) -> bool {
    tries < TRIES && waited >= PATIENCE * f64::from(1u32 << tries)
}

/// What is known about the line since its last welcome.
#[derive(Resource, Debug, Default)]
pub(super) struct NobodyAnswers {
    /// Where the line leads. Another region begins anew.
    room_url: Option<String>,
    /// The relay's welcomes so far, over all lines.
    welcomes: u64,
    /// Seconds without anybody connected since the last one.
    waited: f64,
    /// Somebody connected since the last one.
    met: bool,
    tries: u32,
}

/// Opens a new line where the last welcome named people and none of them has
/// connected.
///
/// `Time` is the game's own, which a single long frame moves on by a quarter
/// of a second at most: a world that takes seconds to be built holds up the
/// answer too, and that is not a line gone dead.
#[allow(clippy::too_many_arguments)]
pub(super) fn open_the_line_again(
    mut commands: Commands,
    mut state: ResMut<NobodyAnswers>,
    mut narration: ResMut<LinkNarration>,
    link: Res<LinkState>,
    signals: Res<SignalDiagnosticsRes>,
    config: Option<Res<SymbiosMultiuserConfig<OverlandsMessage>>>,
    peers: Query<(), With<RemotePeer>>,
    time: Res<Time>,
) {
    use std::sync::atomic::Ordering::Relaxed;

    let room_url = config.map(|config| config.room_url.clone());
    if state.room_url != room_url {
        *state = NobodyAnswers {
            room_url,
            welcomes: state.welcomes,
            ..default()
        };
    }
    let welcomes = signals.0.peer_lists_received.load(Relaxed);
    if state.welcomes != welcomes {
        state.welcomes = welcomes;
        state.waited = 0.0;
        state.met = false;
    }
    if !peers.is_empty() {
        state.met = true;
        state.tries = 0;
    }
    if state.met || !link.phase().is_up() || signals.0.last_peer_list_len.load(Relaxed) == 0 {
        state.waited = 0.0;
        return;
    }
    state.waited += time.delta_secs_f64();
    if try_again(state.waited, state.tries) {
        state.tries += 1;
        state.waited = 0.0;
        info!(
            "Nobody connected though somebody is here: opening the line again ({} of {TRIES})",
            state.tries
        );
        // Ours, not an outage: nobody is told that the connection was lost.
        narration.expect_teardown();
        commands.close_socket();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::Duration;

    #[test]
    fn each_line_is_given_twice_as_long_and_then_it_is_left_at_that() {
        assert!(!try_again(6.9, 0));
        assert!(try_again(7.0, 0));
        assert!(!try_again(13.9, 1));
        assert!(try_again(14.0, 1));
        assert!(try_again(28.0, 2));
        assert!(!try_again(1e9, TRIES));
    }

    /// A line that is up in a region where the welcome named `named` people.
    fn arrived(named: u64) -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<NobodyAnswers>()
            .init_resource::<LinkNarration>()
            .init_resource::<SignalDiagnosticsRes>()
            .insert_resource(LinkState::up_since(0.0))
            .add_systems(Update, open_the_line_again);
        lead_to(&mut app, "wss://relay.invalid/a");
        welcome(&mut app, named);
        app
    }

    fn lead_to(app: &mut App, url: &str) {
        app.insert_resource(SymbiosMultiuserConfig::<OverlandsMessage> {
            room_url: url.to_owned(),
            ice_servers: None,
            _marker: std::marker::PhantomData,
        });
    }

    fn welcome(app: &mut App, named: u64) {
        let signals = &app.world().resource::<SignalDiagnosticsRes>().0;
        signals.last_peer_list_len.store(named, Relaxed);
        signals.peer_lists_received.fetch_add(1, Relaxed);
    }

    /// Lets `secs` go by, and says how many new lines were opened meanwhile.
    /// Each is welcomed like the one before.
    fn after(app: &mut App, secs: u32, named: u64) -> u32 {
        let mut opened = 0;
        for _ in 0..secs * 10 {
            let before = app.world().resource::<NobodyAnswers>().tries;
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(100));
            app.update();
            if app.world().resource::<NobodyAnswers>().tries > before {
                opened += 1;
                welcome(app, named);
            }
        }
        opened
    }

    #[test]
    fn a_line_nobody_comes_through_is_opened_again_three_times() {
        let mut app = arrived(1);
        assert_eq!(after(&mut app, 6, 1), 0);
        assert_eq!(after(&mut app, 2, 1), 1);
        assert_eq!(after(&mut app, 600, 1), 2, "and then no more");
    }

    #[test]
    fn alone_in_a_region_nothing_is_opened() {
        assert_eq!(after(&mut arrived(0), 600, 0), 0);
    }

    /// Somebody who came and went is no line gone dead, and somebody missing
    /// beside a person who is here is not worth taking that person away.
    #[test]
    fn a_line_somebody_came_through_is_left_alone() {
        let mut app = arrived(2);
        let peer = serde_json::from_str("\"00000000-0000-0000-0000-000000000001\"");
        let met = app
            .world_mut()
            .spawn(RemotePeer {
                peer_id: peer.expect("a uuid"),
                did: None,
                handle: None,
                muted: false,
                avatar: None,
                build: None,
                connected_at: 0.0,
            })
            .id();
        assert_eq!(after(&mut app, 60, 2), 0);
        app.world_mut().despawn(met);
        assert_eq!(after(&mut app, 60, 2), 0);
    }

    #[test]
    fn another_region_begins_anew() {
        let mut app = arrived(1);
        assert_eq!(after(&mut app, 600, 1), TRIES);
        lead_to(&mut app, "wss://relay.invalid/b");
        welcome(&mut app, 1);
        assert_eq!(after(&mut app, 8, 1), 1);
    }
}
