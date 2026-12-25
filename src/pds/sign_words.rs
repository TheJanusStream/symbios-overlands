//! Words on a sign (#2084): up to [`MAX_CHARS`] characters in one of three
//! typefaces, drawn into a texture on the machine of whoever looks at it
//! ([`crate::world_builder::words`]) - no picture to host, nothing fetched.
//!
//! # What an older Overlands makes of it
//!
//! A new `$type` would have been the plain way, and the wrong one: a version
//! that does not know a source reads it as `Unknown`, which it can never
//! write again (#1111), so its owner could not save their world there any
//! more. So the words travel as a web address under a name that can never be
//! anybody's (`.invalid`, RFC 2606):
//!
//! ```text
//! https://words.invalid/?face=plain&align=center&color=2b2118&size=100#Welcome
//! ```
//!
//! An older version keeps that address letter for letter through its
//! sanitiser and its save, asks for a picture there, finds nobody, and shows
//! the bare board. This one reads the words back. The text stands behind the
//! `#` as it was typed, so a person reading the record can read it too.
//!
//! On the way in the plain form is taken as well - what an agent writes:
//! `{"$type": "network.symbios.sign.text", "text": "Welcome", "face":
//! "typewriter", "align": "left", "color": "#2b2118", "size": 80}`, all but
//! the text to be left out as one likes.

use serde::{Deserialize, Deserializer, Serialize};

use super::generator::{Generator, GeneratorKind, SignSource};

/// The most characters a sign takes. A sign is read in passing; more is a
/// page.
pub const MAX_CHARS: usize = 200;
/// The most lines a person may break the text into.
pub const MAX_LINES: usize = 12;
/// The smallest letters, in percent of the largest that fit the board.
pub const MIN_SIZE: u8 = 10;

/// Where the words of a record are to be found, until the `?`.
const ADDRESS: &str = "https://words.invalid/";

/// `value` where it can be read, else its type's default. A record is read
/// whole or not at all, and no typeface is worth a world.
fn or_default<'de, D, T>(from: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// The typefaces, all of them in the program already.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Typeface {
    /// Noto Sans: upright and clear.
    #[default]
    Plain,
    /// Ubuntu Light: thin and round.
    Light,
    /// Hack: every letter as wide as the next.
    Typewriter,
}

impl Typeface {
    pub const ALL: [Self; 3] = [Self::Plain, Self::Light, Self::Typewriter];

    fn word(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Light => "light",
            Self::Typewriter => "typewriter",
        }
    }

    /// What a person is told it is.
    pub fn label(self) -> &'static str {
        match self {
            Self::Plain => "Plain",
            Self::Light => "Light",
            Self::Typewriter => "Typewriter",
        }
    }
}

/// Which edge the lines keep to.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum WordsAlign {
    Left,
    #[default]
    Center,
    Right,
}

impl WordsAlign {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    fn word(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    /// What a person is told it is.
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Center => "Middle",
            Self::Right => "Right",
        }
    }
}

/// A colour as `rrggbb`.
fn hex_of([r, g, b]: [u8; 3]) -> String {
    format!("{r:02x}{g:02x}{b:02x}")
}

/// The colour written `rrggbb` or `#rrggbb`.
fn colour_of(text: &str) -> Option<[u8; 3]> {
    let digits = text.trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// What stands on a sign, and how.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(from = "PlainForm")]
pub struct SignWords {
    pub text: String,
    pub face: Typeface,
    pub align: WordsAlign,
    /// The letters' colour. The board's is the sign's own.
    pub ink: [u8; 3],
    /// How large the letters are, in percent of the largest that fit: the
    /// words never run off the board, whatever its size.
    pub size: u8,
}

/// The words as an agent writes them (see the module docs).
#[derive(Deserialize)]
struct PlainForm {
    text: String,
    #[serde(default, deserialize_with = "or_default")]
    face: Typeface,
    #[serde(default, deserialize_with = "or_default")]
    align: WordsAlign,
    #[serde(default, deserialize_with = "or_default")]
    color: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    size: Option<f64>,
}

impl From<PlainForm> for SignWords {
    fn from(plain: PlainForm) -> Self {
        let new = Self::new(plain.text);
        let mut words = Self {
            face: plain.face,
            align: plain.align,
            ink: plain
                .color
                .and_then(|text| colour_of(&text))
                .unwrap_or(new.ink),
            // A cast from outside the range lands on its nearest end.
            size: plain.size.map_or(new.size, |size| size.round() as u8),
            ..new
        };
        words.sanitize();
        words
    }
}

impl Default for SignWords {
    fn default() -> Self {
        Self::new("")
    }
}

impl SignWords {
    /// `text` in the plain hand, dark, as large as it fits.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            face: Typeface::default(),
            align: WordsAlign::default(),
            ink: [0x2b, 0x21, 0x18],
            size: 100,
        }
    }

    /// Bound the text and the size: a record is somebody else's.
    pub fn sanitize(&mut self) {
        self.text = bounded(&self.text);
        self.size = self.size.clamp(MIN_SIZE, 100);
    }

    /// The address the words travel under.
    pub(in crate::pds) fn to_address(&self) -> String {
        format!(
            "{ADDRESS}?face={}&align={}&color={}&size={}#{}",
            self.face.word(),
            self.align.word(),
            hex_of(self.ink),
            self.size,
            self.text
        )
    }

    /// The words an address carries, if it carries any. A setting this
    /// version cannot read is left at its default; the text is the point.
    pub(in crate::pds) fn from_address(address: &str) -> Option<Self> {
        let (settings, text) = address.strip_prefix(ADDRESS)?.split_once('#')?;
        let mut words = Self::new(text);
        for setting in settings.trim_start_matches('?').split('&') {
            let Some((name, value)) = setting.split_once('=') else {
                continue;
            };
            match name {
                "face" => {
                    let known = Typeface::ALL.into_iter().find(|face| face.word() == value);
                    words.face = known.unwrap_or_default();
                }
                "align" => {
                    let known = WordsAlign::ALL
                        .into_iter()
                        .find(|align| align.word() == value);
                    words.align = known.unwrap_or_default();
                }
                "color" => words.ink = colour_of(value).unwrap_or(words.ink),
                "size" => words.size = value.parse().unwrap_or(words.size),
                _ => {}
            }
        }
        words.sanitize();
        Some(words)
    }
}

/// Whether `address` is words and not a place on the web.
pub fn is_words(address: &str) -> bool {
    address.starts_with(ADDRESS)
}

/// `text` within what a sign takes: no control characters but the line
/// break, [`MAX_LINES`] lines and [`MAX_CHARS`] characters.
pub fn bounded(text: &str) -> String {
    let mut breaks = 0;
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| if c == '\t' { ' ' } else { c })
        .filter(|c| *c == '\n' || !c.is_control())
        .take_while(|c| {
            breaks += usize::from(*c == '\n');
            breaks < MAX_LINES
        })
        .take(MAX_CHARS)
        .collect()
}

/// The words on `item`'s signs, as its tree lists them.
pub fn words_of(item: &Generator) -> Vec<&SignWords> {
    let own = match &item.kind {
        GeneratorKind::Sign {
            source: SignSource::Text(words),
            ..
        } => Some(words),
        _ => None,
    };
    own.into_iter()
        .chain(item.children.iter().flat_map(words_of))
        .collect()
}

/// [`words_of`], to write on.
pub fn words_of_mut(item: &mut Generator) -> Vec<&mut SignWords> {
    let own = match &mut item.kind {
        GeneratorKind::Sign {
            source: SignSource::Text(words),
            ..
        } => Some(words),
        _ => None,
    };
    own.into_iter()
        .chain(item.children.iter_mut().flat_map(words_of_mut))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words come back from their address whatever is in them.
    #[test]
    fn words_come_back_from_their_address() {
        for text in [
            "Welcome",
            "",
            "To the mill\n<- 200 m",
            "50% off! #1 & only? = yes",
            "Grüße, Привет, γειά",
        ] {
            let words = SignWords {
                face: Typeface::Typewriter,
                align: WordsAlign::Right,
                ink: [1, 200, 255],
                size: 45,
                ..SignWords::new(text)
            };
            assert_eq!(SignWords::from_address(&words.to_address()), Some(words));
        }
        assert_eq!(SignWords::from_address("https://example.org/a.png#x"), None);
        assert_eq!(SignWords::from_address("https://words.invalid/"), None);
    }

    /// An address from a later version, with settings and a typeface this
    /// one does not know, still says what it says.
    #[test]
    fn a_later_versions_settings_cost_nothing_but_themselves() {
        let words =
            SignWords::from_address("https://words.invalid/?face=script&glow=3&size=900#Hello")
                .expect("words");
        assert_eq!(
            words,
            SignWords {
                size: 100,
                ..SignWords::new("Hello")
            }
        );
    }

    /// The longest text there is stays inside what an older version keeps of
    /// an address, or its save would cut the end off.
    #[test]
    fn the_longest_words_fit_an_older_versions_address() {
        let mut words = SignWords::new("\u{1F33B}".repeat(MAX_CHARS + 50));
        words.sanitize();
        assert_eq!(words.text.chars().count(), MAX_CHARS);
        assert!(words.to_address().len() <= crate::pds::limits::MAX_SIGN_URL_BYTES);
    }

    #[test]
    fn a_text_is_bounded_in_lines_and_letters() {
        assert_eq!(bounded("a\r\nb\tc\u{7}"), "a\nb c");
        assert_eq!(bounded(&"x\n".repeat(40)).lines().count(), MAX_LINES);
    }

    fn source(json: serde_json::Value) -> SignSource {
        serde_json::from_value(json).expect("a source")
    }

    /// What an agent writes, with nothing but the text and with everything;
    /// and a setting nobody can read costs that setting, not the world.
    #[test]
    fn the_plain_form_is_read() {
        let kind = "network.symbios.sign.text";
        assert_eq!(
            source(serde_json::json!({"$type": kind, "text": "Welcome"})),
            SignSource::Text(SignWords::new("Welcome"))
        );
        assert_eq!(
            source(serde_json::json!({
                "$type": kind, "text": "Mill", "face": "typewriter", "align": "left",
                "color": "#ff8000", "size": 40
            })),
            SignSource::Text(SignWords {
                face: Typeface::Typewriter,
                align: WordsAlign::Left,
                ink: [255, 128, 0],
                size: 40,
                ..SignWords::new("Mill")
            })
        );
        assert_eq!(
            source(serde_json::json!({
                "$type": kind, "text": "Mill", "face": "gothic", "align": 7,
                "color": "red", "size": 4000
            })),
            SignSource::Text(SignWords::new("Mill"))
        );
    }

    /// The source union as every version before the words knew it.
    #[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
    #[serde(tag = "$type")]
    enum OldSource {
        #[serde(rename = "network.symbios.sign.url")]
        Url { url: String },
        #[serde(rename = "network.symbios.sign.atproto_blob")]
        AtprotoBlob { did: String, cid: String },
        #[serde(rename = "network.symbios.sign.did_pfp")]
        DidPfp { did: String },
        #[serde(rename = "network.symbios.sign.world_banner")]
        WorldBanner,
        #[serde(other, skip_serializing)]
        Unknown,
    }

    /// The promise to older versions (see the module docs): one that has
    /// never heard of words reads a sign that has some as a picture it can
    /// ask for and will not get, so it shows the bare board; and it saves
    /// the world with every letter still there.
    #[test]
    fn an_older_version_shows_a_bare_sign_and_keeps_the_words() {
        let words = SignWords {
            face: Typeface::Light,
            align: WordsAlign::Right,
            ink: [200, 30, 30],
            size: 70,
            ..SignWords::new("Zur M\u{fc}hle\n\u{2190} 200 m \u{1F33B} & back #1")
        };
        let ours = serde_json::to_string(&SignSource::Text(words.clone())).expect("it writes");

        let old: OldSource = serde_json::from_str(&ours).expect("an older version reads it");
        let OldSource::Url { url } = &old else {
            panic!("an older version knows this kind of source: {old:?}");
        };
        // Its sanitiser clears an address it will not follow and cuts a long
        // one short. Neither rule has changed since.
        assert!(crate::pds::sanitize::is_fetchable_reference(url));
        assert!(url.len() <= crate::pds::limits::MAX_SIGN_URL_BYTES);
        // Nobody can ever own the name it asks, so what it shows is bare.
        assert!(url.starts_with("https://words.invalid/"));

        let saved = serde_json::to_string(&old).expect("an older version saves it");
        assert_eq!(saved, ours, "letter for letter");
        assert_eq!(
            serde_json::from_str::<SignSource>(&saved).expect("and we read it back"),
            SignSource::Text(words)
        );
    }

    /// The other way round: every source there was is written as it was.
    #[test]
    fn the_older_sources_are_written_as_they_were() {
        for old in [
            OldSource::Url {
                url: "https://example.org/a.png".into(),
            },
            OldSource::AtprotoBlob {
                did: "did:plc:x".into(),
                cid: "bafy".into(),
            },
            OldSource::DidPfp {
                did: "did:plc:x".into(),
            },
            OldSource::WorldBanner,
        ] {
            let wire = serde_json::to_value(&old).expect("wire");
            let ours: SignSource = serde_json::from_value(wire.clone()).expect("read");
            assert_eq!(serde_json::to_value(&ours).expect("written"), wire);
        }
        let later = serde_json::json!({"$type": "network.symbios.sign.hologram"});
        assert_eq!(source(later), SignSource::Unknown);
        assert!(serde_json::to_value(SignSource::Unknown).is_err());
    }
}
