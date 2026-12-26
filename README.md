# Stickybase

Sticky notes that live on your desktop, behind your apps. For Windows 10, Windows 11 and macOS.

> **Status: early test version.** There is no release yet. Version 0.1.0 is being tested on a Windows 11 PC, and the macOS build has not been tried on a real Mac. The [design and build plan](docs/DESIGN.md) lists what is left.

```
┌──────────────────────────┐
│ Today                    │  title
│ Saturday errands         │  subheading
│ ☑ Buy milk               │
│ ☐ Call the bank          │
│ + Item   + Text       ◢  │  drag to resize
└──────────────────────────┘
```

## What it does

- Notes stay on the desktop and never cover your apps
- They come back by themselves when you log in
- Title, subheading, text lines and tickboxes
- Drag to move, resize and reorder
- Your choice of colour, font and text size for each note
- As many notes as you want
- Notes are saved on your computer, with no account, tracking or cloud sync

## Using a note

| To do this | Do this |
|---|---|
| Move a note | Drag the strip along the top |
| Resize it | Drag an edge or a corner |
| Add an item | Press Enter in the item above, or click **Item** |
| Reorder items | Drag the dots left of an item, or press Alt and an arrow key |
| Change colour, font or text size | Click the palette |
| Lock position and size | Click the padlock. You can still tick and type. |
| Delete a note | Click the bin. **Undo** stays on the note for 10 seconds. |

The Stickybase icon in the Windows tray or the Mac menu bar has the rest: new note, hide notes, bring back a deleted note, start at login, and quit. A deleted note can be brought back from there until you quit.

## Where notes are saved

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.aymarri.stickybase` |
| macOS | `~/Library/Application Support/io.github.aymarri.stickybase` |

`notes.json` holds your notes and `notes.backup.json` is the save before it. Uninstalling on Windows leaves both in place.

## Platforms

| System | Plan |
|---|---|
| Windows 11 | Main target, being tested now |
| Windows 10 | Version 1, once tested on a real Windows 10 PC |
| macOS | Version 1, once tested on a real Mac |
| Linux | Not planned |

If you have a Windows 10 PC or a Mac and can test early builds, please open an issue.

## Built with

Rust, TypeScript, HTML and CSS, using [Tauri 2](https://v2.tauri.app/).

## Building it yourself

You need [Node.js](https://nodejs.org/) 22, [Rust](https://rustup.rs/) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm ci
npm run tauri build
```

The tests are `npm test`, and `cargo test` in `src-tauri`.

## Licence

[GNU Affero General Public License v3.0 only](LICENSE) (`AGPL-3.0-only`). You can use, change and share Stickybase. If you distribute a modified version, you must share its source code under the same licence.
