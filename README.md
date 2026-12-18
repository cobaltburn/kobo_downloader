# kobo_downloader

A desktop app for downloading the books in your Kobo library as EPUB files.
It signs in as a Kobo device, lists your library grouped by series, and saves
the books you pick with Kobo's DRM removed, so they open in any EPUB reader.

Built with [gpui-kit](https://crates.io/crates/gpui-kit).

## Usage

```sh
cargo run --release
```

1. Click **login**, then scan the QR code (or enter the code shown) on Kobo's site.
2. Choose a series from the dropdown, or leave it empty to see every book.
3. Click a cover and choose where to save the EPUB.

**logout** forgets the account and the device, the same as a fresh install.

## Files

| What   | Where                                                           |
| ------ | --------------------------------------------------------------- |
| Login  | `~/.config/kobo-downloader/config.json` (readable only by you)  |
| Log    | `kobo_downloader.log` in the folder the app was started from    |

## Development

```sh
cargo test
cargo clippy --all-targets
```

Themes are JSON files in `themes/` and are built into the binary. To add one,
drop the file in and list it in `THEME_FILES` in `src/theme.rs` (a test checks
the two match).

### Layout

The UI follows an Elm-like split: each view has a `state.rs` (its data),
`update.rs` (what it does), `view.rs` (its `Render` impl), and `widget.rs`
(the pieces it renders).

```
src/
├── main.rs          Logging and window setup
├── downloader/      The root view: picks the screen, runs startup, sign in, and logout
│   └── settings.rs  Loading and saving the login
├── screen/
│   ├── sign_in/     The QR code shown while signing in
│   └── library/     The book grid, series filter, and EPUB downloads
├── widget/          Reusable UI components (BookIcon)
├── kobo/            Everything that talks to Kobo; no UI code (except cover images)
│   ├── client/      The HTTP client: requests, sign in, and token refreshing
│   ├── model/       The JSON the Kobo API sends and receives
│   ├── parse/       Reading the sign-in page HTML and the EPUB package (OPF)
│   ├── constants.rs API endpoints and the device identity the app reports
│   ├── drm.rs       Decrypting a downloaded EPUB
│   ├── token.rs     Access and refresh tokens
│   └── user.rs      The account and the device ids
├── steps.rs         Running a load as a sequence of steps, stopping at the first error
├── dialogs.rs       Error and save-file dialogs
├── error.rs         The app's `Error` type
└── theme.rs         The built-in themes
```
