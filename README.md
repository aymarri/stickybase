# Stickybase

**Sticky notes that stay on your desktop, behind your apps.** Free and open source, for Windows and macOS.

![Three notes on a desktop, with an app window open in front of one of them](docs/images/notes.png)

Write a list, tick things off, and leave it there. Your apps open on top of your notes, and the notes are back on your desktop the next time you log in.

## Download

| Your computer | Download | Status |
|---|---|---|
| **Windows 11** | [**Stickybase for Windows**](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-Windows-Setup.exe) | Tested |
| **Windows 10** | [Stickybase for Windows](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-Windows-Setup.exe) (the same file) | Beta, not yet tried on a real PC |
| **Mac** (macOS 11 or later) | [Stickybase for Mac](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-macOS-beta.dmg) | Beta, not yet tried on a real Mac |

You don't need an account or administrator rights on Windows. Older versions are on the [releases page](https://github.com/aymarri/stickybase/releases).

### Install on Windows

1. Click the Windows link above. The file goes to your **Downloads** folder.
2. Open **Stickybase-Windows-Setup.exe**.
3. If you see a blue box that says **Windows protected your PC**, click **More info**, then **Run anyway**. ([Why does this happen?](#why-does-windows-or-my-mac-show-a-warning))
4. Click **Next** until it finishes, then open Stickybase.

A yellow note appears near the top right of your desktop, ready for you to type. If you can't see it, press <kbd>Win</kbd> + <kbd>D</kbd>.

<details>
<summary>My browser won't keep the file</summary>

- **Edge:** point at the download, click the three dots, then **Keep**. Click **Show more**, then **Keep anyway**.
- **Chrome:** open the downloads list, click the arrow or three dots next to the file, then **Keep**.

The wording changes a little between browser versions.
</details>

<details>
<summary>There is no "Run anyway" button</summary>

Your PC may have Smart App Control turned on, or be managed by a school or workplace. Both can block apps that are not signed, and there is no way to allow just one. Please wait for a signed version instead of turning your protection off.
</details>

### Install on a Mac

1. Click the Mac link above and open the downloaded file.
2. Drag **Stickybase** into **Applications**, then open it from there.
3. Your Mac will say it can't check the app. Click **Done**.
4. Open **System Settings**, then **Privacy & Security**. Scroll down and click **Open Anyway** next to the message about Stickybase.

You only do this once for each version.

### Why does Windows or my Mac show a warning?

Both systems warn about apps that have not been signed with a paid or approved certificate. Stickybase doesn't have one yet, and is [working towards a free one](docs/RELEASING.md#the-windows-warning). The warning means the system doesn't recognise the app, and it isn't a report that something was found.

Only download Stickybase from this page. All the code is public, and GitHub builds the downloads from it. Each release also has a `SHA256SUMS.txt` file if you want to check that your download is the same one.

## Using a note

<img src="docs/images/note.png" alt="A yellow note with a title, a subheading, four tickboxes and a line of text" width="290"> <img src="docs/images/style.png" alt="The same note with the choices for headings, colour, font and text size open" width="290">

| To do this | Do this |
|---|---|
| Move a note | Drag the strip along the top |
| Resize it | Drag an edge or a corner |
| Add an item | Press <kbd>Enter</kbd> in the item above, or click **Item** |
| Add a line without a tickbox | Click **Text** |
| Reorder items | Drag the dots on the left of an item. An outline shows where it will land. |
| Change colour, font or text size | Click the palette |
| Hide the title or subheading | Point at it and click the crossed-out eye at its end. Your items move up, and you can drag any of them to the very top. |
| Bring it back | Click **+ Title** or **+ Subheading** below your items. Your text is still there. |
| Keep it in place | Click the padlock. You can still tick and type. |
| Make another note | Click the plus |
| Delete a note | Click the bin. You have 10 seconds to click **Undo**. |

The buttons appear when you point at a note.

**The Stickybase icon** is next to the clock on Windows and in the menu bar on a Mac. Click it to make a note, hide your notes, bring back a deleted one, choose whether Stickybase starts at login, check for updates, or open Help. On Windows it may be behind the small **^** arrow.

The [user guide](docs/USER-GUIDE.md) covers keyboard shortcuts, backups, moving to another computer and fixing problems.

## Updating and removing

**To update on Windows,** right-click the Stickybase icon and choose **Check for updates**. If there is a new version, click **Update and restart**. Stickybase saves your notes, closes for a few seconds and opens again. It never checks by itself.

**If you have version 0.1.0,** it doesn't have that button. Quit Stickybase from its icon, then download and install the new version once, over the old one. Your notes stay.

**To update on a Mac,** quit Stickybase, download the new version and drag it into Applications.

**To remove it on Windows,** open **Settings**, **Apps**, **Installed apps**, and uninstall Stickybase. Your notes stay on the computer unless you tick **Delete the application data**.

**To remove it on a Mac,** untick **Start at login** in its menu, quit it, and move it from Applications to the Bin.

## Your privacy

Your notes are saved in a file on your computer. Stickybase has no account, tracking or sync. It goes online only when you click **Check for updates** or **Update and restart**. It then asks GitHub for the newest version and sends nothing about you or your notes. As with any website, GitHub can see your internet address. The buttons in Help that lead to a web page open it in your browser.

The file is not encrypted, so don't keep passwords in a note.

## What has been tested

| System | Result |
|---|---|
| Windows 11 | Used on a real laptop, including a restart. Every change is also tested on a Windows 11 machine at GitHub, with real clicks and key presses. |
| Windows 10 | Not tried yet |
| macOS | Builds, but nobody has run it on a real Mac |
| Display scaling | At 150%, a note grows with everything else, stays on the screen and keeps its size after a restart |
| Several screens | Not tried with real monitors. A note does come back if the screen it was on gets smaller. |
| Memory | One note used 54 to 78 MB and three used 88 to 122 MB on GitHub's Windows machines. When you are not using it, it uses almost no processor time. |

If you have a Windows 10 PC or a Mac, [trying it and telling us what happens](https://github.com/aymarri/stickybase/issues/new/choose) is the most useful help you can give.

Reminders, sync and Linux are not planned for the first version. The [design and build plan](docs/DESIGN.md) explains the choices and lists the test results.

Stickybase is built with [Tauri 2](https://v2.tauri.app/), Rust and TypeScript. If something doesn't work, [report a problem](https://github.com/aymarri/stickybase/issues/new/choose).

## Licence

[GNU Affero General Public License v3.0 only](LICENSE) (`AGPL-3.0-only`). You can use, change and share Stickybase. If you distribute a modified version, you must share its source code under the same licence. The fonts and libraries it includes are listed under **Help**, **Licences** in the app.
