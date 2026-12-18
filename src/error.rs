use thiserror::Error;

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
}
