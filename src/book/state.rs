use crate::book::MetaData;
use gpui_kit::{Image, ImageFormat, SharedString};
use image::codecs::jpeg::JpegEncoder;
use rbook::{Epub, ebook::metadata::datetime::DateTime, epub::metadata::EpubVersion};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Twice the size covers are drawn at, so they stay sharp on HiDPI screens.
const THUMBNAIL_WIDTH: u32 = 456;
const THUMBNAIL_HEIGHT: u32 = 708;

#[derive(Debug)]
pub struct Book {
    pub path: PathBuf,
    pub cover: Option<Arc<Image>>,
    meta_data: MetaData,
}

impl Book {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let epub = Epub::open(&path)?;
        Ok(Self::new(path, epub))
    }

    pub fn new(path: impl AsRef<Path>, epub: Epub) -> Self {
        let cover = epub.manifest().cover_image().and_then(|e| {
            let format = e.href().extension().and_then(from_extension)?;
            Some(Arc::new(thumbnail(format, e.read_bytes().ok()?)))
        });
        Self {
            cover,
            path: path.as_ref().into(),
            meta_data: epub.metadata().into(),
        }
    }

    pub fn title(&self) -> &SharedString {
        &self.meta_data.title
    }

    pub fn contributors(&self) -> &[SharedString] {
        &self.meta_data.contributors
    }

    pub fn creators(&self) -> &[SharedString] {
        &self.meta_data.creators
    }

    pub fn descriptions(&self) -> &[SharedString] {
        &self.meta_data.descriptions
    }

    pub fn language(&self) -> Option<&SharedString> {
        self.meta_data.language.as_ref()
    }

    pub fn modified(&self) -> Option<DateTime> {
        self.meta_data.modified
    }

    pub fn published(&self) -> Option<DateTime> {
        self.meta_data.published
    }

    pub fn tags(&self) -> &[SharedString] {
        &self.meta_data.tags
    }

    pub fn version(&self) -> EpubVersion {
        self.meta_data.version
    }
}

fn from_extension(extension: &str) -> Option<ImageFormat> {
    match extension {
        "jpeg" | "jpg" => Some(ImageFormat::Jpeg),
        "svg" => Some(ImageFormat::Svg),
        "png" => Some(ImageFormat::Png),
        "webp" => Some(ImageFormat::Webp),
        "tif" | "tiff" => Some(ImageFormat::Tiff),
        _ => None,
    }
}

fn thumbnail(format: ImageFormat, bytes: Vec<u8>) -> Image {
    match shrink(&bytes) {
        Some(jpeg) => Image::from_bytes(ImageFormat::Jpeg, jpeg),
        None => Image::from_bytes(format, bytes),
    }
}

/// `None` if the cover is already small enough, or can't be decoded (e.g. SVG).
fn shrink(bytes: &[u8]) -> Option<Vec<u8>> {
    let cover = image::load_from_memory(bytes).ok()?;
    if cover.width() <= THUMBNAIL_WIDTH && cover.height() <= THUMBNAIL_HEIGHT {
        return None;
    }

    let mut jpeg = Vec::new();
    cover
        .thumbnail(THUMBNAIL_WIDTH, THUMBNAIL_HEIGHT)
        .into_rgb8()
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, 85))
        .ok()?;
    Some(jpeg)
}
