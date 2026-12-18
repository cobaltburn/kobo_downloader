use crate::{
    dialogs::{ErrorDialog as _, TaskExt, select_save_file},
    error::{Error, Result},
    kobo::drm::remove_kobo_drm,
    screen::{Library, LoadStep},
};
use async_compat::Compat;
use gpui_kit::{AppContext, ClickEvent, Context, EventEmitter, Task, Window};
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
            ("Failed to get book covers", Self::set_book_covers_in),
        ];
        self.refresh_task = Some(self.run_steps(steps, window, cx));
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

    pub fn set_book_covers_in(&self, _: &mut Window, cx: &mut Context<Self>) -> Task<Result<()>> {
        self.set_book_covers(cx)
    }

    pub fn set_book_covers(&self, cx: &mut Context<Self>) -> Task<Result<()>> {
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

    pub fn run_steps(
        &self,
        steps: Vec<(&'static str, LoadStep<Self>)>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        cx.spawn_in(window, async move |this, cx| {
            for (title, step) in steps {
                let result = match this.update_in(cx, |this, window, cx| step(this, window, cx)) {
                    Ok(task) => task.await,
                    Err(error) => Err(error.into()),
                };
                if let Err(error) = result {
                    error.display_error(title, cx);
                    return false;
                }
            }
            true
        })
    }

    pub fn download_epub(
        &mut self,
        isbn: String,
        title: String,
        product_id: String,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let client = self.client.read_with(cx, |this, _| this.clone());
        cx.spawn(async move |this, cx| {
            let Some(handle) = select_save_file(title).await else {
                return Ok(());
            };

            this.update(cx, |this, cx| {
                this.active_downloads.insert(isbn.clone());
                cx.notify();
            })?;

            let key = client.user.sha256_key();
            let task = cx
                .background_spawn(async move {
                    let (temp_path, content_keys) = client.download_raw_epub(&product_id).await?;
                    remove_kobo_drm(key, temp_path, handle.path(), content_keys)
                })
                .await;

            this.update(cx, |this, cx| {
                this.active_downloads.remove(&isbn);
                cx.notify();
            })?;
            task?;

            Ok::<_, Error>(())
        })
        .detach_and_prompt_err("Failed to download epub", window, cx);
    }
}
