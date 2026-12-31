# Stickybase user guide

To install Stickybase, follow the steps in the [README](../README.md#download).

- [Your first note](#your-first-note)
- [Items](#items)
- [Dates](#dates)
- [Find or add](#find-or-add)
- [Small labels](#small-labels)
- [Notes on your iPhone](#notes-on-your-iphone)
- [Undo](#undo)
- [Finished items](#finished-items)
- [Links](#links)
- [Copying a note](#copying-a-note)
- [Hiding the title and subheading](#hiding-the-title-and-subheading)
- [Colour, font and size](#colour-font-and-size)
- [The Stickybase icon](#the-stickybase-icon)
- [Settings](#settings)
- [Going back to an earlier day](#going-back-to-an-earlier-day)
- [Updating](#updating)
- [Keyboard](#keyboard)
- [Your notes file](#your-notes-file)
- [Questions and problems](#questions-and-problems)

## Your first note

The first time you open Stickybase, a yellow note appears near the top right of your main screen. Type a title, press <kbd>Enter</kbd> for the subheading, and <kbd>Enter</kbd> again for the first item. Everything saves by itself.

The very first note also shows the keys for [Find or add](#find-or-add) at its bottom. Close that message with its cross. It doesn't come back.

Notes sit on the desktop, so an app you open covers them. On Windows, <kbd>Win</kbd> + <kbd>D</kbd> shows the desktop, and pressing it again brings your apps back.

Drag the strip along the top to move a note, and any edge or corner to resize it. When it is where you want it, click the padlock. A locked note can't be moved or resized by accident, but you can still tick and type.

These buttons are at the top of every note:

| Button | What it does |
|---|---|
| Curved arrows | [Undo](#undo) a change, or do it again. They appear when there is something to undo or redo. |
| Two arrows pointing at each other | Shrinks the note to a [small label](#small-labels) |
| Plus | Makes another note with the same look |
| Palette | [Colour, font and size](#colour-font-and-size), and **Copy as text** |
| Padlock | Locks the note's place and size |
| Bin | Deletes the note. [You can get it back.](#undo) |

If you unplug a screen, the notes on it move to one that is left. When you plug it in again, they go back to where you put them. A note that you move in the meantime stays where you moved it.

## Items

<img src="images/note.jpg" alt="A note with the pointer over the third item, showing the dots on its left and a cross on its right. Two items have a date, and the late one is red." width="290">

- **Tick:** click the box.
- **Add:** press <kbd>Enter</kbd> at the end of an item, or click **Item**. **Text** adds a line without a tickbox.
- **Reorder:** drag the dots on the left of an item. The outline shows where it will land. Drop it on the strip along the top of the note to put it first.
- **Delete:** point at an item and click the cross on its right.
- **Join two items:** press <kbd>Backspace</kbd> at the start of the lower one.
- **Paste a list:** each line becomes its own item.

The up and down arrow keys move from one item to the next. In an item that is several lines long, they go through its lines first.

## Dates

<img src="images/dates.jpg" alt="A note with a small calendar open under one of its items. Two items have a date, and the late one is red." width="290">

Point at an item and click the small calendar at its end, or press <kbd>Ctrl</kbd> + <kbd>D</kbd> (<kbd>Cmd</kbd> + <kbd>D</kbd> on a Mac) while you type in it. Choose **Today**, **Tomorrow** or **Next week**, which is the coming Monday, or pick any other day. In the calendar, the arrow keys go from day to day, <kbd>Page Up</kbd> and <kbd>Page Down</kbd> change the month, and <kbd>Enter</kbd> chooses the day.

| The label says | It means |
|---|---|
| **Today**, **Tomorrow** | It is due then |
| **Fri 9 Jan** | It is due on that day. A day more than six months away also has its year. |
| **Yesterday** or **3 days late**, in red | The day has passed and the item isn't ticked |

Point at the label to see the full date. Click it to change the date, or to remove it with **Remove date**. A ticked item keeps its date, which is then never red.

Only items with a tickbox can have a date. There is no time of day, and nothing pops up when something is due. To see everything that has a date, on all your notes, open [Find or add](#find-or-add).

If you split an item in two with <kbd>Enter</kbd>, the date stays with the first part. If you join two items that both have a date, the upper one's date stays.

**If you go back to version 1.0.0,** it doesn't know about dates, and removes them all when it next saves your notes. Copy `notes.json` first, as described in [Your notes file](#your-notes-file).

## Find or add

One small window looks through all your notes and adds items to them, without going to your desktop first. Open it in one of these ways:

- Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>N</kbd> in any app (<kbd>Cmd</kbd> + <kbd>Option</kbd> + <kbd>N</kbd> on a Mac).
- Press <kbd>Ctrl</kbd> + <kbd>F</kbd> on a note (<kbd>Cmd</kbd> + <kbd>F</kbd> on a Mac).
- Choose **Find or add** from the Stickybase icon's menu.
- Click the magnifying glass at the top of the window with Help and Settings.

<img src="images/find.png" alt="The Find or add window. A search for the word print shows items from three notes, grouped under the title and colour of each note." width="460">

**To add an item,** type it in the first box and press <kbd>Enter</kbd>. The list next to it shows which note it goes to. It starts with the note you added to last time, and its last choice makes a new note. The box is then empty again for the next item.

**To see what is due,** leave the second box empty. Every unticked item with a date is there, from all your notes, under **Late**, **Today**, **Tomorrow** and **Later**. What you tick stays in the list until you close the window, so you can untick it if that was a mistake.

<img src="images/due.png" alt="Find or add with nothing typed. Items with a date are listed under Late, Today and Later, each with the name of its note." width="460">

**To find something,** type in the second box. Capitals and accents don't matter, so `cafe` also finds "Café". If you type several words, you see the items that have all of them.

- Tick or untick an item right there. The note changes too, and you can undo it on that note.
- Click the text of an item, or **Show note**, to go to it. Your apps move out of the way, and the note has an outline for a moment. If it was a [small label](#small-labels), it opens. On Windows, <kbd>Win</kbd> + <kbd>D</kbd> brings your apps back.

Press <kbd>Esc</kbd> to close the window.

### Changing the keys

Open **Settings**, click **Change the keys** under **Find or add**, and press the ones you want. **Turn off** gives the keys back to your other apps.

Another app may already use the same keys. Stickybase then says so, and you can choose others.

On some keyboards, such as Polish, <kbd>Ctrl</kbd> + <kbd>Alt</kbd> with a letter types a letter like ń. Stickybase doesn't take those keys, so that you can still write it. Settings then tells you to choose others.

## Small labels

Click the two arrows that point at each other at the top of a note, or press <kbd>Ctrl</kbd> + <kbd>M</kbd> (<kbd>Cmd</kbd> + <kbd>M</kbd> on a Mac). The note becomes a small label in the same place, which shows:

<img src="images/labels.jpg" alt="Three small labels on a desktop: Saturday, Lisbon and This week. Each has a number, and two have a red dot." width="290">

- its title, or its first line if it has no title
- how many items are left to tick, or a tick when all of them are done
- a red dot when an item is late

**To open it again,** click the label or press the same keys. If the label is close to the edge of the screen, the note opens inward so that you see all of it. When you shrink it again, the label goes back to its old spot.

**To move a label,** drag it. The note then opens where the label is. A label of a locked note stays where it is.

Labels stay behind your apps like other notes, and are still labels after a restart. [Find or add](#find-or-add) searches them too, and can add items to them. A label uses as much memory as an open note.

**To tidy up,** choose **Line up labels** from the Stickybase icon's menu. The labels go in a column on the right side of the screen they are on, in the order they had from top to bottom. Locked ones don't move.

## Notes on your iPhone

<img src="images/phone.jpg" alt="The iPhone widget in its large size, twice: once with items and Done buttons, once with the rows for mixing a colour. Below them is the Lock Screen widget." width="600">

A widget on your iPhone can show the notes you pick. You can tick, add and delete items there. It is a widget in the Claude app, and it gets your notes through Google Drive. You need an iPhone with iOS 26.4 or later, a paid Claude plan, and a Google account.

### Setting it up

**On your computer**

1. Install [Google Drive for desktop](https://support.google.com/drive/answer/10838124) and sign in. Use the Google account that you will connect to Claude in step 5.
2. Open the Google Drive folder on your computer, go to **My Drive**, and make a folder in it. Call it **Stickybase**, for example.
3. In Stickybase, open **Settings** and find **Phone**. Tick **Show notes on my phone**, click **Choose a folder** and pick the folder you just made.
4. Tick the notes you want on your phone. A moment later it says when they were last copied.

   <img src="images/phone-settings.png" alt="The Phone part of Settings. It is on, with a folder in My Drive and the time of the last copy. Saturday and Lisbon are ticked, and This week is not." width="420">

**In Claude**

5. In Claude's settings, open **Connectors** and connect **Google Drive**.
6. Download the two files of the widget, [widget.js](../stickybase-widget/widget.js) and [widget.json](../stickybase-widget/widget.json). On each page, the download button is at the top right of the file.
7. Start a new chat, attach both files and send this:

   ```text
   Make this iPhone widget for me, exactly as it is in these two files. It uses my Google Drive connector.
   ```

So far only the maker of Stickybase has set up the widget, so step 7 may go a little differently for you. If it doesn't work, [report a problem](https://github.com/aymarri/stickybase/issues/new/choose).

**On your iPhone**

8. Open the same chat in the Claude app and tap the widget's card. If it asks to use Google Drive, tap **Allow**.
9. Hold an empty spot on your Home Screen, tap **Edit**, then **Add Widget**, and choose **Claude**. Add **Widgets** in the size you want.
10. Hold the new widget, tap **Edit Widget** and choose the Stickybase one.

### Using the widget

| To do this | Do this |
|---|---|
| Tick an item | Tap **Done** next to it. If the button then says **Tap again**, tap it once more. |
| Add an item | Tap **+**, type it with the keys on the widget and tap **Add**. The keyboard stays open for the next one. Tap the cross to close it. |
| Delete an item | Tap the bin. Each button then says **Delete**. Tap one, and tap it again when it says **Sure?** Tap the cross when you are done. |
| See more items | Tap the arrows above the items |
| Go to your next note | Tap the title |
| Always show the same note | Hold the widget, tap **Edit Widget** and type the note's title under **Title** |
| Get the newest version now | Tap the round arrow |
| Change the colour | Tap the palette, then a colour. The whole note changes at once, so you can try a few. |
| Mix your own colour | In the large size, tap the palette and then **Custom** |

A colour you choose there is only for that note on your phone. **Same as laptop** goes back to the note's own colour. The small size has no room for the palette and the round arrow.

### Adding and deleting

The **+** and the bin are only in the large and extra large sizes. They also need Stickybase 1.4.5 or later on your computer. If you just updated, tap the round arrow once the new copy has reached Google Drive.

**The keyboard** is part of the widget, because an iPhone doesn't open its own keyboard there. It has the letters in ABC order, and **123** for numbers and marks. Each tap takes a moment, so it works best for short items like "milk". An item can have up to 60 characters. The first letter becomes a capital by itself.

**A new item** goes to the bottom of the list, above the finished ones if that note moves those down. On the phone it says **Sent** until your computer has it.

**A deleted item** can be brought back on the computer for 10 seconds with **Undo**, or later with <kbd>Ctrl</kbd> + <kbd>Z</kbd> as long as Stickybase stays open. If you changed its text on the computer in the meantime, it isn't deleted and comes back on the phone.

You can keep typing in the note on the computer while a change comes in. If the note is full, a new item waits until there is room.

### On the Lock Screen

Hold the Lock Screen, tap **Customize**, then **Lock Screen**, and tap the row of widgets. Add the wide **Widgets** one from Claude and close that list with its cross. Then tap the new widget, choose Stickybase and tap **Done**.

It shows the title, how many items are left, and the next one or two. A tap on it looks for changes. To tick something, use the Home Screen.

Anyone who picks up your phone can read what is on the Lock Screen. You can turn that off in the iPhone's own settings, under **Face ID & Passcode**, **Lock Screen Widgets**.

### How long it takes

A change on the phone usually reaches your computer within a minute or so, if Stickybase and Google Drive are running there. If they aren't, it waits in the folder.

From the computer to the phone, the widget looks by itself every 15 to 60 minutes. iOS decides when, to save battery. The round arrow is quicker, once Google Drive has the new copy. Open the Claude app at least once a week, because after seven days without it the widget gets nothing new.

### What is in the folder

`stickybase-notes.txt` is the copy of the notes you picked, and everything you tick, add or delete on the phone is a small file that Stickybase removes when it has done it. Don't rename them. If your notes are too long for one copy, Settings says how many items did not fit.

If the folder is in Google Drive, Google gets the copy and can keep older versions of it for a while.

**To stop,** untick **Show notes on my phone** in Settings and click **Remove the copy**.

## Undo

Press <kbd>Ctrl</kbd> + <kbd>Z</kbd> (<kbd>Cmd</kbd> + <kbd>Z</kbd> on a Mac), or click the curved arrow at the top of the note, which appears after your first change. It takes back your last change to the text or the list: typing, ticking, setting a date, deleting, joining, reordering, pasting or hiding a heading. <kbd>Ctrl</kbd> + <kbd>Y</kbd>, or the arrow next to it, does the change again.

After you delete an item, a message with an **Undo** button also appears at the bottom of the note for 10 seconds.

After you delete a whole note with the bin, **Undo** is there for 5 seconds, or until you click the cross. Then the note closes, and the [Stickybase icon](#the-stickybase-icon) can still bring it back.

Each note remembers its last 50 changes until you quit Stickybase. Undo doesn't change a note's colour, font, size or place.

## Finished items

Once something is ticked, two buttons appear below your items:

- **Clear finished** removes everything that is ticked.
- **Untick all** makes the list ready to use again, for example for shopping or packing.

Both can be undone.

Finished items can also move to the bottom by themselves. Click the palette and tick **Move finished items to the bottom**. An item moves a moment after you tick it, and goes back above the finished ones when you untick it. The choice is for that note and for notes you make from it with the plus button. For notes you make from the Stickybase icon, turn it on in [Settings](#settings).

## Links

When an item has a web address in it, a small arrow appears at its end. Point at the arrow to see the full address, and click it to open the page in your browser. If an item has several addresses, hold <kbd>Ctrl</kbd> (<kbd>Cmd</kbd> on a Mac) and click the one you want.

This works for addresses that start with `http://`, `https://` or `www.`. For your safety, Stickybase doesn't open an address with a name and an @ in front of the website, such as `https://bank.example@other.example`, because it leads somewhere else than it seems to.

## Copying a note

Click the palette and then **Copy as text**, or press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> anywhere in the note (<kbd>Cmd</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> on a Mac). Then paste it into an email, a document or any other app:

```text
Today
Saturday errands

[x] Buy milk
[ ] Return library books (due Fri 9 Jan 2026)
Library shuts at 7
```

A title or subheading that is hidden is left out, and so are empty items. <kbd>Ctrl</kbd> + <kbd>C</kbd> still copies only the text you have selected.

## Hiding the title and subheading

Point at the title or the subheading and click the crossed-out eye at the end of the line. Your items move up. With both hidden, the first item is at the very top of the note, where the title was, and you can drag any item there. This works on a locked note too.

To bring one back, click **+ Title** or **+ Subheading** below your items. It returns above them, and your items stay in the same order. What you typed in it is kept while it is hidden.

The same choice is at the top of the panel that opens when you click the palette.

## Colour, font and size

<img src="images/style.jpg" alt="The choices for headings, colour, font, size and opacity at the bottom of a note" width="290">

Click the palette. The last square, with the rainbow edge, lets you pick any colour. The text switches between dark and light so that you can read it. The font list has four fonts that come with Stickybase and every font on your computer. If you move your notes to a computer without that font, a similar one is used.

**Size** makes the text smaller or bigger. 100% is the normal size.

**Opacity** lets your wallpaper show through the note. Move it to the left to fade the background. The text stays as it is, and grey text gets darker so that you can still read it. At 0% only the text is left. How low you can go and still read it depends on your wallpaper. The choices themselves stay solid, so you can always move the slider back. A label has the same setting as its note.

At the bottom of the panel, **All settings** opens the [Settings](#settings) page.

Each note has its own look. A new note made from the plus button starts with the look of the note you clicked it on, including hidden headings. One made from the Stickybase icon has the look you chose in [Settings](#settings).

## The Stickybase icon

The icon is next to the clock on Windows and in the menu bar on a Mac. Click it for this menu:

| Choice | What it does |
|---|---|
| New note | Makes a blank note |
| Find or add | See [Find or add](#find-or-add) |
| Hide notes, Show notes | Hides or shows all of them |
| Line up labels | Puts your [small labels](#small-labels) in a column |
| Bring back deleted note | Returns the last note you deleted. It works for your last 10 deleted notes, for 30 days. |
| Start at login | Ticked when Stickybase opens by itself after you log in |
| Settings | See [Settings](#settings) |
| Help | Answers to common questions |
| About Stickybase | The version you have, who made it, and links |
| Check for updates | Asks GitHub if there is a newer version. See [Updating](#updating). |
| Quit Stickybase | Closes the app. Your notes are there when you open it again. |

Windows hides new icons. Click the small **^** arrow next to the clock, then drag the yellow note onto the taskbar.

## Settings

Choose **Settings** from the Stickybase icon's menu, or click the palette on a note and then **All settings**.

<img src="images/settings.png" alt="The Settings page, with Start at login, the keys for Find or add, the look of new notes and the notes for the phone" width="520">

- **Start at login:** the same choice as in the menu.
- **Find or add:** the keys that open it from any app. See [Changing the keys](#changing-the-keys).
- **New notes:** the colour, font, size and **Opacity** for notes you make from the Stickybase icon, and whether finished items move to the bottom.
- **Phone:** the notes that you want on your phone, and the folder for them. See [Notes on your iPhone](#notes-on-your-iphone).
- **Back up your notes:** opens the folder with your notes file, so that you can copy it.
- **Copies of your notes:** the days you can go back to.
- **Deleted notes:** removes deleted notes and old copies from your computer for good. The notes on your desktop stay.

## Going back to an earlier day

On each day that you change something, Stickybase first keeps a copy of your notes as they were. It keeps the last seven of these copies.

1. Open **Settings** and look under **Copies of your notes**.
2. Find the day and click **Use these notes**.
3. Click **Replace my notes**.

All your notes change back to that copy, including their places and colours. The notes you had until then are kept as a copy too, marked **Before you went back**, so you can change your mind.

## Updating

**On Windows:**

1. Click the Stickybase icon and choose **Check for updates**.
2. If there is a new version, you see its number and what changed. If you skipped a few versions, it lists the changes of each one. Click **Update and restart**.
3. Stickybase downloads it, saves your notes, closes, and opens again with the new version.

Your notes, their places and your choice for **Start at login** stay as they are. Stickybase checks that the download really came from its maker, and refuses it if it didn't. It looks for updates only when you ask.

Version 0.1.0 doesn't have this menu item. Quit it, then [download](../README.md#download) and install the new version once, over the old one.

**On a Mac,** quit Stickybase, download the new version and drag it into Applications.

## Keyboard

On a Mac, use <kbd>Cmd</kbd> for a new note, for undo, for dates, for copying a note, for shrinking a note and for Find or add, <kbd>Cmd</kbd> + <kbd>Shift</kbd> + <kbd>Z</kbd> for redo, and <kbd>Option</kbd> in place of <kbd>Alt</kbd>.

| To do this | Press |
|---|---|
| New note | <kbd>Ctrl</kbd> + <kbd>N</kbd> |
| Find or add, in any app | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>N</kbd> |
| Find or add, on a note | <kbd>Ctrl</kbd> + <kbd>F</kbd> |
| Shrink a note, or open it again | <kbd>Ctrl</kbd> + <kbd>M</kbd> |
| Go to the next note | <kbd>Ctrl</kbd> + <kbd>Tab</kbd> |
| Open Help | <kbd>F1</kbd> |
| Undo | <kbd>Ctrl</kbd> + <kbd>Z</kbd> |
| Redo | <kbd>Ctrl</kbd> + <kbd>Y</kbd> |
| Add an item | <kbd>Enter</kbd> |
| Set the date of an item | <kbd>Ctrl</kbd> + <kbd>D</kbd> |
| Copy the whole note as text | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> |
| Go to the item above or below | <kbd>↑</kbd> or <kbd>↓</kbd> |
| New line inside an item | <kbd>Shift</kbd> + <kbd>Enter</kbd> |
| Move an item up or down | <kbd>Alt</kbd> + <kbd>↑</kbd> or <kbd>↓</kbd> |
| Join an item to the one above | <kbd>Backspace</kbd> at its start |
| Remove an empty item | <kbd>Backspace</kbd> |
| Hide the title or subheading | From its text, <kbd>Tab</kbd> to the crossed-out eye, then <kbd>Space</kbd> |
| Tick an item | <kbd>Shift</kbd> + <kbd>Tab</kbd> to its box, then <kbd>Space</kbd> |
| Move the note | <kbd>Shift</kbd> + <kbd>Tab</kbd> until the top strip is outlined, then arrow keys |
| Resize the note | With the top strip outlined, <kbd>Shift</kbd> + arrow keys |

Notes don't appear in Alt+Tab. To reach one without a mouse, open Stickybase again from the Start menu or Applications. It doesn't start a second copy. It moves the keyboard to your first note.

## Your notes file

Open **Settings** and click **Open the notes folder** under **Back up your notes**. The folder is:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.aymarri.stickybase` |
| macOS | `~/Library/Application Support/io.github.aymarri.stickybase` |

`notes.json` holds your notes, and the deleted ones that can still be brought back. `notes.backup.json` is the save before it, and Stickybase uses it if the first file is damaged. The `backups` folder holds the [daily copies](#going-back-to-an-earlier-day).

The files are not encrypted, so anyone who can use your computer account can read them.

**To make your own backup,** quit Stickybase and copy `notes.json` somewhere safe.

**To move to another computer:**

1. Install Stickybase there, open it once, then quit it.
2. Copy your `notes.json` into the folder above on that computer, replacing the one there.
3. Open Stickybase.

## Questions and problems

**Help** in the icon's menu has short answers to the most common questions. The longer ones are here.

### Notes that are gone

**I deleted a note by mistake.** Click the Stickybase icon and choose **Bring back deleted note**. Each click returns one note, starting with the one you deleted last. Stickybase keeps the last 10 for 30 days. A note that was blank when you deleted it isn't kept.

If the note is older than that, [go back to an earlier day](#going-back-to-an-earlier-day) on which it was still there. This replaces all your notes. To keep today's notes and get only that one back:

1. Go back to the earlier day, and use **Copy as text** on the note you want.
2. Open **Settings** again and go back to the copy marked **Before you went back**.
3. Make a new note and paste the text.

**I can't find a note.** Open [Find or add](#find-or-add), type a word that is on it, and click **Show note**. If nothing is found, the note was probably deleted. If you see no notes on the desktop at all, click the Stickybase icon and choose **Show notes**.

### Messages on a note

**"Your changes could not be saved. Trying again."** Your disk may be full, or another program has the notes file open. Leave Stickybase running. It tries again every few seconds, and the message goes away when it works.

**"Your notes file was damaged."** Stickybase opened the save before it, or the newest daily copy if that was damaged too. The newest changes may be missing. The damaged file stays in the [notes folder](#your-notes-file) with a name that starts with `damaged`.

**"Your notes file could not be opened."** Another program has the file open, such as a backup program. Quit Stickybase from its icon, wait a moment and start it again. Nothing in the file has been changed.

**"These notes were saved by a newer version of Stickybase."** [Download](../README.md#download) the newest version and install it over this one.

### Settings and updates

**Stickybase doesn't start when I log in, or I don't want it to.** Click its icon and tick or untick **Start at login**. Ticking it also turns it on in the Startup list in Windows' own settings, and turning it off there unticks it here. Windows can take up to a minute after you log in before it starts apps.

**The keys for Find or add don't work.** Another app probably uses them. See [Changing the keys](#changing-the-keys).

**Going back to an earlier day didn't work.** Another program probably had the notes file open. Your notes are as they were, so wait a moment and try again.

**Check for updates can't reach GitHub.** Check that you are online and try again. A company or school network may block it. You can still download the new version in your browser and install it over the old one.

**Can I go back to an older version?** Yes, from the [releases page](https://github.com/aymarri/stickybase/releases). Quit Stickybase, copy `notes.json` first, and install the older version over this one. Version 1.0.0 removes your [dates](#dates). Versions before 1.3.1 don't know about [small labels](#small-labels) and **Opacity**, so they open every note at full size and fully solid.

### Windows

**Why does Windows warn me about the installer?** Windows doesn't know Stickybase yet. The README explains [what the warning means](../README.md#why-is-there-a-warning) and how to get past it.

**Why does Task Manager show so much memory?** Windows draws the notes with WebView2, the engine of the Edge browser, and nearly all of the memory is for that. Stickybase itself needs 3 to 5 MB. The README has the [measurements](../README.md#what-has-been-tested).

**How do I remove Stickybase?** The steps are in the [README](../README.md#updating-and-removing). Your notes stay on the computer unless you tick **Delete the application data**.

### Reporting a problem

**A note is in front of an app, or vanishes with the desktop.** That should never happen. While you can see the problem, choose **Help** from the icon and click **Make a report**. Then [tell us on GitHub](https://github.com/aymarri/stickybase/issues/new/choose) and add the report. It lists the kinds of windows that are open and the programs they belong to, so read it before you post it. It does not include window titles or anything from your notes.

**Something else is wrong.** [Tell us on GitHub](https://github.com/aymarri/stickybase/issues/new/choose) what you did, what happened, and which version you have. The version is in **About Stickybase** in the icon's menu.
