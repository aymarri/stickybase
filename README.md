<div align="center">

<img src="src-tauri/icons/128x128.png" alt="" width="88">

# Stickybase

**Sticky notes that stay on your desktop, behind your apps.**

Free and open source, for Windows and macOS

[**Download**](#download) · [User guide](docs/USER-GUIDE.md) · [Report a problem](https://github.com/aymarri/stickybase/issues/new/choose)

</div>

![A desktop at dusk with four coloured notes on it. An open document covers part of one note.](docs/images/desktop.jpg)

Write a list, tick things off, and leave it there. Your apps open on top of your notes, so they never get in the way. On Windows, press <kbd>Win</kbd> + <kbd>D</kbd> to see them all. They are in the same place the next time you log in.

<table>
<tr>
<td width="33%"><img src="docs/images/note.jpg" alt="A yellow note with ticked and unticked items. The dots for dragging are on the left of each one."></td>
<td width="33%"><img src="docs/images/style.jpg" alt="A blue note with the choices for headings, colour, font and text size open"></td>
<td width="33%"><img src="docs/images/drag.jpg" alt="A pink note with no title. The last item is being dragged to the top."></td>
</tr>
<tr>
<td valign="top"><b>Lists and plain text</b><br>Press Enter for the next item, and tick it when it's done.</td>
<td valign="top"><b>Your colours and fonts</b><br>Pick any colour, and any font on your computer.</td>
<td valign="top"><b>Only what you need</b><br>Hide the title and drag any item to the very top.</td>
</tr>
</table>

Notes save as you type, in a file on your own computer. There is no account and no tracking. If you delete the wrong thing, <kbd>Ctrl</kbd> + <kbd>Z</kbd> brings it back, and Stickybase keeps a copy of your notes for each of the last seven days that you changed something.

## Download

| Your computer | Download | Status |
|---|---|---|
| **Windows 11** | [**Stickybase for Windows**](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-Windows-Setup.exe) | Tested |
| **Windows 10** | [Stickybase for Windows](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-Windows-Setup.exe) (the same file) | Tested |
| **Mac** (macOS 11 or later) | [Stickybase for Mac](https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-macOS-beta.dmg) | Beta, not yet tried on a real Mac |

You don't need administrator rights on Windows. Older versions are on the [releases page](https://github.com/aymarri/stickybase/releases).

### Install on Windows

You will probably see one or two warnings on the way. They appear because Windows [doesn't recognise Stickybase yet](#why-is-there-a-warning).

1. **Download it** from the table above. If your browser holds the file back, [tell it to keep the file](#if-your-browser-holds-the-file-back).
2. **Open `Stickybase-Windows-Setup.exe`** from your Downloads folder.
3. **If a blue box says "Windows protected your PC",** click the small **More info** link in its text. A new button appears at the bottom. Click **Run anyway**.
4. **Click Next** until it finishes, then open Stickybase.

A yellow note appears near the top right of your desktop, ready for you to type. If you can't see it, press <kbd>Win</kbd> + <kbd>D</kbd>.
Or check the hidden app icons on the bottom right of your taskbar

#### If your browser holds the file back

| Browser | What to do |
|---|---|
| **Chrome** or **Brave** | Open the downloads list at the top right. Click the arrow or three dots next to the file, then **Keep**. |
| **Edge** | Point at the file in the downloads list, click the three dots, then **Keep**. Click **Show more**, then **Keep anyway**. |

The wording changes a little between versions. If the browser asks whether you're sure, choose the option that keeps the file.

#### If there is no "Run anyway" button

Your PC may have Smart App Control turned on, or be managed by a school or workplace. Both can block apps that are not signed, and you can't make an exception for one app. Please don't turn your protection off just for Stickybase.

### Install on a Mac

1. **Download it** from the table above and open the file.
2. **Drag Stickybase into Applications,** then open it from there.
3. **Your Mac will say it can't check the app.** Click **Done**.
4. **Open System Settings, then Privacy & Security.** Scroll down and click **Open Anyway** next to the message about Stickybase.

You do this once for each version.

### Why is there a warning?

Windows and macOS warn about apps that don't have an approved certificate, and Stickybase [doesn't have one yet](docs/RELEASING.md#the-windows-warning). The warning means your computer doesn't recognise the app. It doesn't mean it found something harmful.

Only download Stickybase from this page. All the code is public, and GitHub builds the downloads from it. To check that your download is the same file, compare it with `SHA256SUMS.txt` on the [releases page](https://github.com/aymarri/stickybase/releases).

## Using a note

The buttons appear when you point at a note.

| To do this | Do this |
|---|---|
| Move a note | Drag the strip along the top |
| Resize it | Drag an edge or a corner |
| Add an item | Press <kbd>Enter</kbd> in the item above, or click **Item** |
| Add a line without a tickbox | Click **Text** |
| Undo or redo | Press <kbd>Ctrl</kbd> + <kbd>Z</kbd> or <kbd>Ctrl</kbd> + <kbd>Y</kbd>, or click the curved arrows at the top |
| Reorder items | Drag the dots on the left of an item. An outline shows where it will land. |
| Give an item a date | Point at it and click the calendar, or press <kbd>Ctrl</kbd> + <kbd>D</kbd> |
| Remove all finished items | Click **Clear finished** below your items |
| Open a link | Click the small arrow at the end of the item |
| Change colour, font or text size | Click the palette |
| Copy a note as plain text | Click the palette, then **Copy as text** |
| Hide the title or subheading | Point at it and click the crossed-out eye at its end. Your items move up, and you can drag any of them to the very top. |
| Bring it back | Click **+ Title** or **+ Subheading** below your items. Your text is still there. |
| Keep it in place | Click the padlock. You can still tick and type. |
| Make another note | Click the plus |
| Find something, or add to a note from any app | Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>N</kbd>. See [Find or add](#find-or-add). |
| Delete a note | Click the bin. **Undo** stays there for 5 seconds, or until you click the cross. After that, the Stickybase icon can still bring the note back for 30 days. |

### Find or add

<img src="docs/images/find.png" alt="The Find or add window. A search for the word print shows items from three notes, grouped under the title and colour of each note." width="400">
<img src="docs/images/due.png" alt="The same window with nothing typed. Items with a date are listed under Late, Today and Later, each with the name of its note." width="400">

Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>N</kbd> in any app. A small window opens in front of it:

- **To write something down,** type it, choose a note and press <kbd>Enter</kbd>. Press <kbd>Esc</kbd> and you are back in your app.
- **To find something,** type a word in the second box. You can tick an item right there, or click it to see it on your desktop.
- **To see what is due,** leave the second box empty. Everything with a date is listed, from all your notes, with the most overdue first.

On a Mac the keys are <kbd>Cmd</kbd> + <kbd>Option</kbd> + <kbd>N</kbd>. You can change them or turn them off in **Settings**. The window also opens from the Stickybase icon, and with <kbd>Ctrl</kbd> + <kbd>F</kbd> on a note.

### The icon and Settings

**The Stickybase icon** is next to the clock on Windows and in the menu bar on a Mac. Click it to make a note, find something, hide your notes, bring back a deleted one, choose whether Stickybase starts at login, check for updates, or open Settings and Help. On Windows it may be behind the small **^** arrow.

**Settings** is where you choose how new notes look, change the keys for Find or add, and go back to an earlier day.

The [user guide](docs/USER-GUIDE.md) covers keyboard shortcuts, going back to an earlier day and moving to another computer. It also answers [questions and problems](docs/USER-GUIDE.md#questions-and-problems).

## Updating and removing

**To update on Windows,** right-click the Stickybase icon and choose **Check for updates**. If there is a new version, click **Update and restart**. Stickybase saves your notes, closes for a few seconds and opens again. It never checks by itself.

**If you have version 0.1.0,** it doesn't have that button. Quit Stickybase from its icon, then download and install the new version once, over the old one. Your notes stay.

**To update on a Mac,** quit Stickybase, download the new version and drag it into Applications.

**To remove it on Windows,** open **Settings**, **Apps**, **Installed apps**, and uninstall Stickybase. Your notes stay on the computer unless you tick **Delete the application data**.

**To remove it on a Mac,** untick **Start at login** in its menu, quit it, and move it from Applications to the Bin.

## Your privacy

Your notes are saved in a file on your computer. Stickybase has no account, tracking or sync. The app goes online only when you click **Check for updates** or **Update and restart**. It then asks GitHub for the newest version and sends nothing about you or your notes. As with any website, GitHub can see your internet address. Links in your notes, and the buttons in Help that lead to a web page, open in your browser when you click them.

Text that you delete stays on your computer for a while, in deleted notes and in the daily copies. To remove it for good, open **Settings** and click **Remove deleted notes and old copies**.

## What has been tested

| System | Result |
|---|---|
| Windows 11 | Used on a real laptop, including a restart. Every change is also tested on a Windows 11 machine at GitHub, with real clicks and key presses. |
| macOS | Builds, but nobody has run it on a real Mac |
| Display scaling | At 150%, a note grows with everything else, stays on the screen and keeps its size after a restart |
| Several screens | Not tried with real monitors yet. At GitHub, a note moves into view when its part of the screen disappears, and goes back to its place when that part returns. |
| Memory | Stickybase itself used 3 to 4.5 MB with one note and 5 MB with three on Windows 11. It draws notes with WebView2, a part of Windows that Task Manager lists separately. Together they used about 60 MB with one note and 100 MB with three, a minute after starting. That differed a lot between test machines: 40 to 84 MB and 72 to 122 MB. Find or add needs about 25 MB more, and gives it back when you haven't opened it for 5 minutes. |
| Processor | Almost nothing when you are not using it |

## More

An item can have a date, but nothing pops up when it is due. Pop-up reminders, sync and Linux are not planned for now. The [design and build plan](docs/DESIGN.md) explains the choices and lists the test results.

Stickybase is built with [Tauri 2](https://v2.tauri.app/), Rust and TypeScript. If something doesn't work, [report a problem](https://github.com/aymarri/stickybase/issues/new/choose).

## Licence

[GNU Affero General Public License v3.0 only](LICENSE) (`AGPL-3.0-only`). You can use, change and share Stickybase. If you distribute a modified version, you must share its source code under the same licence. The fonts and libraries it includes are listed under **Help**, **Licences** in the app.
