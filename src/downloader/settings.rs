use crate::{
    downloader::CONFIG_FILE,
    error::{Error, Result},
    kobo::{Token, User},
};
use futures::channel::oneshot;
use gpui_kit::{App, AppContext as _, Task};
use serde::{Deserialize, Serialize};
use smol::channel::{self, Sender};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{self, ErrorKind, Write as _},
    path::Path,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub user: User,
    pub auth_token: Option<Token>,
}

enum Change {
    Save(Settings),
    Remove,
}

type Request = (Change, oneshot::Sender<Result<()>>);

/// Saves and removes the config file one change at a time, in the order they were asked for.
/// Otherwise a save that started before logout could finish after logout removed the file,
/// and the next launch would sign the user back in.
#[derive(Debug, Clone)]
pub struct SettingsFile {
    changes: Sender<Request>,
}

impl SettingsFile {
    /// The writer stops once every `SettingsFile` is dropped.
    pub fn new(cx: &App) -> Self {
        let (changes, queue) = channel::unbounded::<Request>();
        cx.background_spawn(async move {
            while let Ok((change, done)) = queue.recv().await {
                let result = smol::unblock(move || change.apply()).await;
                done.send(result).ok();
            }
        })
        .detach();
        Self { changes }
    }

    pub fn save(&self, settings: Settings, cx: &App) -> Task<Result<()>> {
        self.queue(Change::Save(settings), cx)
    }

    pub fn remove(&self, cx: &App) -> Task<Result<()>> {
        self.queue(Change::Remove, cx)
    }

    /// The change is queued right away, so it's ordered by when this is called
    /// rather than when the returned task is polled.
    fn queue(&self, change: Change, cx: &App) -> Task<Result<()>> {
        let stopped = || Error::error("The config file writer has stopped");
        let (done, result) = oneshot::channel();
        if self.changes.try_send((change, done)).is_err() {
            return Task::ready(Err(stopped()));
        }
        cx.background_spawn(async move { result.await.unwrap_or_else(|_| Err(stopped())) })
    }
}

impl Change {
    fn apply(self) -> Result<()> {
        match self {
            Change::Save(settings) => {
                let contents = serde_json::to_vec_pretty(&settings)?;
                write_private(&CONFIG_FILE, &contents)?;
            }
            Change::Remove => match fs::remove_file(&*CONFIG_FILE) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
                _ => (),
            },
        }
        Ok(())
    }
}

/// Writes a file only the current user can read, since the config holds the Kobo tokens.
/// The contents go into a new temporary file that is renamed over the old one. A config
/// written by an older version may be readable by others, and its permissions would
/// survive being truncated and rewritten in place.
fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut dir = DirBuilder::new();
    dir.recursive(true);
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        dir.mode(0o700);
        options.mode(0o600);
    }

    if let Some(parent) = path.parent() {
        dir.create(parent)?;
    }
    let temp = path.with_extension("json.tmp");
    options.open(&temp)?.write_all(contents)?;
    fs::rename(&temp, path)
}

#[cfg(all(test, unix))]
mod tests {
    use super::write_private;
    use std::{fs, os::unix::fs::PermissionsExt as _};

    #[test]
    fn config_is_private_even_when_replacing_a_public_one() {
        let dir = std::env::temp_dir().join(format!("kobo-settings-test-{}", std::process::id()));
        let path = dir.join("nested").join("config.json");
        let mode =
            |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;

        write_private(&path, b"first").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);

        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        write_private(&path, b"second").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert!(!path.with_extension("json.tmp").exists());

        fs::remove_dir_all(&dir).unwrap();
    }
}
