//! The web build's asset reader: Bevy's HTTP reader behind the shipped list
//! and the retry. Thin on purpose - the rules it applies live in
//! [`super::shipped`] and [`super::retry`], where the native suite tests them.

use std::path::Path;
use std::time::Duration;

use bevy::asset::io::wasm::HttpWasmAssetReader;
use bevy::asset::io::{AssetReader, AssetReaderError, AssetSourceBuilder, PathStream, Reader};

use super::retry::retrying;
use super::shipped::{ShippedAssets, meta_path_of};

/// Where the page finds its assets, relative to itself: deploy.yml copies
/// `assets/` beside index.html, where Bevy's own web reader looks too
/// (`AssetPlugin::file_path`'s default).
const ASSET_ROOT: &str = "assets";

/// Every file under `assets/` when this build was made, written by `build.rs`
/// from `walk::shipped_files`.
const SHIPPED: &[&str] = include!(concat!(env!("OUT_DIR"), "/asset_manifest.rs"));

/// The web build's default asset source, [`ShippedAssetReader`]. It must be
/// registered before `AssetPlugin` builds, which keeps a default source
/// registered ahead of it.
pub(crate) fn default_source() -> AssetSourceBuilder {
    AssetSourceBuilder::new(|| Box::new(ShippedAssetReader::new()))
}

/// Fetches only what the deploy ships, and asks again when the server or the
/// network failed rather than answered.
struct ShippedAssetReader {
    http: HttpWasmAssetReader,
    shipped: ShippedAssets,
}

impl ShippedAssetReader {
    fn new() -> Self {
        // `?v=<sha>` on a stamped build, so a deploy's assets are URLs no
        // cache has seen (#1955).
        let version = crate::offload::version_query(crate::build_info::git_sha());
        Self {
            http: HttpWasmAssetReader::new(ASSET_ROOT)
                .with_request_mapper(move |path| super::version::versioned(path, &version)),
            shipped: ShippedAssets::new(SHIPPED),
        }
    }

    /// "Not found", for a file never asked for. Bevy's reader names the URL it
    /// fetched in its own, the build's `?v=` included; this names the bare
    /// path, which no caller matches on.
    fn not_found(path: &Path) -> AssetReaderError {
        AssetReaderError::NotFound(Path::new(ASSET_ROOT).join(path))
    }
}

/// Wait `delay` on the browser's clock. Also the CJK face's waits between
/// attempts (`ui::fonts`, #1959).
pub(crate) async fn sleep(delay: Duration) {
    let millis = u32::try_from(delay.as_millis()).unwrap_or(u32::MAX);
    gloo_timers::future::TimeoutFuture::new(millis).await;
}

impl AssetReader for ShippedAssetReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        if !self.shipped.contains(path) {
            return Err(Self::not_found(path));
        }
        retrying(path, || self.http.read(path), sleep).await
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let meta = meta_path_of(path);
        if !self.shipped.contains(&meta) {
            return Err(Self::not_found(&meta));
        }
        retrying(&meta, || self.http.read_meta(path), sleep).await
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.http.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.http.is_directory(path).await
    }
}
