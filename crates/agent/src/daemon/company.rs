//! What the agent does to those who live in a world (#2173): `agent do wave`, `stroke`
//! and `feed`, the deeds a person has a key for ([`crate::life::deeds`]).

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use serde_json::{Value, json};

use super::hundredths3;
use crate::life::deeds::{self, Company, Did, Offer};
use crate::life::seats::Seated;
use crate::player::emote::EmoteRequest;
use crate::player::rigged::RiggedRoot;
use crate::state::LocalPlayer;

type Bodies = (
    &'static ChildOf,
    &'static Transform,
    &'static bevy_symbios_avatar::AvatarBody,
    &'static bevy_symbios_avatar::Drive,
    Option<&'static Seated>,
);

/// The agent's own body, and what there is to do where it stands.
fn offers(world: &mut World) -> Option<(Entity, Vec<Offer>)> {
    let mut state = SystemState::<(
        Query<(Entity, &GlobalTransform), With<LocalPlayer>>,
        Query<Bodies, With<RiggedRoot>>,
        Company,
    )>::new(world);
    let (players, bodies, company) = state.get(world).ok()?;
    let (player, at) = players.single().ok()?;
    let (_, hung, body, drive, seated) = bodies
        .iter()
        .find(|(child_of, ..)| child_of.parent() == player)?;
    let feet = at.transform_point(hung.translation);
    let ahead = Vec2::new(drive.facing.sin(), drive.facing.cos());
    let hands = deeds::has_hands(body, drive, seated);
    Some((player, company.offers(player, feet, ahead, hands)))
}

/// What `agent do` can do where the agent stands, and to whom.
pub(super) fn can_do(world: &mut World) -> Vec<Value> {
    let (_, offers) = offers(world).unwrap_or((Entity::PLACEHOLDER, Vec::new()));
    offers
        .iter()
        .map(|offer| {
            json!({
                "do": offer.deed.word(),
                "who": offer.who,
                "position": hundredths3(offer.at),
            })
        })
        .collect()
}

/// Does `deed`, if there is somebody for it before the agent.
pub(super) fn does(world: &mut World, deed: &str) -> Result<Value, String> {
    let (player, offers) = offers(world).ok_or("the agent has no body that can do that")?;
    let Some(offer) = offers.iter().find(|offer| offer.deed.word() == deed) else {
        let other: Vec<&str> = offers.iter().map(|offer| offer.deed.word()).collect();
        return Err(format!(
            "there is nobody before the agent to {deed}: `status.living` says who is \
             about, `status.can_do` what there is to do here (now: {})",
            if other.is_empty() {
                "nothing".to_string()
            } else {
                other.join(", ")
            }
        ));
    };
    let mut state = SystemState::<(MessageWriter<Did>, MessageWriter<EmoteRequest>)>::new(world);
    let (mut did, mut emotes) = state
        .get_mut(world)
        .map_err(|e| format!("the world cannot take that yet: {e}"))?;
    deeds::does(offer, player, &mut did, &mut emotes);
    state.apply(world);
    Ok(json!({ "did": offer.deed.word(), "to": offer.who }))
}
