# Contributing to Stickybase

You don't need to write code to help. Trying Stickybase on a computer we don't have is worth just as much.

## Report a problem

[Open an issue](https://github.com/aymarri/stickybase/issues/new/choose) and say what you did, what you expected and what you saw. If a note is in the wrong place, choose **Help** from the Stickybase icon and click **Make a report** while you can see it.

Issues are public. Check that screenshots and reports don't show anything private.

## Test it on your computer

We need people with **Windows 10**, a **Mac** or **more than one screen**. Install Stickybase, make a note with one tickbox, and go through this list:

- [ ] The note stays behind a normal window and a maximised one
- [ ] You can tick the box and type without the note coming in front of an app
- [ ] The note is still there when you show the desktop (Win+D, or click the wallpaper on a Mac)
- [ ] It goes back behind your apps afterwards
- [ ] It is not in the taskbar, Dock, Alt+Tab or Cmd+Tab
- [ ] It comes back in the same place after you restart the computer
- [ ] With two screens: it stays on the second one after a restart, and moves to the first if you unplug it

Open an issue with your system version and the results, even if everything passed.

## Change the code

For anything bigger than a small fix, please open an issue first so we can agree on it. Reminders, sync, accounts, Markdown, automatic updates and Linux are not planned for version 1. The [design and build plan](docs/DESIGN.md) explains why the app works the way it does.

You need [Node.js](https://nodejs.org/) 22, [Rust](https://rustup.rs/) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm ci
npm run tauri dev
```

Quit the installed Stickybase first. Only one copy runs at a time, and both use the same notes file, so back up your notes.

To build an installer:

```bash
npm run tauri build
```

### Where things are

| Folder or file | What it does |
|---|---|
| `src/` | What you see in a note, and the Help window |
| `src-tauri/src/desktop/` | Keeps notes on the desktop, with one file for each system |
| `src-tauri/src/notes/` | Note data and the rules for changing it |
| `src-tauri/src/storage/` | Loading, saving and backups |
| `src-tauri/src/windows.rs` | Opens, places, shows and hides notes |
| `scripts/desktop-check.ps1` | Installs and uses the app on GitHub's Windows machines. Don't run it on your own PC: it closes programs, changes settings and deletes the notes. |

On Windows, don't change a note window's settings through Tauri after it is open. Tauri believes the window is hidden and will hide it. Use the functions in `desktop` instead.

### Before you open a pull request

```bash
npm test
```

```bash
npm run build
```

Then, inside `src-tauri`:

```bash
cargo fmt --check
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

GitHub runs these too, along with the Windows desktop checks. Please add a test when you fix a bug.

Some rules that keep the app what it is:

- A note must never cover an app, and must never lose what someone wrote.
- The app makes no network requests.
- Don't copy code from other sticky note projects.
- New libraries and fonts need a licence that works with AGPL-3.0. After adding or updating one, run `scripts/licences.sh`.

If you change how a note looks, `scripts/screenshots.cjs` makes the pictures in the README again.

## Licence

Stickybase is licensed under [AGPL-3.0-only](LICENSE), and contributions are accepted under the same licence.
