use gpui_kit::{App, AsyncWindowContext, Task, Window};
use thiserror::Error;

use crate::dialogs::error_dialog;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),

    #[error(transparent)]
    ReqwestMiddlewareError(#[from] reqwest_middleware::Error),

    #[error(transparent)]
    HtmlParseError(#[from] tl::ParseError),

    #[error(transparent)]
    UrlParseError(#[from] url::ParseError),

    #[error(transparent)]
    StdIoError(#[from] std::io::Error),

    #[error(transparent)]
    SerdeJsonError(#[from] serde_json::Error),

    #[error(transparent)]
    InvalidHeaderValueError(#[from] reqwest::header::InvalidHeaderValue),
    #[error(transparent)]
    InvalidLengthError(#[from] aes::cipher::InvalidLength),

    #[error(transparent)]
    BlockPaddingError(#[from] aes::cipher::block_padding::Error),

    #[error(transparent)]
    Base64DecodeError(#[from] base64::DecodeError),

    #[error(transparent)]
    ZipError(#[from] zip::result::ZipError),

    #[error(transparent)]
    QuickXmlError(#[from] quick_xml::errors::Error),

    #[error(transparent)]
    Utf8Error(#[from] std::str::Utf8Error),

    #[error(transparent)]
    GpuiError(#[from] gpui_kit::private::anyhow::Error),

    #[error("Error: {0:?}")]
    Error(String),
}

impl Error {
    pub fn error(error: impl Into<String>) -> Self {
        Error::Error(error.into())
    }

    pub fn display_error(self, title: &'static str, cx: &mut AsyncWindowContext) {
        log::error!("{title}: {self:#}");
        cx.spawn(async move |_| error_dialog(title, format!("{self:#}")).await)
            .detach();
    }

    /// Shows the error in a dialog of its own, so it outlives the task reporting it.
    pub fn prompt(self, title: &'static str, window: &Window, cx: &App) {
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
