//! The photo card's darkroom ([`symbios_overlands::photo`], #1973).
//!
//! A captured window frame comes back in one of four 8-bit formats and at
//! the window's physical size; `develop` crops the card out of it, never
//! enlarges it, and makes a JPEG of at most 2000 px on its long side and
//! 1,000,000 bytes, so a photo posts as is. These tests hold it to that from
//! outside the crate, through the same `Image` the renderer hands over.

use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::math::{Rect, URect, UVec2};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use symbios_overlands::photo::{BYTE_CAP, DevelopError, MAX_LONG_SIDE, crop_px, develop};

/// The four formats a window's frame may come back in.
const FORMATS: [TextureFormat; 4] = [
    TextureFormat::Rgba8Unorm,
    TextureFormat::Rgba8UnormSrgb,
    TextureFormat::Bgra8Unorm,
    TextureFormat::Bgra8UnormSrgb,
];

fn is_bgra(format: TextureFormat) -> bool {
    matches!(
        format,
        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
    )
}

/// A frame `w` x `h` in `format`, each pixel's colour `rgb(x, y)` with
/// alpha `alpha`, laid out in the format's own channel order.
fn frame(
    w: u32,
    h: u32,
    format: TextureFormat,
    alpha: u8,
    rgb: impl Fn(u32, u32) -> [u8; 3],
) -> Image {
    let mut data = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = rgb(x, y);
            if is_bgra(format) {
                data.extend_from_slice(&[b, g, r, alpha]);
            } else {
                data.extend_from_slice(&[r, g, b, alpha]);
            }
        }
    }
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::default(),
    )
}

/// A smooth gradient: the colour of an ordinary view.
fn gradient(x: u32, y: u32) -> [u8; 3] {
    [(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8]
}

/// The whole frame as the crop.
fn whole(w: u32, h: u32) -> URect {
    URect {
        min: UVec2::ZERO,
        max: UVec2::new(w, h),
    }
}

/// **Never enlarged.** A card smaller than the cap comes out at its own
/// size, at any cap at or above it; only a larger one is shrunk, to the
/// cap on its long side with its shape kept.
#[test]
fn a_photo_is_never_enlarged_and_a_large_one_is_shrunk_to_the_cap() {
    let small = frame(300, 200, TextureFormat::Bgra8UnormSrgb, 255, gradient);
    for cap in [300, 2000, 10_000] {
        let photo = develop(&small, whole(300, 200), cap, BYTE_CAP).expect("develops");
        assert_eq!((photo.width, photo.height), (300, 200), "cap {cap}");
    }
    let cropped = develop(
        &small,
        URect {
            min: UVec2::new(50, 40),
            max: UVec2::new(150, 90),
        },
        MAX_LONG_SIDE,
        BYTE_CAP,
    )
    .expect("develops");
    assert_eq!(
        (cropped.width, cropped.height),
        (100, 50),
        "the crop's own size"
    );

    let wide = frame(4000, 1000, TextureFormat::Rgba8UnormSrgb, 255, gradient);
    let photo = develop(&wide, whole(4000, 1000), MAX_LONG_SIDE, BYTE_CAP).expect("develops");
    assert_eq!((photo.width, photo.height), (2000, 500));
    let tall = frame(900, 2700, TextureFormat::Rgba8Unorm, 255, gradient);
    let photo = develop(&tall, whole(900, 2700), MAX_LONG_SIDE, BYTE_CAP).expect("develops");
    assert_eq!((photo.width, photo.height), (667, 2000));
}

/// **The crop is the card's pixels, rounded inward and clamped.** A card
/// in egui points, at a fractional pixels-per-point, keeps no pixel of the
/// shade round it; a card running past the frame's edges stops at them;
/// one wholly outside, or a scale that is no scale, is no crop at all.
#[test]
fn the_crop_rounds_inward_at_fractional_scales_and_clamps_to_the_frame() {
    let frame_size = UVec2::new(800, 600);
    let card = Rect::new(10.3, 20.7, 110.1, 80.9);
    assert_eq!(
        crop_px(card, 1.25, frame_size),
        Some(URect {
            // 12.875, 25.875 up; 137.625, 101.125 down.
            min: UVec2::new(13, 26),
            max: UVec2::new(137, 101),
        })
    );
    assert_eq!(
        crop_px(card, 1.5, frame_size),
        Some(URect {
            // 15.45, 31.05 up; 165.15, 121.35 down.
            min: UVec2::new(16, 32),
            max: UVec2::new(165, 121),
        })
    );
    assert_eq!(
        crop_px(Rect::new(-5.0, -5.0, 1000.0, 1000.0), 1.5, frame_size),
        Some(whole(800, 600)),
        "a card past every edge stops at the frame"
    );
    assert_eq!(
        crop_px(Rect::new(500.0, 350.0, 900.0, 700.0), 1.25, frame_size),
        Some(URect {
            min: UVec2::new(625, 438),
            max: UVec2::new(800, 600),
        }),
        "a card past two edges keeps what is inside"
    );
    assert_eq!(
        crop_px(Rect::new(700.0, 10.0, 900.0, 50.0), 1.5, frame_size),
        None,
        "a card wholly outside is nothing"
    );
    assert_eq!(
        crop_px(Rect::new(10.2, 10.0, 10.6, 50.0), 1.0, frame_size),
        None,
        "a card thinner than a pixel once rounded inward is nothing"
    );
    for ppp in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(crop_px(card, ppp, frame_size), None, "ppp {ppp}");
    }

    // And a crop that develop is handed past the frame is clamped there too.
    let photo = frame(120, 80, TextureFormat::Rgba8Unorm, 255, gradient);
    let developed = develop(
        &photo,
        URect {
            min: UVec2::new(100, 60),
            max: UVec2::new(500, 500),
        },
        MAX_LONG_SIDE,
        BYTE_CAP,
    )
    .expect("develops");
    assert_eq!((developed.width, developed.height), (20, 20));
    assert_eq!(
        develop(
            &photo,
            URect {
                min: UVec2::new(200, 10),
                max: UVec2::new(300, 20),
            },
            MAX_LONG_SIDE,
            BYTE_CAP,
        )
        .err(),
        Some(DevelopError::EmptyCrop)
    );
}

/// **The file is the picture it says it is.** The JPEG decodes, at the
/// size `develop` reports, with the pixels it kept for the preview, at a
/// quality from the first step for an ordinary view.
#[test]
fn the_photo_decodes_to_the_size_it_reports() {
    for (w, h, crop) in [
        (640, 360, whole(640, 360)),
        (
            2560,
            1440,
            URect {
                min: UVec2::new(160, 90),
                max: UVec2::new(2400, 1350),
            },
        ),
    ] {
        let image = frame(w, h, TextureFormat::Bgra8Unorm, 255, gradient);
        let photo = develop(&image, crop, MAX_LONG_SIDE, BYTE_CAP).expect("develops");
        let decoded = image::load_from_memory(&photo.jpeg).expect("the JPEG decodes");
        assert_eq!(decoded.width(), photo.width, "{w}x{h}");
        assert_eq!(decoded.height(), photo.height, "{w}x{h}");
        assert_eq!(
            photo.rgb.len(),
            photo.width as usize * photo.height as usize * 3,
            "the preview's pixels are RGB at the photo's size"
        );
        assert!(photo.jpeg.len() <= BYTE_CAP);
        assert_eq!(photo.quality, 90, "an ordinary view fits at the first step");
        assert!(photo.jpeg.starts_with(&[0xFF, 0xD8]), "a JPEG's start");
        // The file's pixels are the preview's, as near as a JPEG at 90 keeps
        // them: on average within a few levels a channel.
        let file = decoded.to_rgb8();
        let total: u64 = file
            .as_raw()
            .iter()
            .zip(&photo.rgb)
            .map(|(&a, &b)| u64::from(a.abs_diff(b)))
            .sum();
        let mean = total as f64 / photo.rgb.len() as f64;
        assert!(
            mean < 3.0,
            "{w}x{h}: the file is {mean} levels a channel off the preview"
        );
    }
}

/// **The byte cap holds on the hardest picture there is.** Noise does not
/// compress: a 2600 x 1800 frame of it does not fit at any quality step at
/// 2000 px, so the picture is made smaller until it does - and under a cap
/// nothing reasonable can meet, the darkroom says so rather than handing
/// back a postage stamp.
#[test]
fn the_byte_cap_holds_on_a_noise_image() {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        // xorshift64: cheap, and as incompressible as a JPEG cares about.
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let (w, h) = (2600u32, 1800u32);
    let noise: Vec<[u8; 3]> = (0..w * h)
        .map(|_| {
            let v = next().to_le_bytes();
            [v[0], v[1], v[2]]
        })
        .collect();
    let image = frame(w, h, TextureFormat::Rgba8UnormSrgb, 255, |x, y| {
        noise[(y * w + x) as usize]
    });

    let photo = develop(&image, whole(w, h), MAX_LONG_SIDE, BYTE_CAP).expect("develops");
    assert!(
        photo.jpeg.len() <= BYTE_CAP,
        "{} bytes is over the cap",
        photo.jpeg.len()
    );
    assert!(
        photo.width < 2000,
        "noise at 2000 px fits no quality step, so the picture was made smaller: {}x{}",
        photo.width,
        photo.height
    );
    assert_eq!(
        photo.quality, 70,
        "smaller only after the last quality step"
    );
    let ratio = photo.width as f32 / photo.height as f32;
    assert!(
        (ratio - w as f32 / h as f32).abs() < 0.01,
        "its shape is kept: {}x{}",
        photo.width,
        photo.height
    );
    let decoded = image::load_from_memory(&photo.jpeg).expect("the JPEG decodes");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (photo.width, photo.height)
    );

    assert_eq!(
        develop(&image, whole(w, h), MAX_LONG_SIDE, 500).err(),
        Some(DevelopError::OverCap),
        "a cap nothing above the smallest size meets is an error, not a thumbnail"
    );
}

/// **All four formats read as the same picture.** The same colours laid
/// out as RGBA or BGRA, in a plain or an sRGB view, develop into the same
/// pixels and the same file.
#[test]
fn all_four_window_formats_develop_into_the_same_photo() {
    let (w, h) = (97u32, 61u32);
    let colours = |x: u32, y: u32| -> [u8; 3] {
        [
            (x * 37 % 256) as u8,
            (y * 53 % 256) as u8,
            ((x * y) % 251) as u8,
        ]
    };
    let mut expected = Vec::new();
    for y in 0..h {
        for x in 0..w {
            expected.extend_from_slice(&colours(x, y));
        }
    }
    let photos: Vec<_> = FORMATS
        .iter()
        .map(|&format| {
            let photo = develop(
                &frame(w, h, format, 255, colours),
                whole(w, h),
                MAX_LONG_SIDE,
                BYTE_CAP,
            )
            .unwrap_or_else(|e| panic!("{format:?} does not develop: {e:?}"));
            assert_eq!(photo.rgb, expected, "{format:?} reads its channels wrong");
            photo
        })
        .collect();
    for (format, photo) in FORMATS.iter().zip(&photos) {
        assert_eq!(photo.jpeg, photos[0].jpeg, "{format:?} makes another file");
    }

    let other = Image::new_fill(
        Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 8],
        TextureFormat::Rgba16Float,
        RenderAssetUsages::default(),
    );
    assert!(
        matches!(
            develop(&other, whole(4, 4), MAX_LONG_SIDE, BYTE_CAP),
            Err(DevelopError::Format(_))
        ),
        "a format the darkroom does not read is named, not guessed at"
    );
}

/// **Alpha is ignored.** A window's frame may carry any alpha - a WebGPU
/// canvas often clears it to zero - and the photo is the colours alone.
#[test]
fn alpha_is_ignored() {
    let (w, h) = (64u32, 48u32);
    for format in FORMATS {
        let photos: Vec<_> = [0u8, 7, 128, 255]
            .into_iter()
            .map(|alpha| {
                develop(
                    &frame(w, h, format, alpha, gradient),
                    whole(w, h),
                    MAX_LONG_SIDE,
                    BYTE_CAP,
                )
                .expect("develops")
            })
            .collect();
        for photo in &photos[1..] {
            assert_eq!(photo.rgb, photos[0].rgb, "{format:?}");
            assert_eq!(photo.jpeg, photos[0].jpeg, "{format:?}");
        }
    }
}

/// A folder of its own under Cargo's scratch folder for integration tests,
/// emptied first and taken away by [`Scratch::drop`].
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("photo_card-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// **A photo never overwrites another, and a failed write leaves nothing**
/// (#1974, #1973 L9): the folder is made when it is not there; a second
/// photo of the same name, in the same second, is "name (2).jpg" and the
/// first is untouched (`create_new`); and a write that fails part-way
/// takes its half-written file away.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_photo_is_written_beside_others_and_a_failed_write_leaves_nothing() {
    use symbios_overlands::photo::{write_photo, write_photo_with};
    let scratch = Scratch::new("write");
    let dir = scratch.0.join("Pictures").join("Symbios Overlands");
    let name = "Symbios Overlands Harbour 2026-12-03 10-20-30.jpg";

    let first = write_photo(&dir, name, b"first").expect("the folder is made and written");
    assert_eq!(first, dir.join(name));
    let second = write_photo(&dir, name, b"second").expect("a second of the same name");
    assert_eq!(
        second,
        dir.join("Symbios Overlands Harbour 2026-12-03 10-20-30 (2).jpg")
    );
    let third = write_photo(&dir, name, b"third").expect("and a third");
    assert_eq!(
        third,
        dir.join("Symbios Overlands Harbour 2026-12-03 10-20-30 (3).jpg")
    );
    assert_eq!(
        std::fs::read(&first).expect("reads"),
        b"first",
        "overwritten"
    );
    assert_eq!(std::fs::read(&second).expect("reads"), b"second");

    let failed = write_photo_with(&dir, "broken.jpg", |file| {
        use std::io::Write as _;
        file.write_all(b"half a pict")?;
        Err(std::io::Error::other("the disk filled"))
    });
    let why = failed.expect_err("the write failed");
    assert!(
        why.contains("broken.jpg") && why.contains("the disk filled"),
        "{why}"
    );
    assert!(
        !dir.join("broken.jpg").exists(),
        "the half-written file was left behind"
    );
    let mut left: Vec<_> = std::fs::read_dir(&dir)
        .expect("the folder lists")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    left.sort();
    assert_eq!(left.len(), 3, "{left:?}");
}

/// **The darkroom pauses between tries, and the tries end** (#1973 M2):
/// `develop_yielding` awaits its pause after the crop and after each encode
/// that missed the cap, the guessed sizes shrink every try, and the result
/// is the one `develop` gives.
#[test]
fn the_darkroom_pauses_between_tries_and_the_tries_end() {
    use symbios_overlands::photo::{SHRINK, develop_yielding, next_scale};
    // The guess shrinks at least to SHRINK, and more when far over the cap.
    assert!(next_scale(1.0, 1_000_001, 1_000_000) <= f64::from(SHRINK));
    assert_eq!(
        next_scale(1.0, 500_000, 1_000_000),
        f64::from(SHRINK),
        "never larger than SHRINK of the last try, whatever the guess"
    );
    let far = next_scale(1.0, 4_000_000, 1_000_000);
    assert!((far - 0.475).abs() < 1e-9, "{far}");
    assert!(next_scale(0.5, 2_000_000, 1_000_000) < 0.5 * f64::from(SHRINK));

    let (w, h) = (900u32, 600u32);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let noise: Vec<u8> = (0..w * h * 3)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect();
    let image = frame(w, h, TextureFormat::Bgra8UnormSrgb, 255, |x, y| {
        let at = ((y * w + x) * 3) as usize;
        [noise[at], noise[at + 1], noise[at + 2]]
    });
    let cap = 60_000;
    let pauses = std::cell::Cell::new(0u32);
    let yielded = futures_lite::future::block_on(develop_yielding(
        &image,
        whole(w, h),
        MAX_LONG_SIDE,
        cap,
        || {
            pauses.set(pauses.get() + 1);
            std::future::ready(())
        },
    ))
    .expect("develops");
    let straight = develop(&image, whole(w, h), MAX_LONG_SIDE, cap).expect("develops");
    assert_eq!(yielded.jpeg, straight.jpeg);
    assert!(yielded.jpeg.len() <= cap);
    assert!(
        yielded.width < w,
        "noise this size fits 60 KB only made smaller"
    );
    assert!(
        pauses.get() >= 6,
        "one pause after the crop and one per missed quality step at least: {}",
        pauses.get()
    );
}
