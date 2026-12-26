//! UI panels (ui/chat.rs, ui/diagnostics.rs, ui/avatar/, ui/room/, ui/login/).

pub mod chat;

// Window geometry (positions AND default sizes) lives in
// `crate::ui::layout` since #833 - defaults are computed from the
// screen rect there, not pixel constants here.

/// Where the Feedback affordance sends people (#1291).
///
/// A `userinput.app` space, which is itself an ATProto app: the board
/// is an `app.userinput.space` record and every post an
/// `app.userinput.discussion` one, living in the same repo as this
/// project's own `network.symbios.overlands.*` records. So a person
/// who can sign in to Overlands can already post here with the
/// identity they arrived with - which is why the affordance is worth
/// having on the login screen as well as in game.
///
/// The DID is the owner's and the rkey is the space record's, so the
/// address is stable across a handle change. Do not "tidy" it into a
/// handle-based URL.
pub const FEEDBACK_URL: &str =
    "https://userinput.app/s/did:plc:z5yhcebtrvzblrojezn6pjgi/3mnx4ozkpex2s";

/// Interface-scale bounds for the #1259 f239 control, and the floor
/// and ceiling any persisted or keyboard-driven value is clamped to.
///
/// 0.8 is the smallest step that still leaves the 9-to-11 pt `Small`
/// tier readable; 2.0 is where the 1280x720 toolbar's ~1100 pt of
/// non-wrapping controls stop fitting at all (see #1261). Both ends
/// have to stay reachable BY THE SLIDER - a scale a user cannot undo
/// from inside the app is a lockout.
pub const UI_SCALE_MIN: f32 = 0.8;
pub const UI_SCALE_MAX: f32 = 2.0;

pub mod diagnostics {
    /// Severity → HUD colour `[R, G, B]` - the single map the diagnostics
    /// event-log tint, the anomaly badges/pills, the per-metric dots and the
    /// toolbar worst-active dot all read (C-6), so a warning is the same
    /// amber everywhere. Trace/Info are neutral greys; Warn amber, Error
    /// orange, Critical red.
    ///
    /// **Widened by #1259 f236.** The old ramp was three oranges: Warn
    /// `[210,170,90]` and Error `[210,120,90]` were identical in R and B,
    /// 50 apart in G, a 1.47:1 luminance ratio - and Error and Critical
    /// were 40 apart in channel-sum. Severity was legible only to
    /// somebody comparing two dots side by side. The steps now clear the
    /// palette's own distinctness bar AND fall monotonically in
    /// luminance (Warn 0.557 → Error 0.307 → Critical 0.182), so the
    /// ramp still ranks correctly in greyscale or under any of the
    /// dichromacies - hue is no longer carrying it alone.
    ///
    /// Trace was `[96,96,96]`: 2.71:1 against the window, under WCAG's
    /// 3:1 floor, on a tier that tints whole event-log lines.
    ///
    /// **Info quietened by #1271 f184.** It was `[220,220,220]` -
    /// 12.56:1 on the dark window against the Warn tier's 9.95:1, so
    /// the routine chatter was the brightest thing in the event log
    /// and an alarm line was quieter than the noise around it. An
    /// Info-severity line is secondary text, so the tier is now the
    /// dark palette's `text_weak` exactly (5.12:1, still clear of AA).
    /// `ui::theme::the_quiet_tiers_stay_inside_the_secondary_text_band`
    /// holds the rule for all three palettes; the ramp's ORDER is
    /// #1259's and is deliberately untouched.
    pub const SEVERITY_TRACE_RGB: [u8; 3] = [130, 130, 130];
    pub const SEVERITY_INFO_RGB: [u8; 3] = [140, 140, 140];
    pub const SEVERITY_WARN_RGB: [u8; 3] = [240, 190, 60];
    pub const SEVERITY_ERROR_RGB: [u8; 3] = [245, 110, 30];
    pub const SEVERITY_CRITICAL_RGB: [u8; 3] = [225, 45, 60];
}

pub mod login;

pub mod editor {
    /// Seconds of slider-idle time before the world / avatar editor
    /// flushes a pending edit into its `ResMut` change tick.
    ///
    /// Dragging an egui slider fires `changed()` every frame, which
    /// without debounce cascades into a per-frame terrain regen, room
    /// rebuild, and peer `RoomStateUpdate` / `AvatarStateUpdate`
    /// broadcast. Those rebuilds tear down in-flight foliage /
    /// splat-texture entities mid-generation, and the external
    /// `bevy_symbios_texture::poll_texture_tasks` panics when it tries
    /// to attach `TextureReady` to a despawned entity. Batching
    /// consecutive widget changes here drops the churn from ~60 Hz to
    /// ~4 Hz while staying imperceptible to the editor.
    pub const MENU_DEBOUNCE_SECS: f32 = 0.25;

    /// Seconds between refreshes of the record-size readout in the
    /// shared Save/Load/Reset row (#694). Each refresh serializes the
    /// full live record to count its bytes - cheap enough at 2 Hz even
    /// for a large room record, wasteful at 60 Hz.
    pub const SIZE_READOUT_REFRESH_SECS: f64 = 0.5;

    /// Undoable steps each editor's history ring holds beyond the
    /// baseline (#862; decision 2026-07-18). Each entry is a whole
    /// record clone.
    ///
    /// This used to say "typically under the 100 KiB publish soft
    /// budget - so 32 bounds a ring at a few MiB". It does not:
    /// [`crate::pds::record_size::SOFT_RECORD_BUDGET_BYTES`] measures
    /// the largest single PUBLISHED record after the manifest/child
    /// split (#697), while the ring stores the ASSEMBLED in-memory
    /// room. GothicHorror's seeded default is 348.6 KiB assembled
    /// against 53.9 KiB largest published, before anything is
    /// authored. So depth alone was never a memory bound and
    /// [`UNDO_RING_BUDGET_BYTES`] is the one that is (#1270 f417).
    pub const UNDO_DEPTH: usize = 32;

    /// Serialized bytes an editor's history ring may hold before the
    /// oldest entries are evicted, independently of [`UNDO_DEPTH`]
    /// (#1270 f417).
    ///
    /// 8 MiB. The heaviest seeded default assembles to 348.6 KiB, so
    /// this holds a little over twenty of the worst case the
    /// catalogue can produce and all 33 of anything ordinary - the
    /// bound only bites on a room far bigger than anything shipped,
    /// which is exactly when it needs to.
    ///
    /// Measured on the SERIALIZED form, which is a lower bound on the
    /// in-memory cost (`String`s, `Vec` capacity slack, a `HashMap`'s
    /// table). Wrong in the safe direction, and it matters most on
    /// wasm, where a transient high-water mark is permanent - the
    /// linear heap never gives memory back.
    pub const UNDO_RING_BUDGET_BYTES: usize = 8 * 1024 * 1024;

    /// Undoable steps the byte budget may never trim below (#1270
    /// f417). A single record larger than [`UNDO_RING_BUDGET_BYTES`]
    /// on its own would otherwise evict the ring down to the
    /// baseline, which is a silent removal of undo - and undo matters
    /// most in exactly the enormous world that would trigger it.
    pub const MIN_UNDO_DEPTH: usize = 2;
}

/// Transient toast notifications (`crate::ui::toast`, #819).
pub mod toast {
    /// Seconds a toast stays visible before pruning. Matches the 6 s
    /// the Diagnostics window's hand-rolled statuses used before they
    /// migrated onto this channel.
    pub const DURATION_SECS: f64 = 6.0;

    /// Queue cap: a burst past this drops the oldest entry. Toasts
    /// are glanceable feedback, not a log - the diagnostics event
    /// log is the durable record.
    pub const MAX_VISIBLE: usize = 6;

    // The Success dot colour moved to the semantic theme (#856):
    // `ui::theme::StatusPalette::ok`, shared with every other
    // success indicator in the app.

    /// Max text width before wrapping.
    pub const MAX_WIDTH: f32 = 320.0;

    /// Text length (chars) past which `Toasts::push` elides with an
    /// ellipsis (#1205). Toasts quote user-authored names and peer
    /// records; at `MAX_WIDTH` this is a handful of lines, so no
    /// string anyone wrote can cover the screen from the
    /// Foreground layer.
    pub const MAX_TEXT_CHARS: usize = 240;

    /// How far below the panel-free rect's TOP edge the toast stack
    /// begins, centred horizontally (#1286).
    ///
    /// **Why not a corner at all.** #1261 f43 moved the stack off the
    /// top-RIGHT because every right-anchored window in `ui::layout` -
    /// Chat, People, Inventory, Controls, Settings - opens in that
    /// corner, and the toast area is a real pointer area at
    /// `Order::Foreground`, so a stack of up to [`MAX_VISIBLE`] rows
    /// covered their title bars and ate clicks for the toast's full
    /// life. The bottom-right corner it moved to has no such
    /// neighbour, but it turned out to be **easy to miss on a large
    /// display**: the eye is on the middle of the screen and the
    /// feedback was in the far corner of a 5760-wide desktop.
    ///
    /// Centre-top is where a user is already looking and no window
    /// slot claims it - `SlotAnchor` is Left, Right or CenterLeft,
    /// and a CenterLeft editor's title bar starts well left of centre.
    ///
    /// 44 and not 8: `ui::modes`' movement-mode banner sits at the
    /// panel-free top + 8 with a popup frame, and it is a standing
    /// state cue that a transient message should not sit on top of.
    /// Measured from the PANEL-FREE rect, not `content_rect` - an
    /// anchored `Area` aligns within `content_rect`, which INCLUDES
    /// the toolbar panel, which is why anything anchored `CENTER_TOP`
    /// lands underneath it (the same trap `ui::layout`'s header
    /// records for windows).
    pub const TOP_OFFSET: f32 = 44.0;
}

/// Drag-to-place drop preview (`crate::ui::inventory::drop`, #831):
/// the ground ring that shows where an armed drag will land.
pub mod drop_preview {
    /// Ring + post colour when the release would place here
    /// [R, G, B, A] - the blob-edit "add" green family.
    pub const VALID_COLOR: [f32; 4] = [0.15, 0.85, 0.30, 0.9];
    /// Ring colour when the ground under the cursor can't take the
    /// drop (visiting someone else's overland) - the "carve" red.
    pub const INVALID_COLOR: [f32; 4] = [0.90, 0.15, 0.15, 0.9];
    /// Footprint radius when the dragged item has no catalogue
    /// clearance metadata (inventory blueprints).
    pub const DEFAULT_RADIUS_M: f32 = 0.75;
    /// Height of the vertical marker post above the hit point.
    pub const POST_HEIGHT_M: f32 = 1.5;
}

/// Gizmo snap increments (`crate::editor_gizmo::GizmoFramePref`,
/// #827): the defaults the Snap toggle starts from. Chosen for
/// building-scale alignment work - half-metre grid, 15° angles
/// (24 stops per turn), quarter scale steps.
pub mod gizmo_snap {
    pub const DISTANCE_M: f32 = 0.5;
    pub const ANGLE_DEG: f32 = 15.0;
    pub const SCALE: f32 = 0.25;
}

/// Click-to-pick face selection (`crate::editor_gizmo::face_pick`,
/// #961): the brief in-scene confirmation of which face a click
/// resolved.
pub mod face_pick {
    /// Wireframe colour [R, G, B, A] for the picked face's triangles.
    /// Cyan - deliberately none of the neighbouring signals: not the
    /// selection box's amber, not the blob proxies' add-green /
    /// carve-red, not the wireframe's blue-grey.
    pub const HIGHLIGHT_COLOR: [f32; 4] = [0.25, 0.95, 1.0, 0.9];

    /// Seconds the highlight stays up, fading out over its life. Long
    /// enough to read on a face the cursor is still covering, short
    /// enough that it never becomes scenery.
    pub const HIGHLIGHT_SECS: f64 = 0.7;

    /// Metres each outlined triangle is lifted along its own normal
    /// before drawing. Gizmo lines are depth-tested, and an outline
    /// drawn exactly on the surface it outlines z-fights into dashes;
    /// a hair's clearance reads as a clean wireframe at any distance a
    /// face is actually clickable from.
    pub const HIGHLIGHT_LIFT_M: f32 = 0.004;

    /// Triangle ceiling for the highlight. A face can be the whole
    /// surface of a subdivided sphere; drawing every edge of it would
    /// cost more than the confirmation is worth, so past this many
    /// triangles the outline is a representative sample of the face
    /// rather than all of it.
    pub const MAX_HIGHLIGHT_TRIANGLES: usize = 1500;
}

/// Overhead peer nametags (`crate::ui::nametag`, #1226): the only
/// in-world identity the product has.
///
/// The numbers are a legibility budget, not a taste: a tag has to be
/// readable at the distance you would actually decide to mute
/// somebody from, and must not turn a busy room into a wall of text.
pub mod nametag {
    /// Past this many metres a peer carries no tag at all. Chosen
    /// against the chat radius rather than the draw distance: a name
    /// you cannot act on is noise, and every social action in the
    /// product is addressed to somebody you can see.
    pub const MAX_DISTANCE_M: f32 = 60.0;

    /// Where the fade begins. The band between this and
    /// [`MAX_DISTANCE_M`] exists so a tag thins out as its owner
    /// walks away instead of blinking off mid-stride - a hard cutoff
    /// reads as a bug in exactly the frame the user is watching.
    pub const FADE_START_M: f32 = 35.0;

    /// Least alpha a drawn tag is given, so the fade never bottoms out
    /// into "present but invisible" - below this the tag is dropped.
    pub const MIN_ALPHA: f32 = 0.15;

    /// Clearance between the top of a peer's rendered bounds and the
    /// baseline of their tag, in metres. Enough that a tag does not
    /// sit on a hat, small enough that it still reads as attached to
    /// the body rather than floating over the scene.
    pub const HEAD_CLEARANCE_M: f32 = 0.35;

    /// Height above the chassis origin used when a peer has no
    /// rendered bounds yet - a body still resolving from the PDS, or
    /// a chassis whose meshes have not spawned. Roughly a person plus
    /// the clearance above; the tag is the only thing on screen for
    /// that peer, so it must not fall to the origin.
    pub const FALLBACK_HEIGHT_M: f32 = 2.2;

    /// Colour of the wire box drawn around the body of the peer whose
    /// roster row is under the pointer [R, G, B, A]. The identity
    /// accent (teal), deliberately NOT the editor's amber selection:
    /// hovering a person is not selecting an object, and the two
    /// boxes can be on screen at once.
    pub const FOCUS_BOX_COLOR: [f32; 4] = [0.18, 0.80, 0.78, 0.85];

    /// Floor on each axis of that box, so a flat or still-empty
    /// chassis draws a visible sliver rather than nothing.
    pub const MIN_FOCUS_BOX_EXTENT: f32 = 0.25;
}

/// In-scene selection highlight (`crate::editor_gizmo::highlight`,
/// #822 / W5): wire boxes around what the gizmo will affect.
pub mod selection_highlight {
    /// Box colour [R, G, B, A] for the selected node's subtree on the
    /// gizmo-hosting instance. Warm amber - the classic selection
    /// accent, distinct from the blob proxies' add-green/carve-red
    /// and the wireframe's cool blue-grey.
    pub const SELECTED_COLOR: [f32; 4] = [1.0, 0.82, 0.25, 0.95];

    /// Box colour for the OTHER live instances of the same blueprint
    /// node (a scattered generator edits every instance at once, so
    /// the blast radius is shown honestly - but dimly, one box per
    /// instance, so a 50-house scatter reads as context rather than
    /// noise).
    pub const SIBLING_COLOR: [f32; 4] = [1.0, 0.82, 0.25, 0.25];

    /// Floor on each box axis so flat/degenerate bounds (a card, an
    /// empty container) still draw a visible sliver.
    pub const MIN_BOX_EXTENT: f32 = 0.05;
}

/// In-scene BlobGroup element editing (#705): wireframe surface +
/// gizmo-draggable per-element proxies (`crate::editor_gizmo::blob`).
pub mod blob_edit {
    /// Additive-element proxy tint [R, G, B, A] (linear-ish sRGB floats).
    /// Green - "this element adds material". Alpha keeps the evaluated
    /// wireframe surface readable through the proxy.
    pub const PROXY_ADD_COLOR: [f32; 4] = [0.15, 0.85, 0.30, 0.28];
    /// Carve-element proxy tint. Red - "this element removes material".
    /// Slightly more opaque than [`PROXY_ADD_COLOR`]: carves sit inside
    /// the accumulated surface, so they need the extra presence to read
    /// through the wireframe shell.
    pub const PROXY_CARVE_COLOR: [f32; 4] = [0.90, 0.15, 0.15, 0.34];
    /// Alpha override applied to whichever element is selected for
    /// gizmo editing - same hue as its band, unmistakably brighter.
    pub const PROXY_SELECTED_ALPHA: f32 = 0.55;
    /// Wireframe line colour [R, G, B] of the swapped-in edge mesh. A
    /// cool pale blue-grey: visible against terrain, sky and the
    /// red/green proxies without reading as part of the model.
    pub const WIREFRAME_COLOR: [f32; 3] = [0.72, 0.82, 0.95];
    /// Minimum seconds between live re-mesh dispatches while an element
    /// drag is in progress. The SDF re-polygonization is CPU work (on
    /// WASM it shares the main thread), so the preview is throttled
    /// rather than per-frame.
    pub const PREVIEW_INTERVAL_SECS: f32 = 0.15;
    /// Grid-resolution cap for in-drag preview re-meshes. The committed
    /// mesh uses the authored resolution (≤48); the preview trades
    /// surface fidelity for a rebuild cheap enough to run mid-drag.
    pub const PREVIEW_MAX_RESOLUTION: u32 = 24;
}
