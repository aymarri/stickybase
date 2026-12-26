# Stickybase user guide

To install Stickybase, follow the steps in the [README](../README.md#download).

- [Your first note](#your-first-note)
- [Items](#items)
- [Hiding the title and subheading](#hiding-the-title-and-subheading)
- [Colour, font and size](#colour-font-and-size)
- [The Stickybase icon](#the-stickybase-icon)
- [Updating](#updating)
- [Keyboard](#keyboard)
- [Your notes file](#your-notes-file)
- [Fixing problems](#fixing-problems)

## Your first note

The first time you open Stickybase, a yellow note appears near the top right of your main screen. Type a title, press <kbd>Enter</kbd> for the subheading, and <kbd>Enter</kbd> again for the first item. Everything saves by itself.

Notes sit on the desktop, so an app you open covers them. On Windows, <kbd>Win</kbd> + <kbd>D</kbd> shows the desktop, and pressing it again brings your apps back.

Drag the strip along the top to move a note, and any edge or corner to resize it. When it is where you want it, click the padlock. A locked note can't be moved or resized by accident, but you can still tick and type.

## Items

<img src="images/note.png" alt="A note with the pointer over the second item, showing the dots on its left and a cross on its right" width="290">

- **Tick:** click the box.
- **Add:** press <kbd>Enter</kbd> at the end of an item, or click **Item**. **Text** adds a line without a tickbox.
- **Reorder:** drag the dots on the left of an item. The outline shows where it will land. Drop it on the strip along the top of the note to put it first.
- **Delete:** point at an item and click the cross on its right.
- **Paste a list:** each line becomes its own item.

## Hiding the title and subheading

Point at the title or the subheading and click the crossed-out eye at the end of the line. Your items move up. With both hidden, the first item is at the very top of the note, where the title was, and you can drag any item there. This works on a locked note too.

To bring one back, click **+ Title** or **+ Subheading** below your items. It returns above them, and your items stay in the same order. What you typed in it is kept while it is hidden.

The same choice is at the top of the panel that opens when you click the palette.

## Colour, font and size

<img src="images/style.png" alt="The choices for headings, colour, font and size at the bottom of a note" width="290">

Click the palette. The last square, with the rainbow edge, lets you pick any colour. The text switches between dark and light so that you can read it. The font list has four fonts that come with Stickybase and every font on your computer. If you move your notes to a computer without that font, a similar one is used.

Each note has its own look. A new note made from the plus button starts with the look of the note you clicked it on, including hidden headings.

## The Stickybase icon

The icon is next to the clock on Windows and in the menu bar on a Mac. Click it for this menu:

| Choice | What it does |
|---|---|
| New note | Makes a blank note |
| Hide notes, Show notes | Hides or shows all of them |
| Bring back deleted note | Returns the last note you deleted. Works for the last 10, until you quit. |
| Start at login | Ticked when Stickybase opens by itself after you log in |
| Help | Answers to common questions |
| About Stickybase | The version you have, who made it, and links |
| Check for updates | Asks GitHub if there is a newer version. See [Updating](#updating). |
| Quit Stickybase | Closes the app. Your notes are there when you open it again. |

Windows hides new icons. Click the small **^** arrow next to the clock, then drag the yellow note onto the taskbar.

## Updating

**On Windows:**

1. Right-click the Stickybase icon and choose **Check for updates**.
2. If there is a new version, you see its number and what changed. Click **Update and restart**.
3. Stickybase downloads it, saves your notes, closes, and opens again with the new version.

Your notes, their places and your choice for **Start at login** stay as they are. Stickybase checks that the download really came from its maker, and refuses it if it didn't. It looks for updates only when you ask.

Version 0.1.0 doesn't have this menu item. Quit it, then [download](../README.md#download) and install the new version once, over the old one.

**On a Mac,** quit Stickybase, download the new version and drag it into Applications.

## Keyboard

On a Mac, use <kbd>Cmd</kbd> for a new note and <kbd>Option</kbd> in place of <kbd>Alt</kbd>.

| To do this | Press |
|---|---|
| New note | <kbd>Ctrl</kbd> + <kbd>N</kbd> |
| Go to the next note | <kbd>Ctrl</kbd> + <kbd>Tab</kbd> |
| Open Help | <kbd>F1</kbd> |
| Add an item | <kbd>Enter</kbd> |
| New line inside an item | <kbd>Shift</kbd> + <kbd>Enter</kbd> |
| Move an item up or down | <kbd>Alt</kbd> + <kbd>↑</kbd> or <kbd>↓</kbd> |
| Remove an empty item | <kbd>Backspace</kbd> |
| Hide the title or subheading | From its text, <kbd>Tab</kbd> to the crossed-out eye, then <kbd>Space</kbd> |
| Tick an item | <kbd>Shift</kbd> + <kbd>Tab</kbd> to its box, then <kbd>Space</kbd> |
| Move the note | <kbd>Shift</kbd> + <kbd>Tab</kbd> until the top strip is outlined, then arrow keys |
| Resize the note | With the top strip outlined, <kbd>Shift</kbd> + arrow keys |

Notes don't appear in Alt+Tab. To reach one without a mouse, open Stickybase again from the Start menu or Applications. It doesn't start a second copy. It moves the keyboard to your first note.

## Your notes file

Choose **Help** from the icon, open **How do I back up my notes**, and click **Open the notes folder**. The folder is:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.aymarri.stickybase` |
| macOS | `~/Library/Application Support/io.github.aymarri.stickybase` |

`notes.json` holds your notes. `notes.backup.json` is the save before it, and Stickybase uses it if the first file is damaged.

**To make your own backup,** quit Stickybase and copy `notes.json` somewhere safe.

**To move to another computer:**

1. Install Stickybase there, open it once, then quit it.
2. Copy your `notes.json` into the folder above on that computer, replacing the one there.
3. Open Stickybase.

## Fixing problems

**I can't find a note.** It is probably behind an app. On Windows, press <kbd>Win</kbd> + <kbd>D</kbd>. If it isn't on the desktop, click the Stickybase icon and choose **Show notes** or **Bring back deleted note**.

**A note won't move or resize.** Click its padlock to unlock it.

**Stickybase doesn't start when I log in.** Click its icon and check that **Start at login** is ticked. On Windows, also look in **Settings**, **Apps**, **Startup**, where Stickybase must be on.

**Check for updates can't reach GitHub.** Check that you are online and try again. A company or school network may block it. You can still download the new version in your browser and install it over the old one.

**A note is in front of an app, or vanishes with the desktop.** That should never happen. While you can see the problem, choose **Help** from the icon and click **Make a report**. Then [tell us on GitHub](https://github.com/aymarri/stickybase/issues/new/choose) and add the report. It lists the kinds of windows that are open and the programs they belong to, so read it before you post it. It does not include window titles or anything from your notes.

**A note says it was opened from a backup.** The notes file was damaged, so Stickybase used the save before it. The damaged file is kept in the notes folder with a name that starts with `damaged`.
