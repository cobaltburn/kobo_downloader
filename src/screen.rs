mod library;
mod sign_in;

use gpui_kit::Entity;

pub use library::*;
pub use sign_in::*;

#[derive(Debug, Default)]
pub enum Screen {
    #[default]
    Landing,
    SignIn(SignIn),
    Library(Entity<Library>),
}
