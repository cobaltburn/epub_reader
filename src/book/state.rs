use crate::book::MetaData;
use gpui_kit::{Image, ImageFormat, SharedString, img};
use mime_guess::{Mime, from_ext, mime};
use rbook::{Epub, ebook::metadata::datetime::DateTime, epub::metadata::EpubVersion};
use std::{path::Path, sync::Arc};

#[derive(Debug)]
pub struct Book {
    pub cover: Option<Arc<Image>>,
    meta_data: MetaData,
}

impl Book {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let epub = Epub::open(path)?;
        Ok(epub.into())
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

impl From<Epub> for Book {
    fn from(epub: Epub) -> Self {
        let cover = epub.manifest().cover_image().and_then(|e| {
            let format = from_mime(from_ext(e.href().extension()?).first()?)?;
            Some(Arc::new(Image::from_bytes(format, e.read_bytes().ok()?)))
        });
        Self {
            cover,
            meta_data: epub.metadata().into(),
        }
    }
}

fn from_mime(mime: Mime) -> Option<ImageFormat> {
    //TODO deal with the other possible types
    match mime.subtype() {
        mime::JPEG => Some(ImageFormat::Jpeg),
        mime::SVG => Some(ImageFormat::Svg),
        mime::PNG => Some(ImageFormat::Png),
        _ => None,
    }
}
