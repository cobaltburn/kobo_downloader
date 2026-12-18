mod library;
mod sign_in;

use crate::error::Result;
use gpui_kit::{Context, Entity, Task, Window};

pub use library::*;
pub use sign_in::*;

pub type LoadStep<T> = fn(&T, window: &mut Window, &mut Context<T>) -> Task<Result<()>>;

#[derive(Debug, Default)]
pub enum Screen {
    #[default]
    Landing,
    SignIn(SignIn),
    Library(Entity<Library>),
}
