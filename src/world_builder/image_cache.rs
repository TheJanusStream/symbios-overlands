//! Coalescing cache for image bytes fetched from a [`SignSource`]. A
//! room scattering many [`Sign`](crate::pds::GeneratorKind::Sign) panels
//! that all point at the same source - a banner repeated across a market
//! stall row, ten doorplates carrying a guild logo, every tile of a
//! gallery wall holding the same artist's pfp - would otherwise issue one
//! HTTPS round trip and one image decode per panel. Here, the first
//! panel records a `Pending` task and every later panel sharing that
//! source key enqueues its material on the pending list. When the task
//! finishes, the poll system paints the resulting texture into every
//! queued material at once and promotes the entry to `Ready` so any
//! *future* panel pointing at the same source paints synchronously
//! without a fetch.
//!
//! Three resolver paths land here, all keyed by the same
//! [`SignSourceKey`]:
//!
//! * **URL** - direct HTTPS GET via the project's shared `reqwest`
//!   client. CORS is the host's responsibility on web; a server that
//!   doesn't serve `Access-Control-Allow-Origin: *` produces a fetch
//!   error and the panel falls back to its tint colour. The failure is
//!   RECORDED, on the entry, as [`BlobImageEntry::Failed`] (#1246): this
//!   line used to say "logged once", and it was the whole defect - the
//!   log is a console line the deployed web user never opens, and the
//!   owner is the only person who can fix a broken source.
//! * **AtprotoBlob** - resolves the DID's PDS, then calls
//!   `com.atproto.sync.getBlob?did=…&cid=…`. Same path Portal's avatar
//!   fetch already uses for WASM, lifted here so any blob CID works,
//!   not just `app.bsky.actor.profile.avatar`.
//! * **DidPfp** - fetches `app.bsky.actor.getProfile` for the DID, then
//!   resolves the avatar URL through the same fallback Portal already
//!   has. Equivalent to what Portal does today, but pluggable into any
//!   [`Sign`](crate::pds::GeneratorKind::Sign) generator rather than
//!   only the Portal top face.
//!
//! `IoTaskPool` is the right home for a blocking ATProto HTTP fetch; the
//! compute pool is sized to physical cores and pinning every worker on a
//! socket read would hang procedural texture / terrain generation.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::tasks::{IoTaskPool, Task};
use std::collections::{HashMap, VecDeque};

use crate::pds::SignSource;
use crate::weathered::WeatheredMaterial;

use super::asset_failure::{AssetFailure, AssetFetchError, AssetStatus};
use super::words::{Board, WordsArt, request_words};

/// Hard cap on the number of bytes a single fetched image body may
/// contribute to the cache. A hostile [`Sign`](crate::pds::GeneratorKind::Sign)
/// or [`ParticleSystem`](crate::pds::GeneratorKind::ParticleSystem) can
/// otherwise point at an infinite stream (`/dev/zero` over HTTP) or a
/// multi-gigabyte payload and OOM every connecting client. 16 MiB
/// comfortably covers any reasonable PNG/JPEG/WebP atlas while staying
/// well below the headroom of low-end WebGL clients.
pub const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;

/// Maximum number of distinct source keys held in the cache before
/// FIFO-evicting the oldest entry. Without a bound, an attacker can
/// stream `AvatarStateUpdate`s carrying a fresh randomised
/// [`SignSource::Url`] every frame and force every guest's client to
/// stash unbounded textures in RAM/VRAM. Evicting a cache entry does
/// not unpaint live materials - the `Image` asset stays alive via the
/// material's strong handle - so the only cost of eviction is that a
/// later request for the same URL has to re-fetch.
pub const MAX_CACHE_ENTRIES: usize = 256;

/// Maximum decoded bytes the cache will hold across all its `Ready`
/// entries before FIFO-evicting, independent of the entry count.
///
/// **Why a count was never a memory bound (#1128).** Entries are not a fixed
/// size: [`MAX_CACHE_ENTRIES`] of them at the old decode ceiling was
/// 256 × 64 MiB ≈ 16 GiB of permitted decoded pixels, and even a careless
/// room of twenty 4K signs was ~1.3 GiB - in a project whose entire record
/// budget is 100 KiB. The two levers that make the policy mean something are
/// this budget and [`SIGN_WORKING_DIMENSION`] below: the working size caps
/// what one entry can be, and this caps what all of them together can be.
///
/// 192 MiB is roughly forty-eight full-size sign panels, far past any room a
/// person would build and far below what a low-end WebGL client can lose.
pub const MAX_CACHE_BYTES: usize = 192 * 1024 * 1024;

/// Edge length a fetched sign / particle image is downscaled to before it
/// reaches `Assets<Image>`.
///
/// These are diffuse panels seen at room distance, not reference plates, and
/// 2048 is already more texels than a sign occupies on screen at any sane
/// camera. What it replaces is the source's own dimensions, which are chosen
/// by whoever wrote the record: a 4096-square source is 64 MiB of RGBA in the
/// heap and 64 MiB of VRAM pinned by the sign's material for as long as the
/// panel is in the room. At 2048 that is 16 MiB, and the arithmetic behind
/// [`MAX_CACHE_BYTES`] closes.
pub const SIGN_WORKING_DIMENSION: u32 = 2048;

/// How many fetched images this build will decode in one frame.
///
/// **Why a count and not a time budget (#1128).** The decode is the expensive
/// half of the fetch - the transfer already runs off-thread, but
/// `image::load_from_memory` runs wherever the poll system runs, and on wasm
/// that is the one thread the frame loop is on (`IoTaskPool` there is
/// `spawn_local`, so moving the decode into the task would move it nowhere).
/// A room whose signs all resolve on the same frame therefore froze every
/// visitor for the sum of its decodes, and a hostile room of 256 sources
/// froze them for as long as it liked - long enough that a visitor could not
/// even walk out. You cannot know what a decode costs until you have done it,
/// so a time budget can only ever stop *after* the frame is already spent;
/// a count stops before. One per frame turns a single unbounded freeze into
/// panels appearing over successive frames, which is both survivable and
/// legible as loading.
pub const MAX_DECODES_PER_FRAME: usize = 1;

/// Sampler filter applied when an [`Image`] is registered in
/// `Assets<Image>`. Mirrors [`crate::pds::TextureFilter`] but lives in
/// the world-builder layer so the cache module doesn't need to depend
/// on the open-union forward-compat fallback (every cache request
/// resolves to a concrete filter, with `Linear` standing in for any
/// forward-compat `Unknown` value at the call site).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum SamplerFilter {
    #[default]
    Linear,
    Nearest,
}

impl SamplerFilter {
    /// Resolve a record-layer [`crate::pds::TextureFilter`] to the
    /// engine-side sampler filter. Unknown forward-compat values fall
    /// back to Linear so a forward-compat record renders smooth-filtered.
    pub fn from_record(filter: &crate::pds::TextureFilter) -> Self {
        match filter {
            crate::pds::TextureFilter::Nearest => SamplerFilter::Nearest,
            crate::pds::TextureFilter::Linear | crate::pds::TextureFilter::Unknown => {
                SamplerFilter::Linear
            }
        }
    }

    fn as_image_filter(self) -> ImageFilterMode {
        match self {
            SamplerFilter::Linear => ImageFilterMode::Linear,
            SamplerFilter::Nearest => ImageFilterMode::Nearest,
        }
    }
}

/// Cache key for a [`SignSource`]. Mirrors the open-union variants but
/// drops `Unknown` (which never resolves to a fetchable resource - it
/// represents a forward-compat record from a future engine version).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SignSourceKey {
    Url(String),
    AtprotoBlob { did: String, cid: String },
    DidPfp(String),
}

impl SignSourceKey {
    /// Try to derive a cache key from a [`SignSource`]. Returns `None`
    /// for `Unknown` and for inputs whose required fields are empty
    /// (e.g. a placeholder `Url` with no URL set yet - fetching an
    /// empty string would 404 every time and we'd spin the cache).
    pub fn from_source(source: &SignSource) -> Option<Self> {
        match source {
            // A texture drawn here has an address nobody is at (#2095).
            SignSource::Url { url } if crate::pds::drawn_texture::is_drawn_address(url) => None,
            SignSource::Url { url } if !url.is_empty() => Some(SignSourceKey::Url(url.clone())),
            SignSource::AtprotoBlob { did, cid } if !did.is_empty() && !cid.is_empty() => {
                Some(SignSourceKey::AtprotoBlob {
                    did: did.clone(),
                    cid: cid.clone(),
                })
            }
            SignSource::DidPfp { did } if !did.is_empty() => {
                Some(SignSourceKey::DidPfp(did.clone()))
            }
            _ => None,
        }
    }

    /// Whether following this source means talking to a host somebody else
    /// chose (#1248 f298).
    ///
    /// `AtprotoBlob` and `DidPfp` resolve inside the identity infrastructure
    /// the session is already using, so they disclose nothing a session does
    /// not disclose anyway. Only a bare web address hands a third party the
    /// viewer's presence, which is what the preference is about.
    pub fn is_external(&self) -> bool {
        matches!(self, Self::Url(_))
    }

    /// The identity a diagnostic line names. Not a UI label - the editor
    /// prints the field the owner typed, which it already has.
    pub fn describe(&self) -> String {
        match self {
            Self::Url(url) => url.clone(),
            Self::AtprotoBlob { did, cid } => format!("{did}/{cid}"),
            Self::DidPfp(did) => format!("{did} (profile picture)"),
        }
    }
}

/// A material a fetched image is painted onto: a plain one (a sign, a
/// portal's top, a particle) or a world part's, drawn under the weather
/// (#1686). Either way the image lands in its `base_color_texture`.
#[derive(Clone, Debug)]
pub enum PaintTarget {
    Standard(Handle<StandardMaterial>),
    Weathered(Handle<WeatheredMaterial>),
}

impl PaintTarget {
    /// Paint `image` onto this material, wherever it is kept.
    fn paint(
        &self,
        standard: &mut Assets<StandardMaterial>,
        weathered: &mut Assets<WeatheredMaterial>,
        image: &Handle<Image>,
    ) {
        match self {
            Self::Standard(handle) => {
                if let Some(mut mat) = standard.get_mut(handle) {
                    mat.base_color_texture = Some(image.clone());
                }
            }
            Self::Weathered(handle) => {
                if let Some(mut mat) = weathered.get_mut(handle) {
                    mat.base.base_color_texture = Some(image.clone());
                }
            }
        }
    }
}

impl PaintTarget {
    /// [`Self::paint`] for a picture that has the board's colour in it
    /// already (#2084): the material's own would tint the letters.
    pub(super) fn paint_untinted(
        &self,
        standard: &mut Assets<StandardMaterial>,
        weathered: &mut Assets<WeatheredMaterial>,
        image: &Handle<Image>,
    ) {
        match self {
            Self::Standard(handle) => PaintInto::Standard(standard, handle),
            Self::Weathered(handle) => PaintInto::Weathered(weathered, handle),
        }
        .paint_untinted(image.clone());
    }
}

/// The material a request paints, with the store it is kept in, for a
/// cache hit's paint there and then.
pub enum PaintInto<'a> {
    Standard(
        &'a mut Assets<StandardMaterial>,
        &'a Handle<StandardMaterial>,
    ),
    Weathered(
        &'a mut Assets<WeatheredMaterial>,
        &'a Handle<WeatheredMaterial>,
    ),
}

impl PaintInto<'_> {
    /// The material, to wait on a fetch.
    pub(super) fn target(&self) -> PaintTarget {
        match self {
            Self::Standard(_, handle) => PaintTarget::Standard((*handle).clone()),
            Self::Weathered(_, handle) => PaintTarget::Weathered((*handle).clone()),
        }
    }

    /// [`PaintTarget::paint_untinted`], now.
    pub(super) fn paint_untinted(self, image: Handle<Image>) {
        let whiten = |material: &mut StandardMaterial| {
            material.base_color = Color::WHITE;
            material.base_color_texture = Some(image);
        };
        match self {
            Self::Standard(materials, handle) => {
                if let Some(mut mat) = materials.get_mut(handle) {
                    whiten(&mut mat);
                }
            }
            Self::Weathered(materials, handle) => {
                if let Some(mut mat) = materials.get_mut(handle) {
                    whiten(&mut mat.base);
                }
            }
        }
    }

    /// Paint `image` onto the material now.
    fn paint(self, image: Handle<Image>) {
        match self {
            Self::Standard(materials, handle) => {
                if let Some(mut mat) = materials.get_mut(handle) {
                    mat.base_color_texture = Some(image);
                }
            }
            Self::Weathered(materials, handle) => {
                if let Some(mut mat) = materials.get_mut(handle) {
                    mat.base.base_color_texture = Some(image);
                }
            }
        }
    }
}

/// Cache entry per [`SignSourceKey`]: either a list of materials waiting
/// on the in-flight fetch, or a finished `Handle<Image>` ready to paint
/// synchronously.
pub enum BlobImageEntry {
    /// HTTPS / blob fetch is in flight. Each subsequent caller for this
    /// source pushes its material here so the poll system can drain them
    /// all on completion.
    Pending(Vec<PaintTarget>),
    /// Image is GPU-resident. Subsequent callers paint synchronously by
    /// cloning the handle into their own material. `decoded_bytes` is what
    /// this entry contributes to [`MAX_CACHE_BYTES`] - carried on the entry
    /// rather than recomputed, because once the image is `RENDER_WORLD`-only
    /// its pixel buffer is gone and its size can no longer be asked for.
    Ready {
        image: Handle<Image>,
        decoded_bytes: usize,
    },
    /// The fetch (or the decode) gave up, and this is why and when.
    ///
    /// **The entry survives the failure (#1246, #1247).** It used to be
    /// removed, which meant two things at once: nothing could say what went
    /// wrong - a pending, a failed and a never-configured Sign were the same
    /// brown plane - and the next requester took the `None` arm and spawned
    /// the whole fetch again, so a dead URL was re-requested for as long as
    /// anything kept asking. Keeping the entry is what gives the status line
    /// something to read and the backoff somewhere to live.
    Failed(AssetFailure),
}

/// Cache key combining a source identity with its sampler filter. Two
/// requests for the same URL with different filters produce two
/// distinct GPU images so a smooth-Linear panel and a Nearest pixel-
/// art panel can coexist. The fetched bytes are still shared at the
/// network layer - the second filter request hits the same in-flight
/// task and replays the bytes through a second decode pass.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlobImageKey {
    pub source: SignSourceKey,
    pub filter: SamplerFilter,
}

/// Source-keyed coalescing cache for image fetches. Cleared at logout and
/// when portal travel lands in a new room (`player::portal`, #1204) so a
/// new room can re-fetch sources that may have updated upstream - most
/// relevant for `DidPfp`, which is intentionally self-updating. The
/// room's own recompile does NOT clear it: a recompile within one world
/// is meant to hit.
///
/// Bounded on two axes: [`MAX_CACHE_ENTRIES`] keys and [`MAX_CACHE_BYTES`] of
/// decoded pixels. Insert order is tracked in a secondary `VecDeque`; when a
/// new entry would breach either bound, the oldest entries are dropped from
/// both the map and the deque until it fits. Reads do not refresh order
/// (FIFO, not LRU) - keeping the bookkeeping cheap on the read path.
#[derive(Resource)]
pub struct BlobImageCache {
    pub by_source: HashMap<BlobImageKey, BlobImageEntry>,
    insert_order: VecDeque<BlobImageKey>,
    /// Running sum of every `Ready` entry's `decoded_bytes`. Maintained by
    /// the three mutators below rather than folded on demand, so the read
    /// path stays free and the invariant has exactly three places to hold.
    decoded_bytes: usize,
    /// `Time::elapsed_secs_f64` as of the last [`poll_blob_image_tasks`]
    /// tick, so the request path can ask whether a [`BlobImageEntry::Failed`]
    /// entry's backoff has elapsed.
    ///
    /// A field rather than a `Time` parameter because
    /// [`request_blob_image_filtered`] is called from inside the world
    /// compiler's unit builders, which are handed a context struct and not a
    /// `SystemParam` list; threading a clock through six generator call
    /// sites to answer one question would have been the wrong shape. The
    /// poll system stamps it through `bypass_change_detection` - a clock
    /// that dirtied the resource every frame would defeat every
    /// `Changed<BlobImageCache>` reader (#879's guarded-dirty rule).
    now: f64,
    /// The viewer's `LocalSettings::load_external_assets`, stamped the same
    /// way and for the same reason (#1248 f298). Held here rather than read
    /// where the decision is made, because the decision is made inside the
    /// world compiler's unit builders, which have no `SystemParam` list.
    allow_external: bool,
    /// Whether the viewer is a guest (#1970), stamped the same way: a
    /// [`SignSource::DidPfp`] fetched for a guest leaves out the picture of
    /// an account that asked apps not to show it to people who are not
    /// signed in. Default false; a guest's visit is stamped before its
    /// world's first compile, as `allow_external` is.
    for_guest: bool,
    /// The world's banner (#1783), drawn by [`crate::banner`]: what every
    /// [`SignSource::WorldBanner`] request paints, never fetched. Handed in
    /// once, when the image exists ([`Self::set_world_banner`]); a request
    /// before then waits in `banner_waiting`. Kept across [`Self::clear`] -
    /// it is no fetch, and it is redrawn in place for the next world.
    world_banner: Option<Handle<Image>>,
    banner_waiting: Vec<PaintTarget>,
    /// The words of signs (#2084), drawn here and never fetched either.
    pub(super) words: WordsArt,
    /// Whether anything has asked for a picture at a web address since the
    /// last [`Self::clear`] or [`Self::forget_asked_external`], allowed or
    /// refused (#1976): what tells a switch of outside media whether the
    /// world on screen has anything the switch could change.
    asked_external: bool,
    /// Nothing is fetched at all ([`Self::ask_nobody`]).
    quiet: bool,
}

/// Manual, because `allow_external` must default to TRUE (#1248 f298).
///
/// `stamp_asset_policy` corrects it within a frame, but a `bool`'s own
/// default is `false`, and a cache that started life refusing every web
/// address would drop every request issued before that first stamp - which
/// on a room load is the whole first compile.
impl Default for BlobImageCache {
    fn default() -> Self {
        Self {
            by_source: HashMap::new(),
            insert_order: VecDeque::new(),
            decoded_bytes: 0,
            now: 0.0,
            allow_external: true,
            for_guest: false,
            world_banner: None,
            banner_waiting: Vec::new(),
            words: WordsArt::default(),
            asked_external: false,
            quiet: false,
        }
    }
}

impl BlobImageCache {
    /// Fetch no picture, from anywhere: for a region that is only seen through
    /// an opening (#2102), whose pictures are the visit's to load.
    pub(crate) fn ask_nobody(&mut self) {
        self.quiet = true;
    }

    pub fn clear(&mut self) {
        self.by_source.clear();
        self.insert_order.clear();
        self.decoded_bytes = 0;
        self.banner_waiting.clear();
        self.words.clear();
        self.asked_external = false;
    }

    /// Whether a picture at a web address was asked for since the last
    /// clear, allowed or refused (#1976).
    pub fn asked_external(&self) -> bool {
        self.asked_external
    }

    /// Start counting web-address requests afresh: a rebuild asks again for
    /// everything the world shows (#1976).
    pub fn forget_asked_external(&mut self) {
        self.asked_external = false;
    }

    /// The world's banner image, once [`crate::banner`] has handed it in.
    pub fn world_banner(&self) -> Option<&Handle<Image>> {
        self.world_banner.as_ref()
    }

    /// Hand in the world's banner image (#1783), and paint it on every
    /// material that asked for it before it existed.
    pub fn set_world_banner(
        &mut self,
        image: Handle<Image>,
        standard: &mut Assets<StandardMaterial>,
        weathered: &mut Assets<WeatheredMaterial>,
    ) {
        for target in self.banner_waiting.drain(..) {
            target.paint(standard, weathered, &image);
        }
        self.world_banner = Some(image);
    }

    /// Decoded bytes currently held across all `Ready` entries.
    pub fn decoded_bytes(&self) -> usize {
        self.decoded_bytes
    }

    /// Publish the current elapsed time for the request path's backoff
    /// question. See [`Self::now`].
    pub fn stamp_now(&mut self, now: f64) {
        self.now = now;
    }

    /// Publish the viewer's external-asset preference. See
    /// [`Self::allow_external`].
    pub fn stamp_external(&mut self, allow: bool) {
        self.allow_external = allow;
    }

    /// Publish whether the viewer is a guest. See [`Self::for_guest`].
    pub fn stamp_guest(&mut self, guest: bool) {
        self.for_guest = guest;
    }

    /// Whether a profile picture is fetched for a guest's eyes.
    #[cfg(test)]
    pub(crate) fn fetches_for_guest(&self) -> bool {
        self.for_guest
    }

    /// Whether this cache will follow a bare web address right now.
    pub fn allows_external(&self) -> bool {
        self.allow_external
    }

    /// How this source stands right now - the one question every asset
    /// surface asks (#1246). `None` when nothing has ever requested it,
    /// which for a Sign means the source is empty or unrecognised.
    pub fn status(&self, key: &BlobImageKey) -> Option<AssetStatus> {
        match self.by_source.get(key)? {
            BlobImageEntry::Pending(_) => Some(AssetStatus::Pending),
            BlobImageEntry::Ready { .. } => Some(AssetStatus::Ready),
            BlobImageEntry::Failed(failure) => Some(AssetStatus::Failed(*failure)),
        }
    }

    /// Drop a [`BlobImageEntry::Failed`] entry so the next requester starts
    /// a fresh attempt - the whole of "Retry now" (#1247 f346). A `Pending`
    /// or `Ready` entry is left alone: there is nothing to retry, and
    /// dropping a `Ready` one would re-download a working image.
    pub fn clear_failure(&mut self, key: &BlobImageKey) -> bool {
        if matches!(self.by_source.get(key), Some(BlobImageEntry::Failed(_))) {
            self.remove(key);
            return true;
        }
        false
    }

    /// Every source that has failed, for the diagnostics gauge and for the
    /// editor's "N sources could not be loaded" summary.
    pub fn failures(&self) -> impl Iterator<Item = (&BlobImageKey, &AssetFailure)> {
        self.by_source.iter().filter_map(|(k, e)| match e {
            BlobImageEntry::Failed(f) => Some((k, f)),
            _ => None,
        })
    }

    /// Insert (or replace) `entry` for `key`, first evicting oldest-first
    /// until the cache has room for it under both bounds. Replacing an
    /// existing key (e.g. `Pending` → `Ready`) leaves its order position
    /// alone so a recently-completed entry isn't artificially kept around
    /// longer than the FIFO would otherwise allow.
    pub fn insert_bounded(&mut self, key: BlobImageKey, entry: BlobImageEntry) {
        let incoming = entry_bytes(&entry);
        let replacing = self.by_source.contains_key(&key);
        if !replacing {
            while self.insert_order.len() >= MAX_CACHE_ENTRIES {
                if !self.evict_oldest() {
                    break;
                }
            }
        }
        // The byte bound is checked for a promotion too: `Pending → Ready` is
        // where bytes actually arrive, and it is not a fresh insert, so an
        // entry-count-only guard would let a room of large signs walk the
        // total up without ever tripping anything.
        let outgoing = self
            .by_source
            .get(&key)
            .map(entry_bytes)
            .unwrap_or_default();
        while self.decoded_bytes + incoming > MAX_CACHE_BYTES + outgoing {
            // Never evict the key being inserted out from under itself - it
            // is about to be overwritten, and dropping its FIFO slot here
            // would re-queue it at the back on the way back in.
            if self.insert_order.front() == Some(&key) || !self.evict_oldest() {
                break;
            }
        }
        if !self.by_source.contains_key(&key) {
            self.insert_order.push_back(key.clone());
        }
        self.decoded_bytes = self.decoded_bytes + incoming - outgoing;
        self.by_source.insert(key, entry);
    }

    /// Drop the oldest entry. Returns false when there was nothing to drop,
    /// which is the only thing that can end the eviction loops above.
    fn evict_oldest(&mut self) -> bool {
        match self.insert_order.pop_front() {
            Some(oldest) => {
                if let Some(entry) = self.by_source.remove(&oldest) {
                    self.decoded_bytes = self.decoded_bytes.saturating_sub(entry_bytes(&entry));
                }
                true
            }
            None => false,
        }
    }

    /// Remove the entry for `key` from both the map and the
    /// insertion-order deque. Returns the removed entry if any.
    pub fn remove(&mut self, key: &BlobImageKey) -> Option<BlobImageEntry> {
        let removed = self.by_source.remove(key);
        if let Some(entry) = removed.as_ref() {
            self.decoded_bytes = self.decoded_bytes.saturating_sub(entry_bytes(entry));
            self.insert_order.retain(|k| k != key);
        }
        removed
    }
}

/// What an entry contributes to the byte budget. A `Pending` entry holds a
/// list of material handles and no pixels; only a decoded image counts.
fn entry_bytes(entry: &BlobImageEntry) -> usize {
    match entry {
        BlobImageEntry::Pending(_) | BlobImageEntry::Failed(_) => 0,
        BlobImageEntry::Ready { decoded_bytes, .. } => *decoded_bytes,
    }
}

/// In-flight image fetch task, attached to a throwaway entity so the
/// task survives across room rebuilds and is naturally GC'd when its
/// despawn-on-completion runs. Carries the cache key (source + filter)
/// so the poll system can route the result back into the cache and
/// build an Image with the right sampler descriptor.
///
/// `fetched` is the landing pad for a body that arrived on a frame whose
/// [`MAX_DECODES_PER_FRAME`] budget was already spent. Polling a task
/// consumes its result, so the bytes have to be held somewhere until their
/// turn; holding them here keeps them attached to the request they belong to
/// and keeps them despawning with it if the room changes underneath.
#[derive(Component)]
pub struct BlobImageTask {
    pub key: BlobImageKey,
    pub task: Task<super::blob_fetch::FetchedBytes>,
    pub fetched: Option<Vec<u8>>,
    /// The failure this attempt is a retry of, if any - the input to the
    /// next [`AssetFailure::after`] so the wait keeps doubling instead of
    /// restarting at the base every time (#1247).
    pub previous: Option<AssetFailure>,
    /// Whether this fetch is for a guest's eyes (#1970,
    /// [`BlobImageCache::for_guest`]), as handed to the fetch itself.
    pub for_guest: bool,
}

/// Resolve a [`SignSource`] to a `Handle<Image>` painting on the
/// material `into` names, using the default (`Linear`) sampler filter.
/// Sign generators, the Portal top-face pfp and a world part's referenced
/// texture use this path. For particles that need pixel-art `Nearest`
/// filtering, see [`request_blob_image_filtered`].
pub fn request_blob_image(
    commands: &mut Commands,
    cache: &mut BlobImageCache,
    into: PaintInto<'_>,
    source: &SignSource,
) {
    request_blob_image_filtered(commands, cache, into, source, SamplerFilter::Linear);
}

/// Resolve a [`SignSource`] + sampler-filter pair to a
/// `Handle<Image>`. Returns immediately for cache hits; for cache
/// misses the material is enqueued and a fetch task is spawned (or
/// attached to an existing pending entry for the same source+filter)
/// so completion lands on every queued material at once. No-ops for
/// `SignSource::Unknown` and for sources with empty required fields.
pub fn request_blob_image_filtered(
    commands: &mut Commands,
    cache: &mut BlobImageCache,
    into: PaintInto<'_>,
    source: &SignSource,
    filter: SamplerFilter,
) {
    // This world's banner (#1783): drawn here, never fetched.
    if matches!(source, SignSource::WorldBanner) {
        match &cache.world_banner {
            Some(image) => into.paint(image.clone()),
            None => cache.banner_waiting.push(into.target()),
        }
        return;
    }
    // Words (#2084): drawn here too. A sign asks with its own board and
    // size (`super::sign`); anything else that shows some gets a white sheet.
    if let SignSource::Text(words) = source {
        request_words(cache, into, words, Board::Painted([255; 3]), [1.0, 1.0]);
        return;
    }
    if cache.quiet {
        return;
    }
    let Some(source_key) = SignSourceKey::from_source(source) else {
        return;
    };
    let key = BlobImageKey {
        source: source_key,
        filter,
    };
    if key.source.is_external() {
        // Whether the policy could change what this world shows (#1976).
        cache.asked_external = true;
    }
    // The viewer declined to talk to hosts other people chose (#1248 f298).
    // No entry is written: nothing failed, and the editor reports
    // `AssetStatus::Blocked` from the preference itself, so flipping the
    // setting back on needs no cache surgery.
    if key.source.is_external() && !cache.allow_external {
        return;
    }

    // A failure whose backoff has elapsed is carried into the retry so the
    // wait keeps doubling; one still inside its wait is a HIT, and the
    // material simply keeps its tint (#1247 f346).
    let previous = match cache.by_source.get_mut(&key) {
        // Cache hit - paint synchronously.
        Some(BlobImageEntry::Ready { image, .. }) => {
            into.paint(image.clone());
            return;
        }
        // Fetch already in flight - enqueue.
        Some(BlobImageEntry::Pending(list)) => {
            list.push(into.target());
            return;
        }
        Some(BlobImageEntry::Failed(failure)) => {
            if !failure.may_retry(cache.now) {
                return;
            }
            Some(*failure)
        }
        // First requester for this key.
        None => None,
    };

    cache.insert_bounded(key.clone(), BlobImageEntry::Pending(vec![into.target()]));
    spawn_image_fetch(commands, key, previous, cache.for_guest);
}

/// Spawn the `IoTaskPool` fetch for `key`, carrying `previous` so the poll
/// system can continue an existing doubling rather than restarting it, and
/// `for_guest` ([`BlobImageCache::for_guest`]) into the fetch.
fn spawn_image_fetch(
    commands: &mut Commands,
    key: BlobImageKey,
    previous: Option<AssetFailure>,
    for_guest: bool,
) {
    let pool = IoTaskPool::get();
    let source_for_task = key.source.clone();
    let task = pool.spawn(async move {
        let fut = fetch_bytes_for(source_for_task, for_guest);
        crate::config::http::run_or(fut, Err(AssetFetchError::TimedOut)).await
    });
    commands.spawn(BlobImageTask {
        key,
        task,
        fetched: None,
        previous,
        for_guest,
    });
}

/// Drain finished blob image fetches and paint the resulting texture
/// onto every material that was waiting on this source. A failed fetch
/// leaves a [`BlobImageEntry::Failed`] entry carrying the reason and the
/// doubling wait, so the surface that shows the image can say what
/// happened and the next requester does not re-issue the fetch
/// immediately (#1246, #1247).
pub fn poll_blob_image_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut BlobImageTask)>,
    mut images: ResMut<Assets<Image>>,
    (mut materials, mut weathered): (
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<WeatheredMaterial>>,
    ),
    mut cache: ResMut<BlobImageCache>,
    time: Res<Time>,
    mut report: super::asset_failure::AssetReport,
) {
    let now = time.elapsed_secs_f64();
    // Through the bypass: a clock stamped on the resource itself would mark
    // `BlobImageCache` changed every single frame.
    cache.bypass_change_detection().stamp_now(now);
    let mut reporter = report.at(now);
    // Decodes done this frame. Fetches that land past the budget park their
    // bytes on their own component and are picked up on a later frame - see
    // [`MAX_DECODES_PER_FRAME`] for why the budget counts decodes rather than
    // measuring their time.
    let mut decoded_this_frame = 0usize;

    for (entity, mut task) in tasks.iter_mut() {
        // Bytes already in hand from an earlier frame take precedence over a
        // fresh poll: a parked body must not be able to wait behind a queue
        // that keeps growing, or a busy room would starve its oldest signs.
        let result: super::blob_fetch::FetchedBytes = match task.fetched.take() {
            Some(bytes) => Ok(bytes),
            None => {
                let Some(result) =
                    futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
                else {
                    continue;
                };
                result
            }
        };

        // Outside media switched off while this fetch was out (#1976): the
        // bytes come from a host the viewer no longer allows, and nothing
        // that waited on them is painted - the world rebuilt under the
        // switch asked again and was refused. The entry goes with them, so
        // switching back on asks afresh.
        if task.key.source.is_external() && !cache.allow_external {
            commands.entity(entity).despawn();
            if matches!(
                cache.by_source.get(&task.key),
                Some(BlobImageEntry::Pending(_))
            ) {
                cache.remove(&task.key);
            }
            continue;
        }

        // A failed fetch costs nothing to retire, so it is settled below
        // regardless of the budget; only a body that needs decoding waits.
        if let Ok(bytes) = &result
            && decoded_this_frame >= MAX_DECODES_PER_FRAME
        {
            task.fetched = Some(bytes.clone());
            continue;
        }
        commands.entity(entity).despawn();

        // Take ownership of the pending list while leaving the entry's
        // FIFO position in `insert_order` intact - calling
        // `cache.remove` here would forfeit the slot, and the
        // subsequent `insert_bounded(Ready)` would then re-queue the
        // key at the back of the deque, artificially extending its
        // lifespan past what the documented FIFO contract allows. By
        // holding the slot we let `insert_bounded` take its
        // "key already present → leave order alone" path on
        // promotion.
        let pending = match cache.by_source.get_mut(&task.key) {
            Some(BlobImageEntry::Pending(list)) => std::mem::take(list),
            Some(BlobImageEntry::Ready { .. }) => {
                // Promoted by a duplicate task - drop this result.
                continue;
            }
            // Settled by a duplicate task's failure. Dropping this result
            // rather than overwriting keeps the attempt count honest: two
            // tasks for one key are one attempt at that source.
            Some(BlobImageEntry::Failed(_)) => continue,
            None => continue,
        };

        let bytes = match result {
            Ok(bytes) => bytes,
            Err(reason) => {
                // The entry SURVIVES: the reason is what the Sign panel and
                // the reference editors print, and the wait is what stops
                // the next requester re-issuing the fetch at once.
                record_image_failure(&mut cache, &mut reporter, &task, reason, now);
                continue;
            }
        };
        decoded_this_frame += 1;
        let dyn_img = match super::blob_fetch::decode_image_capped(
            &bytes,
            "Sign source",
            SIGN_WORKING_DIMENSION,
        ) {
            Ok(img) => img,
            Err(reason) => {
                record_image_failure(&mut cache, &mut reporter, &task, reason, now);
                continue;
            }
        };
        // Measured off the decoded frame, before `from_dynamic` consumes it:
        // this is the number the cache's byte budget is denominated in, and
        // it is also what the GPU texture will cost, since `from_dynamic`
        // uploads RGBA8.
        let decoded_bytes = (dyn_img.width() as usize)
            .saturating_mul(dyn_img.height() as usize)
            .saturating_mul(4);
        // `RENDER_WORLD`-only: these decoded images are bound straight to Sign /
        // particle materials and never sampled back on the CPU, so releasing the
        // CPU pixel buffer after the GPU upload saves the full decoded RGBA
        // (up to ~64 MiB for a 4K source) - significant on wasm, where freed
        // linear memory is never returned to the OS.
        let mut img = Image::from_dynamic(dyn_img, true, RenderAssetUsages::RENDER_WORLD);
        // Honour the requested sampler filter - Linear (default) gives
        // the soft filtering Sign panels and smooth particles want;
        // Nearest preserves crisp texel edges for pixel-art atlases.
        let filter = task.key.filter.as_image_filter();
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: filter,
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            address_mode_w: ImageAddressMode::ClampToEdge,
            ..default()
        });
        let img_handle = images.add(img);
        for target in pending {
            target.paint(&mut materials, &mut weathered, &img_handle);
        }
        cache.insert_bounded(
            task.key.clone(),
            BlobImageEntry::Ready {
                image: img_handle,
                decoded_bytes,
            },
        );
    }

    // The budget behind `MAX_CACHE_BYTES` becomes visible (#1246 f353):
    // `decoded_bytes()` existed and its only callers were its own tests.
    reporter.gauge_image_cache_bytes(cache.decoded_bytes());
}

/// Settle a failed attempt: keep the entry, carrying the reason and the
/// (doubled) wait, and report it once to the diagnostics surface.
///
/// The pending material handles are dropped here rather than held: nothing
/// will paint them, and the next room compile re-requests with fresh
/// handles anyway.
fn record_image_failure(
    cache: &mut BlobImageCache,
    reporter: &mut super::asset_failure::FailureReporter,
    task: &BlobImageTask,
    reason: AssetFetchError,
    now: f64,
) {
    let failure = AssetFailure::after(task.previous.as_ref(), reason, now);
    // A picture kept from a guest (#1970) is the account's wish, not a
    // fault: like a refused outside host, it is not counted or logged as a
    // failed fetch, so nothing reads it as one. The entry stays, so it is
    // never asked for again.
    if reason != AssetFetchError::HiddenFromGuests {
        reporter.record(
            super::asset_failure::AssetClass::Image,
            &task.key.source.describe(),
            reason,
        );
    }
    cache.insert_bounded(task.key.clone(), BlobImageEntry::Failed(failure));
}

/// Fetch the raw bytes for a source key. Routes by variant: URL hits
/// the URL directly, `AtprotoBlob` resolves the DID's PDS and calls
/// `getBlob`, `DidPfp` calls `app.bsky.actor.getProfile` and follows
/// the avatar URL the way `crate::avatar::fetch_avatar_bytes` already
/// does for the Portal top face - leaving out, for a guest (`for_guest`),
/// the picture of an account that asked not to be shown to people who are
/// not signed in (#1970).
async fn fetch_bytes_for(key: SignSourceKey, for_guest: bool) -> super::blob_fetch::FetchedBytes {
    let client = crate::config::http::default_client();
    match key {
        SignSourceKey::Url(url) => {
            super::blob_fetch::fetch_url_bytes(&client, &url, MAX_IMAGE_BYTES, "Sign").await
        }
        SignSourceKey::AtprotoBlob { did, cid } => {
            super::blob_fetch::fetch_blob_bytes(&client, &did, &cid, MAX_IMAGE_BYTES, "Sign").await
        }
        SignSourceKey::DidPfp(did) => {
            // Reuse the existing pfp fetcher rather than reimplementing the
            // bsky/atproto fork - `fetch_avatar_bytes` already handles the
            // wasm-vs-native CDN/CORS split.
            pfp_bytes(crate::avatar::fetch_avatar_bytes(did, for_guest).await)
        }
    }
}

/// What a profile-picture fetch means for the sign or portal waiting on it.
fn pfp_bytes(result: crate::avatar::AvatarFetchResult) -> super::blob_fetch::FetchedBytes {
    match result.bytes {
        Some(bytes) => Ok(bytes),
        // Kept from a guest (#1970): not a fault, and nothing to retry.
        None if result.hidden_from_guests => Err(AssetFetchError::HiddenFromGuests),
        // `failed` is the flag #1217 f326 added for exactly this
        // distinction: an account with no picture is not a broken
        // fetch, and telling the owner to check their URL when the
        // account simply has no avatar would send them hunting for
        // a fault that is not there.
        None if result.failed => Err(AssetFetchError::Unreachable),
        None => Err(AssetFetchError::NoPicture),
    }
}

// The capped HTTPS GET + ATProto `getBlob` fetch live in the shared
// `super::blob_fetch` module (#262) so the audio-cue cache reuses the
// exact same wasm/native streaming + OOM-guard path. `MAX_IMAGE_BYTES`
// is the image-side cap passed through.

#[cfg(test)]
mod tests {
    use super::*;

    fn url_key(s: &str) -> BlobImageKey {
        BlobImageKey {
            source: SignSourceKey::Url(s.to_string()),
            filter: SamplerFilter::Linear,
        }
    }

    /// `insert_bounded` evicts the oldest entry once `MAX_CACHE_ENTRIES`
    /// is reached so an attacker spamming randomised
    /// [`SignSource::Url`] values via `AvatarStateUpdate` can't grow the
    /// cache without bound. Replacing an existing key (e.g. Pending →
    /// Ready) must not count as a fresh insert.
    #[test]
    fn cache_evicts_oldest_when_over_capacity() {
        let mut cache = BlobImageCache::default();
        // Fill the cache exactly to capacity. Each insert must remain.
        for i in 0..MAX_CACHE_ENTRIES {
            cache.insert_bounded(
                url_key(&format!("https://example.test/{i}")),
                BlobImageEntry::Pending(Vec::new()),
            );
        }
        assert_eq!(cache.by_source.len(), MAX_CACHE_ENTRIES);
        assert_eq!(cache.insert_order.len(), MAX_CACHE_ENTRIES);
        assert!(
            cache
                .by_source
                .contains_key(&url_key("https://example.test/0")),
            "before overflow, the oldest entry should still be present"
        );

        // Push one over the cap. The oldest URL ("…/0") must be evicted
        // and the newcomer kept.
        cache.insert_bounded(
            url_key("https://example.test/overflow"),
            BlobImageEntry::Pending(Vec::new()),
        );
        assert_eq!(cache.by_source.len(), MAX_CACHE_ENTRIES);
        assert!(
            !cache
                .by_source
                .contains_key(&url_key("https://example.test/0")),
            "oldest entry must be evicted when overflowing"
        );
        assert!(
            cache
                .by_source
                .contains_key(&url_key("https://example.test/overflow")),
            "new entry must land in the cache"
        );

        // Replacing an existing key (Pending → Ready style) must not
        // re-add to the order deque (preserves FIFO position) and must
        // not evict another entry.
        let stable_key = url_key("https://example.test/1");
        let prior_order_len = cache.insert_order.len();
        cache.insert_bounded(stable_key.clone(), BlobImageEntry::Pending(Vec::new()));
        assert_eq!(cache.insert_order.len(), prior_order_len);
        assert!(cache.by_source.contains_key(&stable_key));
    }

    /// `remove` drops the entry from both the map and the insertion-
    /// order deque so a removed key isn't double-counted against the
    /// capacity ceiling on a subsequent insert.
    #[test]
    fn cache_remove_clears_insertion_order() {
        let mut cache = BlobImageCache::default();
        let k = url_key("https://example.test/x");
        cache.insert_bounded(k.clone(), BlobImageEntry::Pending(Vec::new()));
        assert_eq!(cache.insert_order.len(), 1);
        let _ = cache.remove(&k);
        assert!(cache.by_source.is_empty());
        assert!(cache.insert_order.is_empty());
    }

    /// Promoting a `Pending` entry to `Ready` via `insert_bounded` must
    /// preserve the entry's FIFO position. The previous
    /// `poll_blob_image_tasks` implementation called `remove` to extract
    /// the pending list, which forfeited the slot and let
    /// `insert_bounded` re-queue the key at the back - artificially
    /// extending the just-completed entry's lifespan past the FIFO bound.
    /// This test pins the documented contract.
    #[test]
    fn promotion_preserves_fifo_position() {
        let mut cache = BlobImageCache::default();
        let early = url_key("https://example.test/early");
        let middle = url_key("https://example.test/middle");
        let late = url_key("https://example.test/late");

        cache.insert_bounded(early.clone(), BlobImageEntry::Pending(Vec::new()));
        cache.insert_bounded(middle.clone(), BlobImageEntry::Pending(Vec::new()));
        cache.insert_bounded(late.clone(), BlobImageEntry::Pending(Vec::new()));

        // Promote the middle entry to Ready - order must not change.
        cache.insert_bounded(
            middle.clone(),
            BlobImageEntry::Ready {
                image: Handle::default(),
                decoded_bytes: 0,
            },
        );

        let order: Vec<&BlobImageKey> = cache.insert_order.iter().collect();
        assert_eq!(
            order,
            vec![&early, &middle, &late],
            "Pending → Ready promotion must leave the entry in its original FIFO slot"
        );
    }

    /// `clear` empties both the map and the order tracker so a room
    /// transition resets the cache cleanly without leaking stale
    /// insertion-order entries.
    #[test]
    fn cache_clear_resets_both_structures() {
        let mut cache = BlobImageCache::default();
        for i in 0..4 {
            cache.insert_bounded(
                url_key(&format!("https://example.test/{i}")),
                BlobImageEntry::Pending(Vec::new()),
            );
        }
        cache.clear();
        assert!(cache.by_source.is_empty());
        assert!(cache.insert_order.is_empty());
        assert_eq!(cache.decoded_bytes(), 0);
    }

    fn ready(bytes: usize) -> BlobImageEntry {
        BlobImageEntry::Ready {
            image: Handle::default(),
            decoded_bytes: bytes,
        }
    }

    /// The #1128 sequence the entry count could not see.
    ///
    /// A room's signs all point at large sources. Under the old policy the
    /// cache counted keys, so twenty of them was twenty entries - nowhere
    /// near the 256 cap - while being over a gigabyte of decoded pixels. Here
    /// the same twenty land under a byte budget and the oldest are evicted
    /// once the total would breach it, which is the only unit that describes
    /// what the cache actually costs.
    #[test]
    fn a_handful_of_large_entries_evicts_where_a_handful_of_small_ones_would_not() {
        let big = MAX_CACHE_BYTES / 4;
        let mut cache = BlobImageCache::default();
        for i in 0..6 {
            cache.insert_bounded(url_key(&format!("https://example.test/big{i}")), ready(big));
        }

        assert!(
            cache.decoded_bytes() <= MAX_CACHE_BYTES,
            "six quarter-budget entries must not all be resident: {} bytes held",
            cache.decoded_bytes()
        );
        assert!(
            cache.by_source.len() < 6,
            "the byte budget must have evicted something - an entry count of 6 \
             is nowhere near MAX_CACHE_ENTRIES and would have kept them all"
        );
        // FIFO: the survivors are the newest.
        assert!(
            cache
                .by_source
                .contains_key(&url_key("https://example.test/big5")),
            "the newest entry must survive its own insert"
        );
        assert!(
            !cache
                .by_source
                .contains_key(&url_key("https://example.test/big0")),
            "the oldest entry must be the one evicted"
        );
    }

    /// Small entries are still bounded by the key count, not the byte budget:
    /// the two limits are independent and the tighter one wins.
    #[test]
    fn many_tiny_entries_are_still_bounded_by_the_entry_count() {
        let mut cache = BlobImageCache::default();
        for i in 0..MAX_CACHE_ENTRIES + 8 {
            cache.insert_bounded(url_key(&format!("https://example.test/{i}")), ready(1024));
        }
        assert_eq!(cache.by_source.len(), MAX_CACHE_ENTRIES);
        assert!(cache.decoded_bytes() < MAX_CACHE_BYTES);
    }

    /// The promotion path is where bytes actually arrive - a fetch completes
    /// and a `Pending` entry becomes `Ready`. That is not a fresh insert, so
    /// a guard that only ran on new keys would let a room of large signs walk
    /// the total past the budget without ever tripping.
    #[test]
    fn promoting_pending_to_ready_is_charged_to_the_budget() {
        let mut cache = BlobImageCache::default();
        let key = url_key("https://example.test/sign");
        cache.insert_bounded(key.clone(), BlobImageEntry::Pending(Vec::new()));
        assert_eq!(cache.decoded_bytes(), 0, "a pending entry holds no pixels");

        cache.insert_bounded(key.clone(), ready(4 * 1024 * 1024));
        assert_eq!(cache.decoded_bytes(), 4 * 1024 * 1024);
    }

    /// Removing an entry gives its bytes back. Without this the running total
    /// only ever climbs, and after enough failed fetches the cache would
    /// evict everything on every insert while holding nothing.
    #[test]
    fn removing_an_entry_returns_its_bytes_to_the_budget() {
        let mut cache = BlobImageCache::default();
        let key = url_key("https://example.test/sign");
        cache.insert_bounded(key.clone(), ready(8 * 1024 * 1024));
        assert_eq!(cache.decoded_bytes(), 8 * 1024 * 1024);
        cache.remove(&key);
        assert_eq!(cache.decoded_bytes(), 0);
    }

    /// An entry larger than the whole budget is still stored: refusing it
    /// would mean a room with one big sign paints nothing at all, and the
    /// decode has already happened by the time the cache sees it. It simply
    /// evicts everything else, which is the FIFO behaving as documented.
    #[test]
    fn an_entry_over_the_whole_budget_is_stored_alone() {
        let mut cache = BlobImageCache::default();
        cache.insert_bounded(url_key("https://example.test/small"), ready(1024));
        cache.insert_bounded(
            url_key("https://example.test/huge"),
            ready(MAX_CACHE_BYTES * 2),
        );
        assert!(
            cache
                .by_source
                .contains_key(&url_key("https://example.test/huge")),
            "the entry the caller just decoded must be the one that survives"
        );
        assert_eq!(cache.by_source.len(), 1);
    }
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    /// A tiny real PNG, so the decode in the system under test is a real
    /// decode and not a rejection taking a shortcut past the budget.
    fn tiny_png() -> Vec<u8> {
        let img = image::DynamicImage::new_rgba8(8, 8);
        let mut buf = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .expect("8×8 PNG must encode");
        buf
    }

    fn key(n: usize) -> BlobImageKey {
        BlobImageKey {
            source: SignSourceKey::Url(format!("https://example.test/sign{n}")),
            filter: SamplerFilter::Linear,
        }
    }

    /// Spawn a task entity whose body has already arrived, so the test
    /// exercises the decode budget without racing a real fetch.
    fn spawn_arrived(app: &mut App, key: BlobImageKey) {
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .insert_bounded(
                key.clone(),
                BlobImageEntry::Pending(vec![PaintTarget::Standard(material)]),
            );
        // The task itself is never polled on this path - `fetched` short-
        // circuits it - but the component owns one, so it gets a resolved
        // stub rather than a fabricated variant.
        let task = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default)
            .spawn(async { Err(AssetFetchError::Unreachable) });
        app.world_mut().spawn(BlobImageTask {
            key,
            task,
            fetched: Some(tiny_png()),
            previous: None,
            for_guest: false,
        });
    }

    fn harness() -> App {
        let mut app = App::new();
        // `AssetPlugin` rather than bare `init_asset`: `Assets::add` reaches
        // for the `AssetServer` to mint a handle.
        app.add_plugins((
            bevy::asset::AssetPlugin::default(),
            bevy::app::TaskPoolPlugin::default(),
        ))
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<crate::weathered::WeatheredMaterial>()
        .init_resource::<BlobImageCache>()
        // The poll stamps the cache's clock and timestamps failures from it
        // (#1247), so the harness needs a real one.
        .init_resource::<Time>()
        .add_systems(Update, poll_blob_image_tasks);
        app
    }

    /// #1976: a fetch out when outside media is switched off lands on a
    /// viewer who no longer allows its host. Nothing is decoded or painted,
    /// and its entry goes, so switching back on asks afresh rather than
    /// waiting on a fetch that was dropped; a source from the identity
    /// infrastructure lands as before.
    #[test]
    fn an_outside_picture_landing_after_the_switch_went_off_is_dropped() {
        let mut app = harness();
        spawn_arrived(&mut app, key(1));
        let blob = BlobImageKey {
            source: SignSourceKey::AtprotoBlob {
                did: "did:plc:owner".into(),
                cid: "bafy".into(),
            },
            filter: SamplerFilter::Linear,
        };
        spawn_arrived(&mut app, blob.clone());
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .stamp_external(false);
        drain_tasks(&mut app);

        let cache = app.world().resource::<BlobImageCache>();
        assert_eq!(
            cache.status(&key(1)),
            None,
            "the dropped fetch kept its entry"
        );
        assert_eq!(
            cache.status(&blob),
            Some(crate::world_builder::asset_failure::AssetStatus::Ready)
        );
        assert_eq!(
            app.world().resource::<Assets<Image>>().len(),
            1,
            "the outside picture was decoded"
        );
    }

    /// Spawn a task entity whose fetch has already FAILED, so the test
    /// exercises the failure arm without a network.
    fn spawn_failed(app: &mut App, key: BlobImageKey, reason: AssetFetchError) {
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .insert_bounded(key.clone(), BlobImageEntry::Pending(Vec::new()));
        let task = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default)
            .spawn(async move { Err(reason) });
        app.world_mut().spawn(BlobImageTask {
            key,
            task,
            fetched: None,
            previous: None,
            for_guest: false,
        });
    }

    /// Run frames until every outstanding fetch task has been polled to
    /// completion.
    ///
    /// `IoTaskPool::spawn` hands the future to a real executor, so a single
    /// `app.update()` races it - the task is usually but not always ready by
    /// the first poll. One update was enough most of the time, which is the
    /// worst kind of test.
    fn drain_tasks(app: &mut App) {
        for _ in 0..1000 {
            if app
                .world_mut()
                .query::<&BlobImageTask>()
                .iter(app.world())
                .next()
                .is_none()
            {
                return;
            }
            app.update();
        }
        panic!("a fetch task never resolved");
    }

    /// Ask the cache for `source` exactly as a Sign unit would, and answer
    /// how many fetch tasks are outstanding afterwards.
    fn request_and_count_tasks(app: &mut App, source: SignSource) -> usize {
        use bevy::ecs::system::RunSystemOnce;
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut cache: ResMut<BlobImageCache>,
                      mut materials: ResMut<Assets<StandardMaterial>>| {
                    let handle = materials.add(StandardMaterial::default());
                    request_blob_image_filtered(
                        &mut commands,
                        &mut cache,
                        PaintInto::Standard(&mut materials, &handle),
                        &source,
                        SamplerFilter::Linear,
                    );
                },
            )
            .expect("request system runs");
        app.world_mut()
            .query::<&BlobImageTask>()
            .iter(app.world())
            .count()
    }

    /// **A profile picture kept from a guest is its own failure** (#1970):
    /// not "no picture" and not "unreachable", never asked for again however
    /// long the guest stays, and not counted or logged as a failed fetch -
    /// the account asked, which is no fault for the replay rules to count.
    #[test]
    fn a_picture_kept_from_a_guest_is_not_painted_retried_or_reported() {
        use crate::avatar::AvatarFetchResult;
        let hidden = AvatarFetchResult {
            hidden_from_guests: true,
            ..AvatarFetchResult::default()
        };
        assert_eq!(pfp_bytes(hidden), Err(AssetFetchError::HiddenFromGuests));
        assert_eq!(
            pfp_bytes(AvatarFetchResult::default()),
            Err(AssetFetchError::NoPicture)
        );
        assert_eq!(
            pfp_bytes(AvatarFetchResult::failed()),
            Err(AssetFetchError::Unreachable)
        );
        let pictured = AvatarFetchResult {
            bytes: Some(vec![1, 2, 3]),
            ..AvatarFetchResult::default()
        };
        assert_eq!(pfp_bytes(pictured), Ok(vec![1, 2, 3]));

        let pfp = BlobImageKey {
            source: SignSourceKey::DidPfp("did:attract:bob".into()),
            filter: SamplerFilter::Linear,
        };
        let failed_fetches = |app: &App| {
            app.world()
                .resource::<crate::diagnostics::SessionLog>()
                .iter()
                .filter(|event| {
                    matches!(
                        event.payload,
                        crate::diagnostics::event::EventPayload::AssetFetchFailed { .. }
                    )
                })
                .count()
        };
        let mut app = harness();
        app.init_resource::<crate::diagnostics::SessionLog>();
        spawn_failed(&mut app, pfp.clone(), AssetFetchError::HiddenFromGuests);
        drain_tasks(&mut app);
        let reason = app
            .world()
            .resource::<BlobImageCache>()
            .status(&pfp)
            .and_then(|status| status.failure().map(|failure| failure.reason))
            .expect("the entry stays, carrying the reason");
        assert_eq!(reason, AssetFetchError::HiddenFromGuests);
        assert_eq!(failed_fetches(&app), 0, "a kept-back picture was logged");
        // Past every backoff: nothing asks again.
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .stamp_now(1.0e9);
        assert_eq!(
            request_and_count_tasks(
                &mut app,
                SignSource::DidPfp {
                    did: "did:attract:bob".into()
                }
            ),
            0,
            "a kept-back picture was asked for again"
        );

        // The control: a real failure through the same path is logged.
        spawn_failed(&mut app, key(0), AssetFetchError::Unreachable);
        drain_tasks(&mut app);
        assert_eq!(failed_fetches(&app), 1, "the control was not logged");
    }

    /// **The guest stamp reaches the fetch** (#1970): a guest's request
    /// spawns its task for a guest's eyes, a signed-in viewer's does not.
    /// The DID is a synthetic one, which the fetch answers without a
    /// network.
    #[test]
    fn a_guests_picture_request_is_fetched_for_a_guest() {
        for guest in [false, true] {
            let mut app = harness();
            app.world_mut()
                .resource_mut::<BlobImageCache>()
                .stamp_guest(guest);
            assert_eq!(
                request_and_count_tasks(
                    &mut app,
                    SignSource::DidPfp {
                        did: "did:attract:bob".into()
                    }
                ),
                1
            );
            let carried: Vec<bool> = app
                .world_mut()
                .query::<&BlobImageTask>()
                .iter(app.world())
                .map(|task| task.for_guest)
                .collect();
            assert_eq!(carried, vec![guest]);
            drain_tasks(&mut app);
        }
    }

    /// The #1246 sequence: a Sign whose host answers 404.
    ///
    /// The entry must SURVIVE, carrying the reason - the panel has nothing
    /// else to read, and before this the key was removed and a pending, a
    /// failed and a never-configured Sign were the same brown plane.
    #[test]
    fn a_failed_fetch_keeps_the_entry_and_names_the_reason() {
        let mut app = harness();
        spawn_failed(&mut app, key(0), AssetFetchError::HttpStatus(404));
        drain_tasks(&mut app);

        let cache = app.world().resource::<BlobImageCache>();
        let status = cache.status(&key(0)).expect("the entry must survive");
        let failure = status.failure().expect("it must be a failure");
        assert_eq!(failure.reason, AssetFetchError::HttpStatus(404));
        assert!(
            failure.status_line(0.0).contains("404"),
            "the panel has to be able to print the reason"
        );
    }

    /// The #1247 f346 sequence: something asks again while the failure is
    /// still inside its wait. It must NOT issue a second request - that is
    /// the retry storm, and for a contact cue it ran once per frame.
    #[test]
    fn a_request_inside_the_backoff_issues_no_second_fetch() {
        let mut app = harness();
        let source = SignSource::Url {
            url: "https://example.test/sign0".into(),
        };
        spawn_failed(&mut app, key(0), AssetFetchError::Unreachable);
        drain_tasks(&mut app);

        assert_eq!(
            request_and_count_tasks(&mut app, source.clone()),
            0,
            "a request inside the wait must be answered from the cache, not the network"
        );

        // Once the wait has elapsed, the same request DOES retry - a
        // negative cache that never lets go would be its own bug.
        let elapsed = app
            .world()
            .resource::<BlobImageCache>()
            .status(&key(0))
            .and_then(|s| s.failure().map(|f| f.backoff.wait_secs))
            .expect("a failure with a wait");
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .stamp_now(elapsed + 1.0);
        assert_eq!(
            request_and_count_tasks(&mut app, source),
            1,
            "the wait elapsed and nothing retried"
        );
    }

    /// A settled failure never retries on its own, and "Retry now" is the
    /// escape: dropping the entry is the whole mechanism.
    #[test]
    fn clearing_a_failure_is_what_lets_the_next_request_through() {
        let mut app = harness();
        let source = SignSource::Url {
            url: "https://example.test/sign0".into(),
        };
        spawn_failed(&mut app, key(0), AssetFetchError::HttpStatus(404));
        drain_tasks(&mut app);

        // A 404 is settled: no amount of waiting reopens it.
        app.world_mut()
            .resource_mut::<BlobImageCache>()
            .stamp_now(100_000.0);
        assert_eq!(
            request_and_count_tasks(&mut app, source.clone()),
            0,
            "a permanent failure must not retry on the clock"
        );

        assert!(
            app.world_mut()
                .resource_mut::<BlobImageCache>()
                .clear_failure(&key(0)),
            "Retry now must find a failure to clear"
        );
        assert_eq!(
            request_and_count_tasks(&mut app, source),
            1,
            "after Retry now the next request must reach the network"
        );
    }

    /// `clear_failure` must not be a way to throw away a working image: a
    /// `Ready` entry is a decoded texture that would have to be re-fetched.
    #[test]
    fn clearing_a_failure_leaves_ready_and_pending_entries_alone() {
        let mut app = harness();
        spawn_arrived(&mut app, key(0));
        app.update();
        let mut cache = app.world_mut().resource_mut::<BlobImageCache>();
        assert!(!cache.clear_failure(&key(0)));
        assert!(matches!(
            cache.status(&key(0)),
            Some(crate::world_builder::asset_failure::AssetStatus::Ready)
        ));

        cache.insert_bounded(key(1), BlobImageEntry::Pending(Vec::new()));
        assert!(!cache.clear_failure(&key(1)));
    }

    fn ready_count(app: &App) -> usize {
        app.world()
            .resource::<BlobImageCache>()
            .by_source
            .values()
            .filter(|e| matches!(e, BlobImageEntry::Ready { .. }))
            .count()
    }

    /// The #1128 sequence: a room whose signs all resolve on the same frame.
    ///
    /// Before the budget, every body that had landed was decoded inside one
    /// poll pass, so a room of 4096-square sources froze the frame loop for
    /// the sum of its decodes - on wasm, where `IoTaskPool` is `spawn_local`
    /// on the frame thread, with no thread to move the work to and no way for
    /// the visitor to even walk out while it drained. Three arrive here; one
    /// decodes.
    #[test]
    fn only_one_image_decodes_per_frame_however_many_have_landed() {
        let mut app = harness();
        for n in 0..3 {
            spawn_arrived(&mut app, key(n));
        }

        app.update();
        assert_eq!(
            ready_count(&app),
            MAX_DECODES_PER_FRAME,
            "the whole queue decoded in one frame - the budget is not holding"
        );
    }

    /// And the parked bodies are not dropped: successive frames drain them,
    /// so the panels appear over three frames rather than never. A budget
    /// that lost work would be worse than no budget.
    #[test]
    fn parked_bodies_drain_on_later_frames_rather_than_being_lost() {
        let mut app = harness();
        for n in 0..3 {
            spawn_arrived(&mut app, key(n));
        }

        for expected in 1..=3 {
            app.update();
            assert_eq!(
                ready_count(&app),
                expected,
                "frame {expected} should have brought exactly one more panel up"
            );
        }

        // Every task entity has retired; nothing is left holding bytes.
        assert_eq!(
            app.world_mut()
                .query::<&BlobImageTask>()
                .iter(app.world())
                .count(),
            0,
            "a task entity outlived its decode - its bytes are retained forever"
        );
    }

    /// The decoded image reaches the material that asked for it. The budget
    /// reorders when panels paint; it must not change whether they do.
    #[test]
    fn the_decoded_image_still_paints_the_waiting_material() {
        let mut app = harness();
        spawn_arrived(&mut app, key(0));
        app.update();

        let painted = app
            .world()
            .resource::<Assets<StandardMaterial>>()
            .iter()
            .filter(|(_, m)| m.base_color_texture.is_some())
            .count();
        assert_eq!(painted, 1, "the pending material was never painted");
    }
}
