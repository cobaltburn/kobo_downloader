use crate::error::{Error, Result};
use gpui_kit::{App, AsyncWindowContext, Task, Window};

pub async fn error_dialog(title: &str, description: String) {
    rfd::AsyncMessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_description(description)
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title(title)
        .show()
        .await;
}

pub async fn select_save_file(title: String) -> Option<rfd::FileHandle> {
    rfd::AsyncFileDialog::new()
        .set_title("save epub")
        .set_file_name(format!("{title}.epub"))
        .add_filter("epub", &["epub"])
        .save_file()
        .await
}

pub trait ErrorDialog {
    fn display_error(self, title: &'static str, cx: &mut AsyncWindowContext);

    /// Shows the error in a dialog of its own, so it outlives the task reporting it.
    fn prompt(self, title: &'static str, window: &Window, cx: &App);
}

impl ErrorDialog for Error {
    fn display_error(self, title: &'static str, cx: &mut AsyncWindowContext) {
        log::error!("{title}: {self:#}");
        cx.spawn(async move |_| error_dialog(title, format!("{self:#}")).await)
            .detach();
    }

    fn prompt(self, title: &'static str, window: &Window, cx: &App) {
        Task::ready(Err::<(), _>(self)).detach_and_prompt_err(title, window, cx);
    }
}

pub trait TaskExt {
    /// Run the task. If it returns an error, show it in a dialog.
    fn detach_and_prompt_err(self, title: &'static str, window: &Window, cx: &App);
}

impl<T: 'static> TaskExt for Task<Result<T>> {
    fn detach_and_prompt_err(self, title: &'static str, window: &Window, cx: &App) {
        window
            .spawn(cx, async move |cx| {
                if let Err(error) = self.await {
                    error.display_error(title, cx);
                }
            })
            .detach();
    }
}
