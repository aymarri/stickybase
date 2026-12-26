# Stickybase

Sticky notes that live on your desktop, behind your apps. For Windows 10, Windows 11 and macOS.

> **Status: planning.** There is nothing to download yet. The [design and build plan](docs/DESIGN.md) describes what is coming.

```
┌──────────────────────────┐
│ Today                    │  title
│ Saturday errands         │  subheading
│ ☑ Buy milk               │
│ ☐ Call the bank          │
│ + Add item            ◢  │  drag to resize
└──────────────────────────┘
```

## Planned for version 1

- Notes stay on the desktop and never cover your apps
- They come back by themselves when you log in
- Title, subheading, text lines and tickboxes
- Drag to move, resize and reorder
- Your choice of colour, font and text size for each note
- As many notes as you want
- Notes are saved on your computer, with no account, tracking or cloud sync

## Platforms

| System | Plan |
|---|---|
| Windows 11 | Main target, built and tested first |
| Windows 10 | Version 1, once tested on a real Windows 10 PC |
| macOS | Version 1, once tested on a real Mac |
| Linux | Not planned |

If you have a Windows 10 PC or a Mac and can test early builds, please open an issue.

## Built with

Rust, TypeScript, HTML and CSS, using [Tauri 2](https://v2.tauri.app/).

## Licence

[GNU Affero General Public License v3.0 only](LICENSE) (`AGPL-3.0-only`). You can use, change and share Stickybase. If you distribute a modified version, you must share its source code under the same licence.
