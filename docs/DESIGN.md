# Stickybase: design and build plan

Date: 31 December 2026. This describes version 1.4.5. Windows 10 and Windows 11 have been tried on real computers. macOS is beta because nobody has tried it on a real Mac yet.

## Purpose

A to-do note you can glance at on your desktop. It is there after you log in, and your apps open on top of it.

Stickybase has failed, even if everything else works, if a note covers an app, disappears from the desktop, has to be opened by hand, or loses what you wrote.

## Scope

### What it does

| Area | Behaviour |
|---|---|
| Notes | Any number. Each has its own position, size and style. |
| Content | Title, subheading, plain text lines and tickbox items. Items can be added, edited, ticked, deleted and dragged into a new order. The title and subheading can each be hidden, which keeps their text and moves the items up. With both hidden, an item can be dragged to the very top. |
| Find or add | One window that looks through all notes and adds an item to one of them. It opens from the icon's menu, with Ctrl+F on a note, from a button in the window with Help, and with keys that work in any app. Those keys can be changed or turned off. |
| Dates | An item with a tickbox can have a day. A label on the item says Today, Tomorrow or the date, and turns red when the day has passed. |
| What is due | Find or add lists every unticked item with a date, from all notes, until someone types a word to find. |
| Copying | A whole note can be copied as plain text, to paste into another app. |
| Undo | Every change to a note's text and list can be undone and done again, with the keyboard or with two buttons in the bar. |
| Finished items | They can be removed or unticked all at once. A switch on each note moves them to the bottom by themselves. It is off unless someone turns it on. |
| Links | An item with a web address has a button that opens it in the browser. |
| Moving and resizing | Drag the top of the note to move it, or an edge or corner to resize it. A lock prevents accidental changes to position and size. Ticking still works when locked. |
| Labels | A note can shrink to a small label that shows its name, how many items are left and whether one is late. A click opens it and dragging moves it. **Line up labels** puts all of them in a column. |
| Phone | A copy of the notes someone picks goes in a folder they choose, and what arrives in that folder is done on the notes: an item ticked, added or deleted. With Google Drive in between, a widget in the Claude app on an iPhone shows those notes. Off unless someone turns it on. |
| Opacity | A slider from 100% down to 0% fades the background of a note, so that the wallpaper shows through. The text never fades. Notes start at 100%, which is fully solid. |
| Colour | Presets plus a custom colour picker. Text switches between dark and light so it stays readable. |
| Fonts | A few bundled fonts, any font installed on the computer, and adjustable text size, shown as a percentage of the normal size. |
| Startup | Starts at login. This can be turned off. |
| Tray or menu bar icon | New note, find or add, show or hide notes, line up labels, bring back a deleted note, start at login, settings, help, about, check for updates, quit. |
| Settings | A page next to Help and About: start at login, the keys for Find or add, the look of new notes, the notes for a phone, a button that opens the notes folder, going back to an earlier day, and removing deleted notes and old copies for good. It opens from the icon's menu and from **All settings** in a note's own choices. |
| Help and About | An ordinary window with common questions, keyboard shortcuts, the version, updates and the licences. |
| Updates | Only when someone clicks **Check for updates**. On Windows the app then downloads and installs the new version. On a Mac it opens the releases page. |
| Keyboard | Everything can be done without a mouse, including moving and resizing. |
| Taskbar or Dock | No entry. |
| Deleting | A deleted note can be undone in its place for 5 seconds, or until someone clicks its cross, and brought back from the icon's menu for 30 days. |
| Saving | Automatic, on the computer only, with daily copies. |

### Not planned for now

Pop-up reminders, a time of day, recurring tasks, sync between computers, changing the text of an item or making a note on a phone, an Android widget, accounts, images, Markdown and Linux. The app also never checks for updates by itself.

### First run

One blank note appears near the top right of the main screen, with the cursor in the title. At its bottom it says which keys open Find or add, until someone closes that or starts the app again. No other note ever says so, and this one doesn't when another program already uses the keys. On a note less than 230 px high the message stays away, because it would cover what someone writes.

## Approaches considered

| Approach | For | Against |
|---|---|---|
| **Tauri 2 (chosen)** | One interface for Windows and macOS. Colours, fonts and layout are easy to style. Uses the system's web view, so it does not ship a browser. | The desktop behaviour needs separate code for each system. |
| Native apps (WPF and SwiftUI) | Lightest and closest to each system | Two separate apps to write and maintain |
| Electron | Familiar tools | Ships a full browser, which is heavy for an app that is always running |

## Languages

| Language | Used for |
|---|---|
| Rust | Windows, desktop placement, saving, tray icon, startup |
| TypeScript | What happens inside a note: editing, ticking, reordering, style settings |
| HTML and CSS | Layout, colours and fonts |

The macOS desktop code is also written in Rust, calling Apple's AppKit, so no Swift is needed. The interface uses plain TypeScript without a framework, because a note is a small screen.

## Structure

| Part | Job |
|---|---|
| `src/` | The note interface, the window with Help, Settings and About, and Find or add |
| `src-tauri/src/notes` | Note data and the rules for changing it |
| `src-tauri/src/state` | The notes in memory, and saving them shortly after each change |
| `src-tauri/src/commands` | The only functions a note's window can call |
| `src-tauri/src/storage` | Loading, saving, backups and daily copies |
| `src-tauri/src/desktop/windows` | Keeping notes on the Windows desktop |
| `src-tauri/src/desktop/macos` | Keeping notes on the macOS desktop |
| `src-tauri/src/placement` | Finding a visible position for a note, and its own screen again |
| `src-tauri/src/windows` | Opening, showing and hiding note windows |
| `src-tauri/src/settings` | What the Settings page can do |
| `src-tauri/src/find` | Find or add, and handing its changes to the notes |
| `src-tauri/src/phone` | The copy for a phone, and what the phone asks for |
| `stickybase-widget` | The iPhone widget. It runs inside the Claude app and is not part of Stickybase itself. |
| `src-tauri/src/shortcut` | The keys that open it from any app |
| `src-tauri/src/info` | Opening Help and About, and the few web pages and files they link to |
| `src-tauri/src/update` | Looking for a new version and installing it |
| `src-tauri/src/tray` | Tray and menu bar icon |
| `src-tauri/src/startup` | Starting at login |
| `scripts/desktop-check.ps1` | The desktop checks that run on GitHub's Windows machines |
| `scripts/update-check.ps1` | Installs an older version there and updates it |
| `scripts/label-check.ps1` | The same for notes that are shrunk to a label |
| `scripts/see-through-check.ps1` | The same for notes that are not solid, and for the tip on the first note |
| `scripts/desktop-tools.ps1` | What all of those share |
| `scripts/changes.sh` | Collects what changed in every version, for `latest.json` |
| `scripts/release-files.sh` | Signs a release for the updater and writes `latest.json` |
| `scripts/screenshots.cjs` | Makes the pictures in `docs/images` |
| `scripts/licences.sh` | Lists the licences that the app shows |

The rest of the app asks `desktop` to place a note and does not know how each system does it. Each note is its own window. Only one copy of the app can run at a time. Starting it again gives the first note the keyboard, except when the system does that at login. Windows can do so up to a minute after someone logs in, when they may already be typing in another app.

## Staying on the desktop

Notes sit above the desktop icons, so tickboxes can be clicked, and below every app window.

### Windows

Sending a window to the bottom is not enough. On recent Windows 11 versions, Show Desktop (Win+D) raises the desktop [above ordinary windows](https://github.com/OyangDer/still-today/pull/1), which hides the note.

Stickybase keeps every note directly above the window that holds the desktop icons, wherever that window is:

- Normally the desktop is at the very bottom, so the note is below every app.
- During Show Desktop the desktop moves up. The note moves up with it and stays just above it.
- An app opened at that point goes above both.

On Windows build 26100, the raised desktop turned out to be an ordinary window. That means the note never has to be "always on top", even briefly, so it has no way to get stuck in front of an app.

The app checks the order when another window comes to the front or is minimised, several times a second for a moment after that, and once a second otherwise. It needs both signs, because Windows doesn't report a new front window when the desktop was already in front.

Windows 10 handles Show Desktop differently. There, the app has been tried on a real computer, but GitHub has no Windows 10 machine to check every change on. If a later Windows version breaks it, the fallback is to make the note a child of the window that holds the desktop icons. [desktop-todo-widget](https://github.com/alanfloyd-dev/desktop-todo-widget/blob/HEAD/docs/desktop-mode.md) documents that method. It relies on undocumented parts of Windows, and must recover when Explorer restarts.

Windows tells ordinary windows when the display scale changes, but tells a note only when it moves, and does not resize a window that a program is moving. So once a second the app compares each note's scale with its screen's, and resizes the note itself.

### macOS

The note's window level is set just above the desktop icons, and it is marked as stationary so Mission Control leaves it in place. This still has to be proven on a real Mac, including typing in a note and clicking the wallpaper to show the desktop.

## Saving

Notes are stored in one JSON file in the app's data folder. It carries a version number so later releases can upgrade it. A save writes a new file and then swaps it in, and the previous good copy is kept as a backup. If the main file cannot be read, the app loads the backup and tells the user.

Before the first change of each day, the app copies the notes file to `backups/notes-<date>.json` and keeps the newest seven. They are counted, not dated, so someone who comes back after a month still has seven. If both main files are damaged, the app opens the newest copy that it can read.

Going back to a copy replaces every note. The notes from before that moment are first saved as `backups/before-<date and time>.json`, and the newest five of those are kept, so going back can be undone. Each note window has a number for the version it is showing. A window that is still sending typing from before the change has an old number, and the app ignores it.

Windows refuses to swap a file that another program has open. An ordinary save then tries again every 3 seconds. Going back to a copy can't wait that long, so it tries its saves again for about a second before it gives up and changes nothing.

The last 10 deleted notes stay in the notes file for 30 days. A note that was blank when it was deleted is not kept.

## Undo

Each note remembers its last 50 changes in memory. A change holds the text and list from before and after it, so one method covers typing, ticking, dragging, pasting and clearing. Typing in one place counts as one change until there is a pause of a second. The browser's own undo only knows about typing in one box, so it is switched off.

Colour, font, size and position are not part of undo, because they can be set back directly.

## Dates

A date is a day with no time and no time zone, saved as `2027-01-09`. Someone who flies to another country still sees the same day. The label is worked out from the computer's own clock. Each note looks once a minute, and when it gets the keyboard or is shown again, whether the day has changed. That covers midnight, a computer that wakes up the next morning and a changed time zone. A new day only changes the labels, so nothing is saved.

The calendar is drawn inside the note. The browser has a date picker of its own, and it was tried first on GitHub's Windows machines. It opens a separate window that lay on top of another app, and near the bottom of the screen half of it was cut off. A note must never cover an app, so that ruled it out. A calendar inside the note can't do either, and will be the same on a Mac.

The label sits beside the text when both fit on one line, and below the text otherwise. Always putting it beside the text would squeeze a longer item into a narrow column.

Items stay in the order someone gave them. A date never moves an item, and the app doesn't look for dates in what is typed, because a wrong guess is worse than one click.

**There are no pop-up reminders.** They need a time of day, a way to put them off, and a decision about what happens when the computer was asleep. They would also interrupt, which the rest of the app never does. If people ask for them, the next step to discuss is one message a day that says what is due, off unless someone turns it on.

The version number of the notes file stayed the same, so 1.0.0 can still open it. It doesn't know about dates and removes them when it saves. A date that can't be read, for example after editing the file by hand, is ignored and the item is kept.

## Find or add

A note's own window is the only place that changes its text. If two windows could write the same note, the one that saves last would undo the other. So Find or add gives a tick or a new item to the app, which passes it to the note's window. That window makes the change as a step of its own undo, saves, and reports back. If no answer comes within five seconds, the app withdraws the change and says that it didn't work, so it can't happen later by surprise.

An item is named by its place and its text. If it has moved, the nearest item with the same text is used. If its text has changed, nothing happens and the window says so.

The list of what is due shows items that aren't ticked, with the oldest date first. One that is ticked there stays until the window closes, so a wrong click can be put right.

Going to a note uses the same Windows function as Win+D, and then gives the note the keyboard. The note never comes in front of an app. The desktop takes the keyboard for itself a moment after it is shown, so the app checks until the note has kept it for a quarter of a second.

Loading the window's page takes up to half a second, and letters typed in that time are lost. So closing the window only hides it at first, and it opens again at once. The hidden page needs about 25 MB, so after 5 minutes without use the window really closes. The next opening then loads the page again. Someone who never opens it pays nothing.

On Windows, Ctrl+Alt is the same as the AltGr key, which types letters on many keyboards. Ctrl+Alt+N would stop people from writing ń on a Polish keyboard. The app looks at every keyboard layout that is installed, doesn't take keys that type a letter, and says so in Settings.

## Labels

A shrunk note keeps its window. Only its size changes, to 200 by 36, and the page shows the label in place of the note. The note's own size stays in the file, so opening it brings back the same size to the pixel. Closing the window and making a new one would save memory, but opening would then take up to half a second.

The file has the place of the label and the place of the note. As long as nobody moves either, each goes back to exactly where it was, also when the note had to open inward at the edge of a screen. Moving the label makes the note open there, and moving the open note makes its label go there.

Tauri doesn't let a window be smaller than its smallest size, and changing that size hides a note. So the app answers Windows' question about the smallest size itself while a note is a label.

With a quick movement, the pointer has already left the label by the time Windows starts to drag it. So the app puts the label back under the pointer when the drag starts and at every step of it. Once in a while Windows also ends a drag while the button is still down, or stops moving the label. So the app itself looks every 15 ms where the pointer is, until the button is up.

**Line up labels** makes a column at the right side of each screen, for the labels on that screen. They keep their order from top to bottom, and a locked label stays where it is.

## Notes on a phone

Stickybase stays offline. It writes one file, `stickybase-notes.txt`, in a folder that someone chooses, and another program such as Google Drive for desktop carries it to the cloud. An app of our own for the phone would need an Apple developer account and a server for the notes, so the phone side is a widget in the Claude app, which reads the file through Claude's Google Drive connector.

- **The copy** has only the picked notes. It is written again a few seconds after the last change, and only when something in it is different. It has at most 100,000 bytes. When there is more, finished items are left out first, and Settings says how many items did not fit.
- **Marks are written as codes.** Google Drive hands a text file to Claude as Markdown and puts a backslash before some marks. In the copy every mark in a text is a code such as `\u0023`, which Drive leaves alone.
- **A tick, a new item and a deleted item** are each a new small file in the same folder. Stickybase looks for these every 3 seconds, makes the change in the note's own window, so that undo works, and removes the file. Anyone who can write in the folder can make such a file, so nothing in it is trusted: it can only change a note that was picked, and a new item is one line of at most 1,000 characters.
- **Nothing is added or deleted twice.** A tick can safely be done again, but a second "milk" would be wrong, and Google Drive can deliver a file twice. So every new or deleted item has its own number. Stickybase saves that number together with the note, in one write, and skips a file whose number it knows. The file goes only after that write, so a power cut can't lose the item either. It keeps the last 500 numbers, also after a restart.
- **When it can't be done.** While someone drags an item in the note, or is halfway through a character that takes several keys, the file waits. It also waits when a new item finds the note full. An item to delete must still have the same text. If it was changed on the computer, it stays.
- **The widget** shows a change at once and keeps showing it until a newer copy settles it. For a tick that is the tick itself. For a new or deleted item it is the number, which is why the copy lists the last 100. The buttons for adding and deleting are only there when the copy has that list, so an older Stickybase never gets files it doesn't know.
- **The keyboard** in the widget is made of buttons, because iOS doesn't open its own keyboard in a widget.
- **A colour** that someone picks in the widget stays there and is never written to the folder.

iOS decides when a widget may look for changes. The widget asks for every 15 minutes, and up to an hour is normal.

## See-through notes

Only the page's background fades. Fading the whole window would fade the text as well. A window has to be see-through for that, and only the notes that need it are: the app asks Windows for it when the slider leaves 100%, and takes it back when it returns. A solid note is the same window as before.

The slider, **Opacity**, goes from 100% to 0% in steps of 1%, and shows the number next to it. A note and its label share the setting. At 0% the text and the buttons are left, with a faint strip behind the buttons. The note can still be clicked everywhere. On a Mac the app has to ask for that, because clicks there normally go through the empty parts of a window.

There is no lower limit, because moving the slider back is easy: the panel it is in stays solid. Down to 75%, the ready-made colours keep a contrast of at least 4.5 to 1 on any wallpaper. To get there, grey text moves closer to the colour of the other text. Below that it depends on the wallpaper. Dark text is hard to see on a dark one, and light text on a light one.

## Several screens

For each note the app saves its home, which is the place where a person last put it, and the screen that was on. When that screen goes away, the note moves onto one that is left, and the saved home doesn't change. When the screen is back, the note goes home. The app waits until the screens have been quiet for a moment, because Windows reports several changes when one is plugged in.

Only a person can change the home, by dragging, resizing or using the arrow keys on the top strip. <kbd>Win</kbd> + <kbd>Shift</kbd> + an arrow key also counts. Windows does that move itself and doesn't tell the app who asked, so the app accepts the new place when the note's own screen is still there, no screen has changed, and the note has been still for three seconds.

## Memory

Nearly all of the memory is for WebView2. The app itself needs 3 to 5 MB on an ordinary Windows PC, and about 15 MB on the ARM test machines, where Windows has to translate it.

Windows has two numbers. Task Manager shows how much is in the computer's memory chips at that moment (private working set). The other is how much the programs have reserved (private bytes). A setting that lowers only the first frees nothing, so version 1.2.0 was measured with both.

These are middle values in MB, from GitHub's Windows 11 and Windows Server 2025 machines. Each machine ran the versions in turns.

| Situation | Task Manager, 1.1.0 | Task Manager, 1.2.0 | Reserved, 1.1.0 | Reserved, 1.2.0 |
|---|---|---|---|---|
| One note, after a minute | 64 | 64 | 109 | 110 |
| One note, 6 minutes after Find or add was closed | 40 | 36 | 136 | 112 |
| Three notes, after a minute | 102 | 103 | 171 | 174 |

There were 12 measurements of each, on 6 machines. Only the second row really differs: 21 to 32 MB less was reserved each time. Task Manager shows less of it, because Windows moves memory to disk by itself after a few minutes without use.

Three other ideas were tried and are not in the app:

| Idea | Task Manager | Reserved | Why not |
|---|---|---|---|
| Asking WebView2 to use less while a note rests (`MemoryUsageTargetLevel`) | 36 MB less with one note, 72 MB less with three | About 1 MB more | It frees nothing. The memory is only moved out of the chips |
| Pausing hidden notes (`TrySuspend`) | 71 MB less with three hidden notes | 5 MB less | The same, and a paused note can't answer Find or add |
| Letting notes share a browser process (`--renderer-process-limit=1`) | 14 MB less with three notes | 25 MB less | It does free memory. But if the shared process crashes, the notes in it go blank together. Measured 4 times on 2 machines |

The limit has to be set by the app. Setting it through the `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` variable had no effect.

## Privacy and security

The app goes online only when someone clicks **Check for updates** or **Update and restart**. It then fetches `latest.json` and the installer from this project's GitHub releases, and sends nothing about the person or their notes. This happens in Rust, so the pages themselves have no permission to go online. Help and About can open six fixed web addresses, in the browser and only when a button is clicked. A link in a note opens in the browser in the same way. The app accepts only `http` and `https` addresses, and refuses one with a user name in it, because that can make an address look like another website. Note text is always shown as text and never run as code.

Deleted text stays in the notes file and the daily copies for a while. **Remove deleted notes and old copies** in Settings deletes it. The files are not encrypted. Each kind of window can only call the functions it needs. They are listed in `src-tauri/capabilities`, and a test compares those lists with the code.

Notes for a phone are off until someone turns them on. Stickybase then writes the picked notes in the chosen folder, and doesn't send them anywhere itself. In a Google Drive folder, Google gets that copy, and Claude reads it for the widget.

The keys for Find or add are registered with the system. The app is told only when exactly those keys are pressed, and sees nothing else that is typed.

## Updates

The app uses Tauri's updater. An update is installed only when all of these are true:

- its version is higher than the one that is running
- its signature fits the public key inside the app
- the signature was made for that same version, so an old release can't be offered under a new number

`latest.json` has the changes of every version, and the app shows those newer than itself. Versions before 1.4.5 only know the changes of the newest one.

Before it installs, the app asks every note for its newest typing and saves. If saving fails, it doesn't install. On Windows the updater then closes the app, and the installer opens the new version.

Notes are in a different folder from the app, so the installer doesn't touch them. The app identifier must never change, because the folder is named after it.

[Releasing and signing](RELEASING.md) covers the update key and how to publish.

## Build steps

Stickybase was built in these steps, each ending with something that could be checked. All of them are done, except for three checks: a real Mac, several real monitors and screen readers.

### 1. Desktop test

A bare note with one tickbox, to prove the hard part. It had to pass on Windows 11, which means that the note:

- stays behind normal and maximised apps
- can be clicked and typed in without coming in front of apps
- stays visible after Win+D, and returns behind apps afterwards
- survives an Explorer restart
- returns after a reboot
- has no taskbar or Alt+Tab entry

The bare note was built together with steps 2 and 3, so the first test is of the full note.

### 2. Core

Note data, saving, backups, multiple notes, tray icon and startup setting.

### 3. Note editor

Text, tickboxes, reordering, colours, fonts, resizing, lock and undo for deleted notes.

### 4. macOS

Desktop placement, menu bar icon and startup at login.

### 5. Checks

Multiple monitors, display scaling, keyboard use, screen readers, and memory use when idle.

### 6. Release

Installers built by GitHub Actions, screenshots, a user guide and updates from inside the app.

## Building it yourself

You need [Node.js](https://nodejs.org/) 22, [Rust](https://rustup.rs/) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm ci
```

```bash
npm run tauri dev
```

Quit the installed Stickybase first. Only one copy runs at a time, and both use the same notes file, so back up your notes.

To build an installer:

```bash
npm run tauri build
```

Checks to run before every change:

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

**Don't run any of the `-check.ps1` scripts on your own PC.** They close programs, change settings and delete the notes. GitHub runs them before every release, and when someone starts them with **Run workflow** on the [Build page](https://github.com/aymarri/stickybase/actions/workflows/build.yml).

After adding or updating a library or font, check that its licence works with AGPL-3.0 and run `scripts/licences.sh`. After changing how a note looks, `scripts/screenshots.cjs` makes the pictures again.

On Windows, don't change a note window's settings through Tauri after it is open. Tauri believes the window is hidden and will hide it. Use the functions in `desktop` instead.

## Testing

Automated tests cover note data, saving, recovery from damaged files and the note interface. GitHub Actions builds and tests on Windows and macOS for every change.

The checks below take longer, so they run before every release and when someone starts them by hand. Start them for a change to windows, saving, updates or the keyboard.

GitHub Actions updates the app from version 0.1.0 by hand and from a test version by itself, using a server on the same machine and a key made for that run.

GitHub Actions also installs the app on Windows 11 and Windows Server 2025 machines, uses it with real clicks and key presses, and checks which window is in front after each step. Those machines have one screen and never reboot, so a person still has to try it on a real desktop:

| System | Tester |
|---|---|
| Windows 11 | Project owner |
| Windows 10 | Tested on a real computer |
| macOS | Needed |

### Results so far

Measured on 26 to 30 December 2026 on GitHub's Windows 11 (build 26200) and Windows Server 2025 (build 26100) machines, and on the project owner's Windows 11 laptop.

| Check | Result |
|---|---|
| Behind normal and maximised apps, and after Win+D | Passes on both machines and the laptop |
| Time to reappear after Win+D | 6 to 124 ms |
| The same when the desktop was already in front, after Explorer restarts | Under 200 ms in all of 72 tries on Windows 11. Before the app also watched for minimised windows, it took up to a second in 17 of 70 |
| 90 clicks on a note while the desktop is shown, on each machine | Nothing ever covered the note |
| Explorer restart | Passes on both machines |
| Computer restart | Passes on the laptop |
| Screen made smaller, so that the note is outside it | The note moves back into view |
| Screen made large again, also after a restart in between | Passes on both machines. The note goes back to exactly where it was |
| Undo and redo, arrow keys, joining items, finished items, links | Passes on both machines, with a real mouse and keyboard |
| Bringing back a deleted note after quitting | Passes on both machines, with the same text, look and place |
| Going back to a daily copy, and undoing that | Passes on both machines, while the note stays open |
| Keyboard only: reach a note, move, resize, add, switch, open Help | Passes on both machines |
| Memory, app and web view together, as Task Manager shows it | About 60 MB with one note and 100 MB with three. It differed from 40 to 84 MB and from 72 to 122 MB. See [Memory](#memory) |
| Find or add over another app, with typing straight after the keys | Works in all of 206 tries on Windows Server 2025 |
| Going to a note, from another app or with the desktop shown | Works in all of 51 tries on both machines. The note can be seen within 0.13 s and has the keyboard within 0.16 s |
| Searching 10,000 items, in Chromium | 9 to 63 ms for each letter |
| Find or add, after 5 minutes without use | It closes for good on both machines, and the keys open it again in about 0.4 s |
| The cross that closes a deleted note, and Undo after 5 seconds | Passes on both machines. The icon's menu still brings the note back |
| Setting, changing, removing and undoing a date, with the mouse and with only the keyboard | Passes on both machines. The date is there after a restart and after going back to a copy |
| The day changes while nobody touches the note, by moving the computer to a time zone 26 hours further on | The label turned red after 2 to 24 s, and nothing was saved |
| Typing a web address 30 times on each machine | Every letter arrived each time |
| The browser's own date picker, tried before the calendar was drawn in the note | Its window lay on top of Notepad, and its lower half was cut off near the bottom of the screen |
| Copying a note and pasting it in Notepad | Every line arrives on both machines, also é, 日本 and an emoji |
| **All settings** when Settings is closed, already open, or minimised | It opens in front with the keyboard in it, on both machines |
| Dragging and resizing a note 70 times each | Always works, except for 3 times when a terminal of the build machine came in front during the drag. Windows then ends any drag |
| Memory, the app alone on the laptop | 3 to 4.5 MB with one note, 5 MB with three |
| Processor time when idle, one note | 0 to 172 ms in 15 seconds |
| Display scale changed from 100% to 150% and back | The note resizes within a second or so, keeps its distance from the screen edge, and is the same after a restart |
| Hiding and showing the title and the subheading | Passes on both machines, also after a restart, and the text is kept |
| With both hidden, dragging an item to the very top with a real mouse | Passes on both machines, also when it is dropped on the bar |
| Installing 0.2.0 by hand over 0.1.0 | Passes on both machines. The notes and "Start at login" are kept |
| Updating from inside the app, with "Start at login" on and off | Passes on both machines. The new version opens by itself with the same notes |
| No connection, no newer version, an older version, a changed file | Each shows its own message, and nothing is installed |
| 87 updates in a row on Windows 11, with the test leaving the program file alone | The installer never stopped. It does stop if another program is reading that file at the same moment, and then offers Retry |
| A note with 600 items, in Chromium | A key press takes about 20 ms, and undo about 35 ms. In 1.1.0 the app's own part of a key press is 2.3 ms, and 4 ms when every item has a date. It was 2.0 ms in 1.0.0 |
| Shrinking and opening a note 20 times | Every edge is at the same pixel each time, on both machines |
| Dragging a label, also so fast that the pointer leaves it at once | It stays under the pointer, never opens, and its new place is saved. All of 680 drags in a row were right, 510 of them on Windows 11. In 1.3.1 about 1 in 130 stopped halfway |
| Windows ends the drag of a label halfway, done on purpose | The label keeps following the pointer, on both machines. In 1.3.1 it stopped there |
| A label at the edge of the screen, after a restart, at 150% and back, and on a smaller screen and back | It returns to exactly where it was, and so does its note |
| Four labels lined up, with one locked | They don't overlap, keep their order, and the locked one stays |
| A note at 75% over a red wallpaper | The colour is exactly three quarters note and one quarter wallpaper, also after moving, resizing, Win+D and a restart. A solid note has exactly its own colour |
| A note at 0% over a red wallpaper | Only the wallpaper is left where nothing is written. The note can still be clicked and moved, and is the same after a restart, on both machines |
| White flashes while a note opens, solid or see-through | None, on both machines |
| Memory of a see-through note, reserved | 4 to 11 MB more than the same note when solid |
| The tip on the very first note | There at the first start, gone after its cross or a restart |
| Notes on an iPhone, with Google Drive and the widget | On one real iPhone with the owner's laptop, notes arrived and ticks went both ways. A change took about a minute to reach the phone with the round arrow. Adding and deleting have not been tried on a real iPhone yet |
| Several monitors, screen readers | Not tested |

The macOS build is labelled as beta until someone has run the desktop checks on a real Mac.

## Risks

| Risk | Response |
|---|---|
| A Windows or macOS update breaks desktop placement | Keep that code separate, and publish the manual checks so they can be repeated |
| Windows warns people about an unsigned installer | Explain the warning, then apply to [SignPath Foundation](https://signpath.org/) for free signing once the app has regular users. Approval is not guaranteed. |
| The private update key is lost | Keep a backup. Without it, people have to install the next version by hand. |
| macOS blocks an app that Apple has not checked | Explain how to allow it. Removing the warning needs a paid Apple developer account. |
| Claude or Google changes how the widget or the connector works | The copy is a plain text file with a version number, so another app or widget could read it. Nothing else in Stickybase depends on it. |
| Windows 10 PC without WebView2 | The installer downloads it when missing |

## Licence

Stickybase is `AGPL-3.0-only`. Libraries and bundled fonts must have licences compatible with it. Code from other sticky note projects is not copied.
