mod settings;
mod state;
mod update;
mod view;
mod widget;

use crate::error::Result;
use gpui_kit::{Context, Task};

pub use state::*;
pub use update::*;
pub use view::*;
pub use widget::*;

pub type InitStep = fn(&Downloader, &mut Context<Downloader>) -> Task<Result<()>>;
