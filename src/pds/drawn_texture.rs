//! Leaves, panels and house fronts (#2095): textures drawn from a record like
//! every other, of kinds that came after the list of them was closed.
//!
//! A new `$type` would make a world unsaveable in every version that does not
//! know it (#1111), as [`sign_words`](super::sign_words) tells for the words on
//! a sign. So these travel the same way, as the address of a picture under a
//! name that is nobody's:
//!
//! ```text
//! https://texture.invalid/#{"kind":"foliage","leaves":24.0, ...}
//! ```
//!
//! An older version keeps the address through its save, finds no picture there
//! and shows the part in its base colour, so that colour is the texture's mean
//! ([`starts`]). This version draws it, over white. The texture crate
//! writes and reads the address, and brings every number within its range.
//!
//! An agent may write the plain form, which is turned into the address on the
//! way in: `{"$type": "network.symbios.sign.texture", "kind": "panel",
//! "style": "container"}`.

use bevy_symbios_texture::facade::FacadeConfig;
use bevy_symbios_texture::foliage::FoliageConfig;
use bevy_symbios_texture::panel::PanelConfig;
use bevy_symbios_texture::unlisted::{Unlisted, is_texture_address};

use super::asset_reference::SovereignAssetReference;
use super::texture::{SovereignMaterialSettings, SovereignTextureConfig};
use super::types::{Fp, Fp3};

/// Whether nothing is to be fetched from `address`: a texture's own, one this
/// version cannot read included.
pub fn is_drawn_address(address: &str) -> bool {
    is_texture_address(address)
}

/// The address `plain` is written under: an object with a `kind` and the
/// settings one likes. One of a kind this version does not know keeps its
/// words, for the version that does.
pub(super) fn address_of(plain: &serde_json::Map<String, serde_json::Value>) -> String {
    let text = serde_json::Value::Object(plain.clone()).to_string();
    let address = format!("{}#{text}", bevy_symbios_texture::unlisted::TEXTURE_ADDRESS);
    match Unlisted::from_address(&address) {
        Ok(kind) => kind.to_address(),
        Err(_) => address,
    }
}

impl SovereignTextureConfig {
    /// The texture as it is saved.
    pub fn drawn(kind: &Unlisted) -> Self {
        Self::Referenced {
            source: SovereignAssetReference::Url {
                url: kind.to_address(),
            },
        }
    }

    /// What is drawn here for it, if it is one of these. An address of a kind
    /// this version does not know has none, and is not fetched either.
    pub fn as_drawn(&self) -> Option<Unlisted> {
        let Self::Referenced {
            source: SovereignAssetReference::Url { url },
        } = self
        else {
            return None;
        };
        Unlisted::from_address(url).ok()
    }

    /// Whether its picture comes from somewhere: an address, a blob, a
    /// profile, and not one of these.
    pub fn is_fetched(&self) -> bool {
        match self {
            Self::Referenced {
                source: SovereignAssetReference::Url { url },
            } => !is_drawn_address(url),
            Self::Referenced { .. } => true,
            _ => false,
        }
    }
}

/// What a person is told the kind is.
pub fn label(kind: &Unlisted) -> &'static str {
    match kind {
        Unlisted::Foliage(_) => "Leaves",
        Unlisted::Panel(_) => "Panels",
        Unlisted::Facade(_) => "House front",
        _ => "Unknown",
    }
}

/// What one may start from: a name, the texture and its mean colour (sRGB),
/// which a test holds against the drawn picture.
pub fn starts() -> Vec<(&'static str, Unlisted, [f32; 3])> {
    use Unlisted::{Facade, Foliage, Panel};
    vec![
        (
            "Hedge",
            Foliage(FoliageConfig::default()),
            [0.29, 0.41, 0.19],
        ),
        ("Ivy", Foliage(FoliageConfig::ivy()), [0.26, 0.40, 0.22]),
        (
            "Creeper",
            Foliage(FoliageConfig::creeper()),
            [0.32, 0.43, 0.21],
        ),
        (
            "Creeper in autumn",
            Foliage(FoliageConfig::creeper().autumn()),
            [0.65, 0.39, 0.17],
        ),
        (
            "Ship's hull",
            Panel(PanelConfig::default()),
            [0.59, 0.60, 0.62],
        ),
        ("Enamel", Panel(PanelConfig::enamel()), [0.78, 0.77, 0.73]),
        (
            "Container",
            Panel(PanelConfig::container()),
            [0.56, 0.29, 0.22],
        ),
        (
            "Machine wall",
            Panel(PanelConfig::tech()),
            [0.36, 0.38, 0.40],
        ),
        (
            "Town house",
            Facade(FacadeConfig::default()),
            [0.58, 0.54, 0.50],
        ),
        ("Office", Facade(FacadeConfig::office()), [0.36, 0.38, 0.40]),
    ]
}

/// How brightly a front's lit rooms glow by night. Its picture says where.
const ROOMS_GLOW: f32 = 2.0;

/// What a texture just chosen asks of the part around it: the base colour that
/// versions without it show, where it is one of [`starts`], and the light of a
/// front's rooms, which goes again with the front.
pub fn dress(settings: &mut SovereignMaterialSettings) {
    let kind = settings.texture.as_drawn();
    let known = starts()
        .into_iter()
        .find(|(_, start, _)| Some(start) == kind.as_ref());
    if let Some((_, _, mean)) = known {
        settings.base_color = Fp3(mean);
    }
    let lights_rooms = settings.dusk_to_dawn
        && settings.emission_color == Fp3([1.0; 3])
        && settings.emission_strength == Fp(ROOMS_GLOW);
    let is_front = matches!(kind, Some(Unlisted::Facade(_)));
    if is_front && settings.emission_strength.0 == 0.0 {
        settings.emission_color = Fp3([1.0; 3]);
        settings.emission_strength = Fp(ROOMS_GLOW);
        settings.dusk_to_dawn = true;
    } else if !is_front && lights_rooms {
        settings.emission_color = Fp3([0.0; 3]);
        settings.emission_strength = Fp(0.0);
        settings.dusk_to_dawn = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hedge() -> SovereignTextureConfig {
        SovereignTextureConfig::drawn(&starts()[0].1)
    }

    /// **An older version can read it and write it back** (#1111): the record
    /// holds nothing but types that have been there since the external image,
    /// and the address comes through a load, the sanitiser and a save letter
    /// for letter.
    #[test]
    fn it_travels_as_a_picture_s_address() {
        use crate::pds::sanitize::Sanitize;
        for (name, kind, _) in starts() {
            let mut texture = SovereignTextureConfig::drawn(&kind);
            let written = serde_json::to_value(&texture).expect("serialises");
            assert_eq!(written["$type"], "Referenced", "{name}");
            assert_eq!(written["source"]["$type"], "network.symbios.sign.url");
            texture.sanitize();
            assert_eq!(serde_json::to_value(&texture).expect("serialises"), written);
            let read: SovereignTextureConfig = serde_json::from_value(written).expect("reads");
            assert_eq!(read, texture, "{name}");
            assert_eq!(read.as_drawn(), Some(kind), "{name}");
            assert!(!read.is_fetched(), "{name}");
        }
    }

    /// What a later version writes is kept and asked of nobody.
    #[test]
    fn a_kind_of_tomorrow_is_kept_and_not_fetched() {
        let url = "https://texture.invalid/#{\"kind\":\"scales\",\"rows\":9}";
        let texture = SovereignTextureConfig::Referenced {
            source: SovereignAssetReference::Url { url: url.into() },
        };
        assert_eq!(texture.as_drawn(), None);
        assert!(!texture.is_fetched());
        let written = serde_json::to_value(&texture).expect("serialises");
        assert_eq!(written["source"]["url"], url);
        assert_eq!(hedge().label(), "Leaves");
        assert_eq!(texture.label(), "Unknown");
    }

    #[test]
    fn a_real_picture_is_still_fetched() {
        let texture = SovereignTextureConfig::Referenced {
            source: SovereignAssetReference::Url {
                url: "https://example.org/wall.png".into(),
            },
        };
        assert!(texture.is_fetched());
        assert_eq!(texture.label(), "External image");
        assert!(!SovereignTextureConfig::None.is_fetched());
    }

    /// An agent's plain form is read, with whatever it got wrong left at its
    /// default, and never costs the world.
    #[test]
    fn the_plain_form_becomes_the_address() {
        let read = |source: serde_json::Value| -> SovereignTextureConfig {
            let record = serde_json::json!({
                "$type": "Referenced", "source": source
            });
            serde_json::from_value(record).expect("a texture")
        };
        let plain = read(serde_json::json!({
            "$type": "network.symbios.sign.texture", "kind": "foliage", "leaves": 31.0
        }));
        let Some(Unlisted::Foliage(config)) = plain.as_drawn() else {
            panic!("{plain:?}")
        };
        assert_eq!(config.leaves, 31.0);
        let wrong = read(serde_json::json!({
            "$type": "network.symbios.sign.texture", "kind": "panel", "across": "many"
        }));
        assert_eq!(wrong.label(), "Panels");
        let nothing = read(serde_json::json!({"$type": "network.symbios.sign.texture"}));
        assert_eq!(nothing.as_drawn(), None);
        assert!(!nothing.is_fetched());
    }

    /// The colours an older version shows are the pictures' own.
    #[test]
    fn the_base_colours_are_the_pictures_means() {
        for (name, kind, mean) in starts() {
            let drawn = kind.mean_color();
            for (given, drawn) in mean.iter().zip(drawn) {
                assert!(
                    (given - drawn).abs() < 0.02,
                    "{name}: {mean:?}, not {drawn:?}"
                );
            }
        }
    }

    /// Rooms are lit from dusk to dawn, and the light goes with the front. A
    /// glow somebody set stays.
    #[test]
    fn a_front_brings_its_light_and_takes_it_along() {
        let mut settings = SovereignMaterialSettings::default();
        let choose = |settings: &mut SovereignMaterialSettings, at: usize| {
            settings.texture = SovereignTextureConfig::drawn(&starts()[at].1);
            dress(settings);
        };
        choose(&mut settings, 8);
        assert!(settings.emission_strength.0 > 0.0 && settings.dusk_to_dawn);
        assert_eq!(settings.base_color.0, starts()[8].2);
        choose(&mut settings, 0);
        assert!(settings.emission_strength.0 == 0.0 && !settings.dusk_to_dawn);
        settings.emission_strength = Fp(0.7);
        choose(&mut settings, 8);
        choose(&mut settings, 0);
        assert_eq!(settings.emission_strength, Fp(0.7));
    }
}
