//! The rock on steep ground (`terrain::crags`, #2163). Lengths are metres,
//! slopes `1 - normal.y` (0 flat, 1 a wall), as the splat rules take them.

/// From which slope a hill shows its rock, and from which it is a cliff all
/// over: 40 and 48 degrees. Nobody walks up more than 42 degrees
/// (`player::footing`), and a foot that stands in a ledge which is drawn alone
/// would be seen to.
pub const STEEP_FROM: f32 = 0.235;
pub const STEEP_FULL: f32 = 0.33;
/// The share of the ground's paint that must be its steep layer for rock to
/// stand there, and from which it stands wholly.
pub const PAINTED_FROM: f32 = 0.25;
pub const PAINTED_FULL: f32 = 0.6;
/// The least width of what rock keeps off, and how far.
pub const BUILT_M: f32 = 3.5;
pub const KEEP_OFF: f32 = 2.5;

/// How thick the beds lie: the hard ones, which jut, and the soft ones
/// between them, which the weather has eaten back.
pub const HARD_BED: (f32, f32) = (0.8, 4.4);
pub const SOFT_BED: (f32, f32) = (0.3, 1.5);
/// How much of a bed's height is its face, the rest the ledge on top of it
/// running back into the hill.
pub const FACE: f32 = 0.74;
/// The furthest a ledge stands out from the ground that carries it: nobody
/// stands on ground so steep, but hands and wings come near it.
pub const LEDGE_MOST: f32 = 1.45;
/// Rock somebody on foot can come up against stands out by this share of what
/// it would: they run into the ground behind it. And how far from where they
/// walk that is, along the ground and up (m).
pub const REACHED: f32 = 0.2;
pub const REACHED_M: (f32, f32) = (2.5, 3.2);
/// How far a buttress stands out beyond the hollows beside it.
pub const BUTTRESS_OUT: f32 = 0.9;
/// How far the light goes round the edge of a ledge: 1 as round an edge worn
/// to 45 degrees.
pub const WORN: f32 = 1.5;
/// How wide the blocks are that the joints break a bed into, and the
/// buttresses.
pub const BLOCK_M: f32 = 2.6;
pub const BUTTRESS_M: f32 = 11.0;

/// How far apart the places are that a stone may lie in, and how large stones
/// are, half their width: where one walks, and on steeper ground. A foot goes
/// through them, so none it meets is larger than a foot hides.
pub const STONE_M: f32 = 0.62;
pub const STONE: (f32, f32, f32) = (0.06, 0.26, 0.7);

/// How far apart a land's points may lie for it to have rock (m): what is cut
/// out of a finer or a coarser land looks like no rock, and a record may ask
/// for a land of a centimetre's or of a street's cells.
pub const CELL_M: (f32, f32) = (0.4, 8.0);
/// A single slope of the land higher than this (m) is no cliff but a fault,
/// and the most corners a square may have, in its fine form and its plain one:
/// the steepest hills take three quarters of it, and a record of needles ten
/// kilometres high, which would take a hundred times that, has none.
pub const TALLEST_M: f32 = 60.0;
pub const MOST: (usize, usize) = (120_000, 30_000);

/// The side of the square pieces the rock is laid in.
pub const CHUNK_M: f32 = 32.0;
/// How far from the eye it is laid: its fine form with the rubble, and its
/// plain one, whose points lie twice as far apart.
#[cfg(not(target_arch = "wasm32"))]
pub const REACH: (f32, f32) = (56.0, 260.0);
#[cfg(target_arch = "wasm32")]
pub const REACH: (f32, f32) = (28.0, 120.0);
/// A piece is let go, or takes its other form, this share further out than
/// it took this one: nobody walking to and fro sees it flicker.
pub const HYSTERESIS: f32 = 1.12;
/// How many pieces are made at once.
#[cfg(not(target_arch = "wasm32"))]
pub const AT_ONCE: usize = 4;
#[cfg(target_arch = "wasm32")]
pub const AT_ONCE: usize = 1;
/// How long a frame is worked on them where there is no thread to spare.
pub const A_FRAME: std::time::Duration = std::time::Duration::from_micros(2500);
