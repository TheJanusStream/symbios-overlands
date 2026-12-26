// The colours of the login screen live in the semantic theme (#855,
// #896); only geometry stays here. The screen is one column that
// scrolls (#2077): the title at its top, the card at its foot.

/// Height (px) of the card's full-width primary button. Tall enough
/// to read as the screen's call to action, not just another control.
pub const ENTER_BUTTON_HEIGHT: f32 = 44.0;
/// Button label text size (px) - larger than body text to
/// match the enlarged hit area.
pub const ENTER_BUTTON_TEXT_SIZE: f32 = 18.0;
/// Height (px) of the card's second, full-width button (#1969):
/// "Visit without signing in" or, on a link's card, "Sign in to
/// enter". A comfortable target, plainly below the primary.
pub const SECONDARY_BUTTON_HEIGHT: f32 = 30.0;

/// Content width (px) of the card without the worlds to visit. On
/// viewports too narrow to hold it plus [`EDGE_PAD`], the card
/// shrinks to fit.
pub const CARD_WIDTH: f32 = 400.0;
/// Content width (px) of the card with them: seven tiles in a row.
pub const DOOR_WIDTH: f32 = 1240.0;
/// The least room (px) between the title and the card.
pub const CARD_GUTTER: f32 = 24.0;
/// Card chrome: content padding inside the rounded frame.
pub const CARD_INNER_MARGIN: f32 = 16.0;
/// Card chrome: corner rounding radius (px).
pub const CARD_CORNER_RADIUS: f32 = 8.0;
/// Minimum breathing room (px) between the column and the screen's
/// edges.
pub const EDGE_PAD: f32 = 16.0;
/// Hero wordmark text size (px), and the title's width.
pub const WORDMARK_TEXT_SIZE: f32 = 32.0;
pub const HERO_WIDTH: f32 = 380.0;
/// Hero tagline text size (px).
pub const TAGLINE_TEXT_SIZE: f32 = 15.0;

/// "Worlds to visit", the door's heading (px).
pub const WORLDS_HEADING_SIZE: f32 = 20.0;
/// A world's tile (#2077): the narrowest and widest it gets, and the
/// gap between two (px). The narrowest still holds a readable line,
/// two to a row on a phone.
pub const TILE_MIN_WIDTH: f32 = 150.0;
pub const TILE_MAX_WIDTH: f32 = 240.0;
pub const TILE_GAP: f32 = 10.0;
/// The shape of its picture, wide over high.
pub const TILE_PICTURE_ASPECT: f32 = 16.0 / 9.0;
/// Under this height of the window (px) the pictures show a flatter
/// strip of themselves, so that signing in, under the worlds, is
/// still on the first screen of a small laptop.
pub const LOW_WINDOW: f32 = 700.0;
pub const TILE_PICTURE_ASPECT_LOW: f32 = 2.3;
/// The tile's corners, the padding round its words, and what that
/// padding adds to their height (px).
pub const TILE_RADIUS: u8 = 6;
pub const TILE_PAD: f32 = 8.0;
pub const TILE_WORD_GAP: f32 = 2.0 * TILE_PAD;
/// The size of its name (px).
pub const TILE_NAME_SIZE: f32 = 16.0;
/// The height kept for a tile's words before they are known (px):
/// about what four short lines take.
pub const TILE_WORDS_GUESS: f32 = 92.0;
/// The ring round the item the keyboard has chosen (px): its width,
/// and the gap that sets it off from the item's own colour.
pub const FOCUS_RING_WIDTH: f32 = 2.5;
pub const FOCUS_RING_GAP: f32 = 2.0;
