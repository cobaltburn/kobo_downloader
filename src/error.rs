use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    ReqwestMiddleware(#[from] reqwest_middleware::Error),

    #[error(transparent)]
    HtmlParse(#[from] tl::ParseError),

    #[error(transparent)]
    UrlParse(#[from] url::ParseError),

    #[error(transparent)]
    StdIo(#[from] std::io::Error),

    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),

    #[error(transparent)]
    InvalidHeaderValue(#[from] reqwest::header::InvalidHeaderValue),

    #[error(transparent)]
    InvalidLength(#[from] aes::cipher::InvalidLength),

    #[error(transparent)]
    BlockPadding(#[from] aes::cipher::block_padding::Error),

    #[error(transparent)]
    Base64Decode(#[from] base64::DecodeError),

    #[error(transparent)]
    Zip(#[from] zip::result::ZipError),

    #[error(transparent)]
    QuickXml(#[from] quick_xml::errors::Error),

    #[error(transparent)]
    Utf8(#[from] std::str::Utf8Error),

    #[error(transparent)]
    Gpui(#[from] gpui_kit::private::anyhow::Error),

    #[error("Error: {0:?}")]
    Message(String),
}

impl Error {
    /// An error described by a message, for failures that aren't from another library.
    pub fn msg(message: impl Into<String>) -> Self {
        Error::Message(message.into())
    }
}
