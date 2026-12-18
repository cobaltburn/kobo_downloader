//! Loading done as a sequence of steps, such as authenticate → fetch books → fetch covers.

use crate::{dialogs::ErrorDialog as _, error::Result};
use gpui_kit::{Context, Task, Window};

/// One step of a load. It starts its work and returns the task doing it.
pub type LoadStep<T> = fn(&T, &mut Window, &mut Context<T>) -> Task<Result<()>>;

/// Runs the steps in order, stopping at the first failure and showing its error
/// under the step's title. Resolves to whether they all succeeded.
///
/// Each step clones the client when it starts, so a step must only be started
/// once the previous one has finished updating the entity (auth token, resources, books).
pub fn run_steps<T: 'static>(
    steps: Vec<(&'static str, LoadStep<T>)>,
    window: &Window,
    cx: &mut Context<T>,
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
