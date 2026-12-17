use bytes::Bytes;
use gpui_kit::{Image, ImageFormat, SharedString, Task};
use std::sync::Arc;

#[derive(Debug)]
pub struct SignIn {
    pub qr_code: Arc<Image>,
    pub code: SharedString,
    /// Held so that leaving this screen cancels the polling.
    _poll_task: Task<()>,
}

impl SignIn {
    pub fn new(qr_code: Bytes, code: String, poll_task: Task<()>) -> Self {
        Self {
            qr_code: Arc::new(Image::from_bytes(ImageFormat::Jpeg, qr_code.to_vec())),
            code: code.into(),
            _poll_task: poll_task,
        }
    }
}
