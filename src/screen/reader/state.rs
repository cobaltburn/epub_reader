use rbook::Epub;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Debug)]
pub struct Reader {
    pub path: PathBuf,
    pub epub: Arc<Epub>,
}

impl Reader {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let epub = Epub::open(&path)?;
        Ok(Self::new(path, epub))
    }

    pub fn new(path: impl AsRef<Path>, epub: Epub) -> Self {
        Reader {
            path: path.as_ref().into(),
            epub: Arc::new(epub),
        }
    }
}
