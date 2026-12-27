//! The one thing publishing asks of a sign-in: post this, signed.
//!
//! What a record is and how a save is planned belongs to this module; how a
//! token is renewed, with whom and how often, belongs to the sign-in
//! (`crate::oauth`), which hands every publish something that implements
//! [`SignedPost`].

use proto_blue_oauth::session::OAuthSession;

/// Posts a JSON body to a data server under a person's sign-in, and renews
/// the sign-in where that is what the server asks for.
pub trait SignedPost {
    /// The status and the body the server answered `body_json` at `url` with,
    /// or why it could not be asked, in words.
    ///
    /// Not declared `Send`: the browser's future is not, and a native caller
    /// that spawns one names the type that posts, whose future says so itself.
    fn post_signed(
        &self,
        session: &OAuthSession,
        url: &str,
        body_json: &serde_json::Value,
    ) -> impl Future<Output = Result<(reqwest::StatusCode, String), String>>;
}
