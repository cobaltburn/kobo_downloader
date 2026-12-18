use crate::{
    dialogs::select_save_file,
    error::{Error, Result, TaskExt},
    kobo::drm::remove_kobo_drm,
    screen::{Library, LibraryEvent, LoadStep},
};
use async_compat::Compat;
use gpui_kit::{AppContext, ClickEvent, Context, Task, Window};
use smol::stream::StreamExt as _;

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
        &self,
        title: String,
        product_id: String,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let client = self.client.read_with(cx, |this, _| this.clone());
        cx.spawn(async move |_, cx| {
            let Some(handle) = select_save_file(title).await else {
                return Ok(());
            };

            let key = client.user.sha256_key();
            let (temp_path, content_keys) = cx
                .background_spawn(async move { client.download_raw_epub(&product_id).await })
                .await?;
            cx.background_spawn(async move {
                remove_kobo_drm(key, temp_path, handle.path(), content_keys)
            })
            .await?;

            Ok::<_, Error>(())
        })
        .detach_and_prompt_err("Failed to download epub", window, cx);
    }
}
