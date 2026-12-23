use crate::{
    book::Book,
    screen::{Library, dialogs::select_folder},
};
use gpui_kit::{AppContext, ClickEvent, Context, TaskExt, Window};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator};
use smol::{fs::read_dir, stream::StreamExt};
use std::path::{Path, PathBuf};

impl Library {
    pub fn select_folder(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let Some(handle) = select_folder().await else {
                return Ok(());
            };

            let books = cx
                .background_spawn(async move {
                    let epubs = read_epubs(handle.path()).await?;
                    let epubs = epubs.par_iter().flat_map(|path| Book::open(path)).collect();
                    Ok::<Vec<_>, anyhow::Error>(epubs)
                })
                .await?;
            this.update(cx, move |this, cx| {
                this.books = books;
                cx.notify();
            })?;

            Ok::<_, anyhow::Error>(())
        })
        .detach_and_log_err_with_backtrace(cx);
    }
}

async fn read_epubs(path: impl AsRef<Path>) -> anyhow::Result<Vec<PathBuf>> {
    let mut epubs = Vec::new();
    let mut reader = read_dir(path).await?;

    while let Some(Ok(entry)) = reader.next().await {
        if entry.file_type().await?.is_dir() {
            let mut files = Box::pin(read_epubs(entry.path())).await?;
            epubs.append(&mut files);
        } else if Path::new(&entry.file_name())
            .extension()
            .is_some_and(|e| e == "epub")
        {
            epubs.push(entry.path());
        }
    }

    Ok(epubs)
}
