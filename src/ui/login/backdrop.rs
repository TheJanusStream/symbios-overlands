//! What the card wants behind it (#2076): the world it leads to, once its
//! owner is known to be open to guests. The answer crosses to the backdrop as
//! [`BackdropWish`], so that `attract` does not read the card.

use bevy::prelude::*;

use super::LoginUiLatch;
use super::entry::{DestinationLabel, OwnerCheck, card_plan, destination_key};
use super::worlds::{DoorList, DoorWorlds};
use crate::attract::ahead::{AheadOf, BackdropWish};
use crate::boot_params::{BootParams, EntryPlan};

/// The world the card leads to, as far as is known.
#[derive(Debug)]
enum Leads<'a> {
    /// Whether this is a link's card is not known yet.
    Unsettled,
    /// To the link's world.
    Link {
        check: OwnerCheck,
        owner: Option<&'a str>,
        link: &'a BootParams,
    },
    /// To the worlds of the door's list.
    List(DoorList<'a>),
}

/// The backdrop for a card that leads there. An owner who is not open to
/// guests, or could not be asked, has no world shown to somebody who is not
/// signed in (#1977). Pure.
fn wish(leads: Leads<'_>) -> BackdropWish {
    match leads {
        Leads::Unsettled => BackdropWish::Undecided,
        Leads::Link { check, owner, link } => match (check, owner) {
            (OwnerCheck::NotAsked | OwnerCheck::Checking, _) => BackdropWish::Undecided,
            (OwnerCheck::Answered(Ok(())), Some(owner)) => BackdropWish::World(AheadOf {
                did: owner.to_owned(),
                pos: link.target_pos,
                yaw_deg: link.target_yaw_deg,
            }),
            (OwnerCheck::Answered(_), _) => BackdropWish::Demo,
        },
        Leads::List(DoorList::Pending) => BackdropWish::Undecided,
        Leads::List(DoorList::Failed) => BackdropWish::Demo,
        Leads::List(DoorList::Shown(worlds)) => match worlds.first() {
            Some(first) => BackdropWish::World(AheadOf {
                did: first.did.to_owned(),
                pos: None,
                yaw_deg: None,
            }),
            None => BackdropWish::Demo,
        },
    }
}

/// Publish [`BackdropWish`] from the card's own state, by the card's own
/// decision ([`card_plan`]): the one writer of it. `PreUpdate`, guarded
/// (#879).
pub fn mirror_backdrop_wish(
    boot: Option<Res<BootParams>>,
    guest_sign_in: Option<Res<crate::guest::GuestSignIn>>,
    latch: Option<Res<LoginUiLatch>>,
    label: Option<Res<DestinationLabel>>,
    worlds: Option<Res<DoorWorlds>>,
    mut backdrop: ResMut<BackdropWish>,
) {
    let (Some(latch), Some(label), Some(worlds)) = (latch, label, worlds) else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    let persisted = latch.persisted;
    #[cfg(not(target_arch = "wasm32"))]
    let persisted = Some(false);
    let boot = boot.as_deref();
    let key = boot
        .and_then(|boot| boot.target_did.as_deref())
        .and_then(destination_key);
    let leads = match (persisted, boot, key.as_deref()) {
        (None, Some(_), Some(_)) => Leads::Unsettled,
        (Some(persisted), Some(link), Some(key))
            if card_plan(
                Some(link),
                guest_sign_in.is_some(),
                latch.autosubmitted,
                persisted,
            ) == EntryPlan::Confirm =>
        {
            Leads::Link {
                check: label.check_for(key),
                owner: label.open_owner(key),
                link,
            }
        }
        _ => Leads::List(worlds.list()),
    };
    let next = wish(leads);
    if *backdrop != next {
        *backdrop = next;
    }
}

#[cfg(test)]
mod tests {
    use super::super::entry::LabelState;
    use super::super::worlds::{ROSTER, ShownWorld};
    use super::*;
    use crate::boot_params::{BootSource, TargetPos};
    use crate::guest::GuestRefusal;

    const ALICE: &str = "did:plc:abcdefghijklmnopqrstuvwx";

    fn shown() -> Vec<ShownWorld> {
        ROSTER
            .iter()
            .map(|world| ShownWorld {
                name: world.name,
                line: world.line,
                picture: world.picture,
                did: world.did,
                handle: String::from("agent-ai.bsky.social"),
            })
            .collect()
    }

    /// The wish of the real system for a card on `link`, its owner's answer
    /// `check`, beside a door list that is already read.
    fn wished(link: Option<&str>, check: OwnerCheck, owner: Option<&str>) -> BackdropWish {
        let mut app = App::new();
        app.init_resource::<BackdropWish>()
            .insert_resource(LoginUiLatch::default())
            .insert_resource(DoorWorlds::settled(shown()))
            .insert_resource(DestinationLabel {
                did: link.and_then(destination_key).unwrap_or_default(),
                state: LabelState::Unnamed,
                check,
                owner: owner.map(str::to_owned),
            })
            .add_systems(PreUpdate, mirror_backdrop_wish);
        if let Some(link) = link {
            app.insert_resource(BootParams {
                target_did: Some(link.to_owned()),
                target_pos: Some(TargetPos {
                    x: 1.0,
                    y: None,
                    z: 2.0,
                }),
                target_yaw_deg: Some(90.0),
                autosubmit: true,
                source: BootSource::Link,
                ..BootParams::default()
            });
        }
        app.update();
        app.world().resource::<BackdropWish>().clone()
    }

    /// **A link's world is wished for only with its owner's yes** (#1977),
    /// at the spot the link names, by the account a handle leads to.
    #[test]
    fn a_links_world_waits_for_its_owners_yes() {
        for check in [OwnerCheck::NotAsked, OwnerCheck::Checking] {
            assert_eq!(wished(Some(ALICE), check, None), BackdropWish::Undecided);
        }
        for refusal in [GuestRefusal::OptedOut, GuestRefusal::Unchecked] {
            let refused = OwnerCheck::Answered(Err(refusal));
            assert_eq!(wished(Some(ALICE), refused, None), BackdropWish::Demo);
        }
        let open = OwnerCheck::Answered(Ok(()));
        for (link, owner) in [(ALICE, None), ("@Alice.example.com", Some(ALICE))] {
            let BackdropWish::World(world) = wished(Some(link), open, owner) else {
                panic!("{link}: no world");
            };
            assert_eq!(world.did, ALICE);
            assert_eq!(world.yaw_deg, Some(90.0));
            assert_eq!(world.pos.map(|pos| (pos.x, pos.z)), Some((1.0, 2.0)));
        }
    }

    /// Without a link it is the first world of the list, where that world
    /// lands anybody; a list still being read is waited for, and one that
    /// shows nobody leaves the demo world.
    #[test]
    fn without_a_link_the_lists_first_world_stands_behind_the_card() {
        let BackdropWish::World(first) = wished(None, OwnerCheck::NotAsked, None) else {
            panic!("no world");
        };
        assert_eq!(first.did, ROSTER[0].did);
        assert_eq!((first.pos, first.yaw_deg), (None, None));
        for (list, want) in [
            (DoorList::Pending, BackdropWish::Undecided),
            (DoorList::Failed, BackdropWish::Demo),
            (DoorList::Shown(&[]), BackdropWish::Demo),
        ] {
            assert_eq!(wish(Leads::List(list)), want);
        }
    }
}
