use gpui_kit::Entity;

mod library;
mod sign_in;

pub use library::*;
pub use sign_in::*;

#[derive(Debug, Clone, Default)]
pub enum Screen {
    #[default]
    Landing,
    SignIn(Entity<SignIn>),
    Library(Entity<Library>),
}
