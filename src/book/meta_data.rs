use gpui_kit::SharedString;
use rbook::{
    ebook::metadata::datetime::DateTime,
    epub::metadata::{EpubMetadata, EpubVersion},
};

#[derive(Debug)]
pub struct MetaData {
    pub title: SharedString,
    pub contributors: Vec<SharedString>,
    pub creators: Vec<SharedString>,
    pub descriptions: Vec<SharedString>,
    pub language: Option<SharedString>,
    pub modified: Option<DateTime>,
    pub published: Option<DateTime>,
    pub tags: Vec<SharedString>,
    pub version: EpubVersion,
}

impl From<EpubMetadata<'_>> for MetaData {
    fn from(data: EpubMetadata<'_>) -> Self {
        Self {
            title: data.title().map_or_default(|e| e.value().into()),
            contributors: data.contributors().map(|e| e.value().into()).collect(),
            creators: data.creators().map(|e| e.value().into()).collect(),
            descriptions: data.descriptions().map(|e| e.value().into()).collect(),
            language: data.language().map(|e| e.value().into()),
            modified: data.modified(),
            published: data.published(),
            tags: data.tags().map(|e| e.value().into()).collect(),
            version: data.version(),
        }
    }
}
