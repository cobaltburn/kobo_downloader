use crate::{
    dialogs::{ErrorDialog as _, select_save_file},
    error::Result,
    kobo::drm::remove_kobo_drm,
    screen::Library,
    steps::{LoadStep, run_steps},
};
use async_compat::Compat;
use gpui_kit::{AppContext, ClickEvent, Context, EventEmitter, Task, Window};
use rfd::FileHandle;
use smol::stream::StreamExt as _;

/// Requests the library can't handle itself, so it sends them to the `Downloader`.
#[derive(Debug, Clone)]
pub enum LibraryEvent {
    Logout,
}

impl EventEmitter<LibraryEvent> for Library {}

impl Library {
    /// The `Downloader` owns the screen and the client, so it does the logging out.
    pub fn logout(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(LibraryEvent::Logout);
    }

    pub fn refresh_library(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let steps: Vec<(&'static str, LoadStep<Self>)> = vec![
            ("Failed to get books", Self::load_books),
            ("Failed to get book covers", Self::load_book_covers),
        ];
        self.refresh_task = Some(run_steps(steps, window, cx));
    }

    pub fn load_books(&self, window: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        let client = self.client.read(cx).clone();
        cx.spawn_in(window, async move |this, cx| {
            let books = Compat::new(client.get_book_list()).await?;
            this.update_in(cx, |this, window, cx| {
                this.set_books(books, window, cx);
                cx.notify();
            })?;
            Ok(())
        })
    }

    pub fn load_book_covers(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        let cover_ids: Vec<_> = self.cover_ids().map(ToString::to_string).collect();
        let client = self.client.read(cx).clone();
        cx.spawn(async move |this, cx| {
            let mut stream = client.book_cover_stream(&cover_ids);

            while let Some(response) = Compat::new(stream.next()).await {
                match response {
                    Ok((bytes, id)) => this.update(cx, |this, cx| {
                        this.set_book_cover(id, bytes);
                        cx.notify();
                    })?,
                    Err(error) => log::error!("{}", error),
                }
            }

            Ok(())
        })
    }

    /// Asks where to save the book, then starts downloading it. The save dialog runs
    /// outside `downloads`, so the spinner only shows once a file has been picked.
    pub fn download_epub(
        &mut self,
        title: String,
        revision_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            let Some(handle) = select_save_file(title).await else {
                return;
            };
            // Fails only if the library was dropped (logged out), leaving nothing to do.
            this.update_in(cx, |this, window, cx| {
                this.start_download(revision_id, handle, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn start_download(
        &mut self,
        revision_id: String,
        handle: FileHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Inserting a second task would drop, and so cancel, the first one.
        if self.downloads.contains_key(&revision_id) {
            return;
        }

        let client = self.client.read(cx).clone();
        let key = client.user.sha256_key();
        let id = revision_id.clone();

        let task = cx.spawn_in(window, async move |this, cx| {
            let product_id = id.clone();
            let result = cx
                .background_spawn(async move {
                    let (temp_path, content_keys) = client.download_raw_epub(&product_id).await?;
                    remove_kobo_drm(&key, temp_path, handle.path(), &content_keys)
                })
                .await;

            // This must be the last thing the task does: removing its entry drops, and
            // so cancels, this task. The error dialog is spawned as a task of its own.
            this.update_in(cx, |this, window, cx| {
                this.downloads.remove(&id);
                if let Err(error) = result {
                    error.prompt("Failed to download epub", window, cx);
                }
                cx.notify();
            })
            .ok();
        });

        self.downloads.insert(revision_id, task);
        cx.notify();
    }
}
