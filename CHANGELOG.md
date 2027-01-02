# Changelog

What's new in each RustDo release. The app shows the newest entries the first time it
starts after an update, and each GitHub release uses its section as the release notes.

Format: `## <version> - <date>`, then `### New`, `### Improved` or `### Fixed`, then one
`- ` line per change, written for people who use RustDo (plain text, no Markdown).

Translations live in `changelog/de.md`, `changelog/es.md` and `changelog/fr.md`, same
format with translated section names; the app shows "What's new" in the user's language.
Each release needs its entry in all three (a test checks the current version).

## 0.8.1 - 2027-01-02

### Fixed
- Android: RustDo 0.8.0 closed right after opening on Android 14 and later if you share a list and have your name set. Your lists and tasks are still there.

## 0.8.0 - 2027-01-02

### New
- Shopping lists: turn any list into one from its menu. Items sort by aisle, take a quantity ("Milk 2"), go in the basket with a tap, and come back from Buy again.
- Week: the next seven days at a glance, for all lists or one. Drag a task to another day, or move it from its menu.
- Who does what: how many chores each person did this week, last week or in a month. Tap the "Done this week" line.
- Away: set someone as away until a day. Take turns skips them, and you can hand their chores over.
- RustDo tells you when someone gives you a chore or it's your turn, also while it's closed (Android checks about every 15 minutes). Turn it off in Settings, under Reminders.
- Morning summary: a message with what's due today, at a time you choose in Settings, under Reminders.

### Improved
- Shared lists and Sync my devices update within a second or two while RustDo is open, instead of up to 30 seconds. With your own RustDo Hub it stays at 30 seconds.
- The Android widget and Home Assistant show shopping lists with quantities, and skip people who are away when a chore moves on.
- Update all your devices: versions before 0.7.16 can lose the new list settings.

## 0.7.16 - 2026-12-31

### New
- List templates: save a list as a template (right-click it, or long-press on a phone) and start fresh copies with 📋 next to + New list. Tasks, subtasks, notes and people come along; dates don't. Packing and Guests coming are ready to use.

### Improved
- Groundwork for new kinds of lists: list settings from a newer RustDo are now kept when a list syncs or is renamed here. Update all your devices before the next big version.

## 0.7.15 - 2026-12-31

### Fixed
- Sync my devices: RustDo asked for changes every 2 seconds while it was open, instead of every 30. It now waits as intended, which saves battery and data. Your own changes still sync within seconds.

## 0.7.14 - 2026-12-30

### Fixed
- Android phones and tablets: the on-screen keyboard no longer covers what you're typing. Pages, dialogs, menus and sticky notes move so the text field stays in view, also in landscape.

## 0.7.13 - 2026-12-27

### New
- Chores lists: hide repeating chores until they're close to due. Tap 📅 and, under 🔁, choose how many days before (only for this device); a chore's details can set its own. The Android widget follows it too.

### Improved
- Chores lists: the day filter is one small 📅 button beside the people, so more chores fit on a phone's screen.

### Fixed
- Android widget: ticking off a repeating chore while RustDo is closed follows "Take turns" and "Count from when it's done", and gives the credit, as in the app.

## 0.7.12 - 2026-12-27

### Improved
- Household: a "Join a household…" button, and the steps for the other person under your code. For a household on your own RustDo Hub, the hub's address is shown too, as they need both.
- Household: move it from your own RustDo Hub to RustDo sharing with one button; its lists come along. Then a link is all the others need, and it works away from home.
- Starting a household asks where to keep it, if you use your own RustDo Hub.

### Fixed
- Household on a RustDo Hub older than 0.7.8: the lists never reached the others, and nothing said so. RustDo now tells you to update the hub, and the lists follow by themselves.
- Moving a list to a new code no longer brings back old versions of its tasks from the other devices.

## 0.7.11 - 2026-12-27

### New
- Chores lists: show just one day's chores, so a long list doesn't feel like so much. Pick Today, Tomorrow, a weekday, the next 7 days or No date next to 📅. It's only for this device: others keep their own view.

### Fixed
- Repeat on chosen days: all seven days fit on a phone's screen (Saturday and Sunday were cut off).

## 0.7.10 - 2026-12-27

### Fixed
- Android widget: on Android 16 (Pixel phones), the title now changes with the list when you flip with ‹ and ›, and after choosing what the widget shows.

## 0.7.9 - 2026-12-26

### Improved
- Help is easier to find: a ❓ button at the top of the sidebar, next to Settings.
- Android widget: bigger ‹ and › buttons.

### Fixed
- Android widget: the title now changes with the list when you flip with ‹ and › on home screens that kept the old one.

## 0.7.8 - 2026-12-26

### New
- Household: share several lists with the people you live with, and new lists (say, Shopping) show up for them by themselves. Start one in Settings, under Family sharing, and send them the code.
- Help: short guides to everything in RustDo (getting started, chores, repeats, sharing, widgets, backups and more), with a search box. Open Help at the bottom of the sidebar, in Settings, or press F1.
- Repeat: a weekly task or chore can repeat on chosen days, like laundry every Monday and Thursday. Choose Weekly, then tap the days under "On these days" (with "Every 2 weeks" too, if you like).
- Android widget: ‹ and › next to its title flip through My Day, Important and your lists, right on the home screen.

### Fixed
- Android: holding down Backspace on the on-screen keyboard keeps deleting, instead of stopping after one letter.

## 0.7.7 - 2026-12-24

### New
- Chores: a subtask can have several people too: tick each one in its 👤 Who menu (it stays open while you pick). With Take turns, everyone on it moves on together.

### Improved
- Chores: ticking off someone else's chore or subtask gives them the credit ("Done by Kim" and Kim's count this week), not whoever's phone it was ticked on. A shared chore credits everyone on it; a chore for anyone still credits you.

## 0.7.6 - 2026-12-24

### New
- Chores: choose who does a chore straight from its menu (right-click, or long-press on a phone): 👤 Who, without opening its details.
- Chores: give a chore to several people, like "Sam & Alex". It shows in each person's "Mine", and with Take turns everyone on it moves on to the next person each time.
- Chores: subtasks show who's next when the chore takes turns ("👤 Alex 🔄 Sam"), and a subtask can stay with the same person: untick 🔄 Take turns in its 👤 Who menu.

### Fixed
- Shared lists: renaming a shared list on one phone while someone else turned on chores no longer turns chores back off (each change is kept).

## 0.7.5 - 2026-12-24

### New
- Linux: RustDo now updates through Linux Mint's Update Manager and Ubuntu's Software Updater (and apt on Debian and Raspberry Pi OS). Install the .deb once (from now on it adds RustDo's package repository), and new versions arrive with your other updates.

### Improved
- Linux: the .deb lists the libraries RustDo needs, so apt installs anything missing.

### Fixed
- Android widget: after choosing a list, the widget's title shows that list's name (not "My Day"), and tapping it opens that list in RustDo.

## 0.7.4 - 2026-12-23

### Fixed
- Windows: if RustDo can't use the graphics card, it now really tries OpenGL next (before, it tried the same way twice), and then Windows' own software renderer, which works in virtual machines and over Remote Desktop without any 3D graphics.
- Windows: set RUSTDO_RENDERER to gpu, opengl or software (or start RustDo with --software) to choose how it draws. The log now says which way was used, and the message when nothing works explains what to do in a virtual machine.

## 0.7.3 - 2026-12-23

### Fixed
- Windows: RustDo opens again in virtual machines and over Remote Desktop (for example FreeRDP) and on PCs without a graphics driver. It now falls back to Windows' own software renderer instead of stopping with "no suitable adapter found", and if the way it opened last time stops working, it tries the other one.

## 0.7.2 - 2026-12-23

### Improved
- Accessibility: text, links and buttons are easier to read, with contrast that meets the WCAG AA standard in both the light and dark themes.
- Accessibility: Settings › Appearance › Text size makes everything bigger, up to 200%, on every platform (Android included).
- Accessibility: screen readers on Windows and Linux (Narrator, NVDA, Orca) now hear names for tasks, their tick boxes and stars, subtasks and icon buttons such as ✖ Close, instead of symbols. The web app can read each button aloud as you Tab to it (Settings › Appearance › Read aloud).
- Website: an accessibility statement (rustdo.app/accessibility.html, also in Settings › About), and the site can be zoomed.

## 0.7.1 - 2026-12-23

### Improved
- Subtasks in a chores list can be given to someone too: click the 👤 beside a subtask in the details (or right-click it in the list › 👤 Who). Ticked-off subtasks say who did them and count in the week's 🏆, Mine also shows chores with a subtask of yours, and with 🔄 Take turns each subtask moves on to the next person. Everyone sharing the list needs 0.7.1.

## 0.7.0 - 2026-12-22

### New
- Chores lists: right-click (or long-press) a list and choose Use as chores list. Each chore can be given to someone (👤 Who, in its details), shows when it was last done and by whom, and Everyone / Mine / a name at the top shows whose chores you see.
- Take turns (🔄): when a repeating chore is done, the next time goes to the next person, like the bins on alternate weeks.
- Repeat from when it's done: a repeating task can count from the day you did it instead of its due date (vacuumed on Friday, every 3 days: due again Monday).
- A chores list counts who did how many this week (🏆), and chores that are overdue stand out in red.
- Settings: Your name in chores lists. Everyone sharing a chores list needs RustDo 0.7.0 or newer, so names and turns aren't lost.

## 0.6.10 - 2026-12-20

### Improved
- Phones: in a list, Sort is now a small ↕ button, so the 📌 Pin button beside it is no longer hidden under it.
- Android: preparation for a future release on Google Play. Nothing changes for the app from GitHub, which still updates itself.

## 0.6.9 - 2026-12-16

### New
- Emojis now look like they do in your other apps: in colour, drawn with your device's own emoji (Windows' or Android's), including the newest ones, flags, skin tones and families. Before, RustDo had its own small black-and-white set, so many emojis showed as empty boxes.
- Windows: 😀 next to Add a task, and 😀 Emoji… when you right-click any text box, open the Windows emoji panel (Win + . works too).
- Android: keyboards such as Gboard now show their emoji key while you type in RustDo.

## 0.6.8 - 2026-12-12

### New
- Subtasks can be put in order: drag one by its ☰ handle, in the list or in the details pane, or right-click it (long-press on a phone) and choose Move up or Move down.
- Edit a subtask right in the list: click (or tap) its text, change it and press Enter or click away; Esc puts it back. Ticking it off is now the circle, and the right-click menu has Edit and Delete subtask too.

## 0.6.7 - 2026-12-06

### New
- Share a sticky note with someone: 👥 Share… in the note's 🎨 menu gives a code and a link. They open the link (or Join a shared list with the code) and get their own copy, and edits to the text, checklist and colours show up for both of you. End-to-end encrypted, like shared lists. Shared notes show 👥 and have their own 👥 Shared filter, and their own heading when grouped.
- Sticky notes: ✔ Task or list in the 🎨 menu turns a note into a task (a checklist becomes its subtasks) or into a list named after the first line, with a task for each other line or checklist item. Copy as a task or Copy as a list does the same and keeps the note.
- Sticky notes on a wide screen: ☰ Group by section (next to the filters) shows your notes under 📍 Pinned, each section and Other notes, like on a phone. Switch it off to get your own arrangement back. The filters now appear as soon as you have one section or a pinned note, with Other notes for the notes in no section.

### Fixed
- Android: the keyboard now shows word suggestions, autocorrects and lets you swipe-type in RustDo's text boxes. RustDo used to receive typing one key at a time, so the keyboard couldn't see the words.

## 0.6.6 - 2026-12-06

### Fixed
- Android: scrolling inside a long sticky note works smoothly. Drag the note's text to scroll it (it used to start selecting text and jump around); tap to start typing where you tapped.
- Deleting a sticky note: Delete and Cancel now appear in the note's top bar, right where you clicked 🗑 (or the menu), instead of on the other side of the note. A quick double-click on 🗑 only asks, it doesn't delete.

## 0.6.5 - 2026-12-05

### New
- Android: RustDo can now update itself (the APK from GitHub). When a new version is out, it downloads it and installs it when you leave the app, so it's up to date the next time you open it. Or tap Install now in the banner.
- The first time, Android asks you to allow RustDo to install apps, and once to confirm the update. After that (Android 12 and later), updates go in without asking. Turn it off in Settings › About › Install updates automatically.
- Each download is checked against the checksum GitHub publishes, and Android only accepts it when it's signed like the app you have. The Google Play version doesn't do this: Google Play updates it.

## 0.6.4 - 2026-12-05

### New
- Search your sticky notes: the Sticky notes page has a search box (Ctrl+F there). It finds notes by their text, checklist items or section, shows just those (side by side on a wide wall; your arrangement comes back when you clear the search), and also looks in the Archive.
- The search at the top of the sidebar now finds sticky notes too: matching notes are listed under the tasks, with the line that matched. Click one to open it on the Sticky notes page.
- Pinned lists: drag a task up or down on the card (on the wall or on your desktop) to reorder the list. The list switches to "My order", like dragging in the task list.
- Notes and pinned lists on your desktop can be see-through: ⚙ (or 🎨) › See-through lets your desktop show through the paper, while the text stays solid.
- Right-click (or long-press) any text box for Cut, Copy, Paste and Select all.

## 0.6.3 - 2026-12-04

### New
- Turning off sharing now can also delete your data from the service. Settings › Sync my devices › Turn off… has a tick box to also delete everything from RustDo sharing (or your hub). Share list › Stop syncing on this device… has one to delete the list for everyone in it. Your tasks and notes always stay on your device.
- The privacy policy is linked from the bottom of the sidebar, Settings › About, and the Share list and Turn on sync windows, on every platform.
- The web version shows a small "RustDo is also an app" box with downloads for Windows (Microsoft Store or .exe), Android and Linux. Close it and it doesn't come back.
- A "Report a bug or idea" button under the Discord one opens GitHub Issues, for bugs and feature requests.

### Improved
- The Discord button now simply says "Join the RustDo Discord!".
- The privacy policy now explains more plainly what RustDo sharing stores, where, for how long, and how to delete it.

## 0.6.2 - 2026-12-04

### New
- QR codes: a shared list's code and your sync key can be shown as a QR code (Share list, or Settings › Sync my devices › Sync key). Scan it with a phone's camera and RustDo opens with the code filled in, no typing 24 characters.
- New code: if a shared list's code or link reached the wrong person, Share list › New code makes a new one and the old one stops working for everyone. Settings › Sync my devices › New sync key does the same for your sync key, say if a device was lost.
- Android: RustDo's links (rustdo.app/join and rustdo.app/sync) open in the app when it's installed, instead of the browser.

### Improved
- RustDo checks for changes from your other devices every 2 minutes while its window is in the background (every 30 seconds while you're using it), and straight away when you come back to it. Your own changes still go out within seconds.

## 0.6.1 - 2026-12-04

### New
- Sync my devices works with RustDo sharing too: no hub to run. Turn on sync in Settings and pick RustDo sharing (it's the default). Your lists, tasks, sticky notes, settings and background pictures are end-to-end encrypted with your sync key before they leave the device; RustDo can't read them.
- Already syncing through your own hub? Settings › Sync my devices › Move to RustDo sharing gives you a new, encrypted sync key to enter on your other devices. Or keep using your hub: it's still a choice.
- Home Assistant: connects to RustDo sharing too (the address is filled in), with your 24-character sync key.

### Fixed
- Phones (Android and web): dialogs with a long title, such as How syncing and sharing work, went off both sides of the screen.

### Improved
- How syncing and sharing work explains RustDo sharing first, and your own hub as the option for keeping everything at home.

## 0.6.0 - 2026-12-04

### New
- RustDo sharing: share a list with family and friends without running anything yourself. Choose Share list, and send the code or link you get; it works anywhere, not only on your home Wi-Fi. It's free.
- Shared lists are end-to-end encrypted: they're locked on your devices before they're sent, and the code is the key. RustDo sharing (and a RustDo Hub 0.6 or later) can't read a list's name or its tasks.
- Join a list by entering its code or pasting its link. A link opens the web app with the code filled in.
- Lists already shared through your own hub can move to RustDo sharing (Share list › Move to RustDo sharing), or stay where they are.
- Home Assistant: reads and changes encrypted shared lists too.

### Improved
- Your own RustDo Hub is still there: choose My own RustDo Hub when sharing. Lists shared before keep their codes and keep syncing as they always have, also with people who haven't updated yet. Someone on an older RustDo can't join a new encrypted list: ask them to update.

## 0.5.8 - 2026-12-01

### New
- Move a task to another list: right-click it (or press and hold on a phone) and choose Move to list. On a computer you can also drag a task onto a list in the sidebar. It goes to the top of that list, and Undo puts it back.

## 0.5.7 - 2026-11-30

### Fixed
- Windows and Linux: sticky notes kept opening on the desktop by themselves, sometimes all at once, which could slow the computer down. Every note is now taken off the desktop once; only the ones you put there with 🖥 show up from now on.
- Closing note windows and then clicking 🖥 on another note could reopen all the closed ones. RustDo's main window and its background helper now merge each other's changes instead of saving over them.
- After an update, a background helper still running from the older version is restarted, so it doesn't keep showing notes the old way.

## 0.5.6 - 2026-11-29

### New
- Windows and Linux: your sticky notes now live on a wall in the RustDo window, like the web app, with folding, sections and pinned notes. To keep a note on your desktop as its own window, click the 🖥 on it; click it again (or close the window) to take it off. Notes never go on the desktop by themselves: not new ones, not imported ones, not ones from your other devices. Notes that were on your desktop stay there, where they were.
- Sticky notes › More › Take all off the desktop closes every note window at once.

### Fixed
- On the wall, clicking a note's delete (or another button) sometimes needed a second click, or acted on the note beside it.
- A new note on the wall could appear underneath pinned notes. The note you just made or clicked is now always on top.

## 0.5.5 - 2026-11-29

### New
- Android, web and Linux: Import from Microsoft Sticky Notes (Sticky notes › More). Sticky Notes keeps its notes on a Windows PC, so a short guide explains the two ways: import in RustDo on that PC and let Sync my devices bring them over, or copy its notes file (plum.sqlite) to this device and choose it.
- Fold sticky notes on the wall too (the web app, and the wall in the RustDo window): the arrow at the left of a note's top bar, or a double-click on the bar, folds it up to its first line. This works for pinned lists as well.

### Fixed
- After importing on the wall, the message no longer tells you to show notes that are already showing.

## 0.5.4 - 2026-11-29

### New
- Windows and Linux: choose where sticky notes live (Settings › Appearance › Sticky notes): on the desktop, each in its own window, or on a wall in the RustDo window, like the web app.
- Fold a sticky note or pinned list window up to its title bar with the arrow at the left of its title bar (or double-click the title bar); the arrow opens it again. On the phone and the web, tap a heading such as 📍 Pinned or a section to fold its notes away.
- Import from Microsoft Sticky Notes now starts with a short guide: how to make sure your notes are on the PC, whether Sticky Notes was found, importing from another PC, and what comes across.

### Fixed
- Windows: a new sticky note made in the RustDo window opened behind it. It now comes to the front, ready to type in.
- Notes made on your other devices no longer all open as windows at once: when many arrive together (like a Google Keep import on your phone), they stay hidden and RustDo tells you how many came. Turn off "Open notes made on my other devices" to keep them all hidden.

## 0.5.3 - 2026-11-29

### Improved
- Phones and tablets (Android app and web app): scrolling keeps going after a flick and slows down gradually, instead of stopping the moment your finger lifts. Long lists and the sticky notes column are much quicker to get through.

## 0.5.2 - 2026-11-28

### New
- Android: import your Google Keep notes too (Sticky notes › More › Import from Google Keep). Choose the Takeout zip in Android's file picker; it can stay zipped.
- Android: Restore from backup… picks a backup file with Android's file picker (pasting a backup still works), and choosing an export file for the Microsoft To Do import works too.

## 0.5.1 - 2026-11-28

### New
- Android: Settings › About › Copy diagnostic info, with RustDo's recent log (also from before it was last closed), to send with a problem report.

### Fixed
- Android: Settings › Reminders was empty. It now has "Notify me about reminders", and says when Android isn't allowing RustDo's notifications or exact reminder times, with a button to allow them.
- Android: right after updating to 0.5.0, RustDo could stay on its opening screen until it was force-stopped. RustDo now does less while it starts: it asks for permission to notify the first time you set a reminder (or from Settings › Reminders), and the widget and reminders catch up in the background. If it ever happens again, force-stop RustDo, open it, and send the diagnostic info (Settings › About).

## 0.5.0 - 2026-11-28

### New
- Pinned lists: 📌 in a list's header (or Pin list when you right-click it) shows the list as a card. On Windows and Linux it's its own small window on your desktop; on the web and Android it sits on your sticky notes wall. Tick, star and add tasks right there.
- Sticky notes: sections (Shopping, Tech, …), pin a note to the top, and filter by section. Notes can be checklists, and you can turn a note into a task or a task into a note. Archive notes you're done with and bring them back later.
- Import your Google Keep notes from a Google Takeout export (Sticky notes › More › Import from Google Keep). Checklists, colours, pinned notes, labels and archived notes come across.
- Windows: import the notes from Microsoft Sticky Notes on your PC (Sticky notes › More).
- Swipe on phones and tablets: swipe a task right to complete it or left to delete it, and swipe a sticky note to archive it. Each swipe can be undone.
- Settings opens as a panel beside your tasks, in tabs: Appearance, Reminders, Sync & sharing, Backups and About.
- The web app can share lists with your family too (the hub needs an https:// address there).
- Home Assistant: your RustDo lists as Home Assistant to-do lists, for dashboards, voice and automations. Install the RustDo integration with HACS (see docs/home-assistant.md).
- Android: a home-screen widget with My Day, Important or one of your lists, to tick tasks off without opening RustDo.
- Android: reminders arrive as notifications even when RustDo is closed.

### Improved
- Android: pictures are chosen with Android's own photo picker, so RustDo no longer asks to see your photos.
- Android: built for Android 16, and ready for Google Play.

## 0.4.15 - 2026-11-28

### New
- Repeat every 2 weeks, or any other interval: every 14 days, every 3 months, every 2 years. Choose "Every 2 weeks" under Repeat, or pick Daily, Weekly, Monthly or Yearly and set the number in "Every [N]" below it. The task shows "🔁 Every 2 weeks".
- The Microsoft To Do import keeps these intervals (before, an every-2-weeks task came over as weekly).
- On a device still on an older RustDo, these tasks repeat at the plain interval (weekly, monthly, …) until it's updated.

## 0.4.14 - 2026-11-28

### Fixed
- Android: in dialogs such as Turn on sync, the keyboard still opened and closed over and over. When the keyboard opened, the dialog was rebuilt to scroll, which deselected the field and closed the keyboard again. Dialogs now just move up above the keyboard, and the field stays selected. The same could happen with "+ New list" on a tablet in landscape.

## 0.4.13 - 2026-11-28

### Fixed
- Android app and web app on phones and tablets: typing in a field low on the screen ("+ New list", the sync and sharing boxes) made the keyboard open and close over and over, so the page bounced. The keyboard covered the field, which made it close, which uncovered the field, which opened it again. The keyboard now stays open while a field is selected, and the field scrolls up above the keyboard.
- Android: the page no longer follows readings of the keyboard's height that flicker between two answers while it slides in.

## 0.4.12 - 2026-11-28

### Fixed
- Android phones: since 0.4.11, windows such as What's new were squeezed against the screen edge and missing their Close button, because the navigation bar was taken for the keyboard. They look as before again, and still move above the keyboard when it's open.

## 0.4.11 - 2026-11-28

### Fixed
- Tablets and phones: the on-screen keyboard could cover the box you were typing in (for example when turning on sync). Dialogs now move into the space above the keyboard and scroll there, and the web app shrinks to fit above the keyboard instead of hiding behind it.
- Tablets in landscape (Android app and web app): the menu couldn't scroll down to New list, Import, Sticky notes and the bottom of the menu. On short screens the whole menu now scrolls.

## 0.4.10 - 2026-11-28

### Fixed
- Android: copying didn't reach the phone's clipboard, so a copied sync key, share code, list or backup couldn't be pasted into other apps. Every Copy button now uses Android's clipboard, and says "✔ Copied" for a moment.
- The hub address, sync key and share code fields have a 📋 Paste button, and Paste when you right-click (or long-press) them, on Windows, Linux, Android and the web, so a key copied elsewhere goes straight in.

## 0.4.9 - 2026-11-28

### Improved
- Phones: drag sticky notes into your own order by the ☰ handle on each note. The order syncs to your other phones (wider screens keep placing notes freely on the wall).
- While you drag a task or note near the top or bottom of the screen, the list scrolls along, so it can go anywhere in a long list.
- Windows and Linux: RustDo's tray icon now shows whenever RustDo runs in the background, including when it's only there for reminders. Its menu has "Quit RustDo completely", which also closes the window.
- Windows: Settings › Background has "Remind me even when RustDo is closed". Turn it off, together with background sticky notes, and closing RustDo closes it completely.
- The first time you close the window while RustDo keeps running in the tray, it tells you so, with a button to quit completely instead. Settings › Background also has "Quit RustDo completely".
- Microsoft Store version: while its window is closed, RustDo installs a waiting Store update by itself and starts again afterwards, instead of holding the update back by running in the tray.
- The ☰ handle for dragging tasks now shows on phones and tablets whatever the sort order; moving a task switches to "My order" by itself.
- After you add a task, its "Add a subtask" box opens right under it (not at the top of the list). Add another task and the box moves to that one; ✖ closes it.

### Fixed
- A list's page now shows the same icon as in the menu (🏠 for Tasks, 👥 for shared lists, 📋 for your own lists, 📚 for All), instead of ☰, which looked like the menu button.
- Phones and tablets: dragging a task down by its ☰ handle at the top of the list started "pull to refresh" instead of moving the task.

## 0.4.8 - 2026-11-27

### Fixed
- The Sticky notes page now starts like every other page: ☰ (on phones), the title, then "+ New note" and a More menu (back up, restore, tidy up), all on one line.
- Phones and tablets: tasks can now be dragged into your own order. In "My order", each task has a ☰ handle: drag it up or down (dragging elsewhere on a task still scrolls the list).
- Phones and tablets: lists can be dragged into a new order too, by the ☰ handle on each list in the menu.
- Sticky notes on phones and tablets have a bigger corner to resize them with a finger.

## 0.4.7 - 2026-11-27

### New
- Arrange tasks in your own order: drag a task up or down (or right-click or long-press it › Move up, Move down, Move to top). Sort switches to the new "My order", which syncs to your other devices and to shared lists.
- Sticky notes on phones and tablets have bigger + / 🎨 / 🗑 buttons that are easy to tap.
- RustDo for Linux on ARM64 (Raspberry Pi desktops, ARM laptops): .deb, .rpm, AppImage and .tar.gz.
- RustDo Hub for Linux without Docker: ready-made downloads for PCs (x86_64) and Raspberry Pi (arm64), and an install script that sets the hub up as a service that starts with the computer.
- RustDo for Linux now also comes as an .rpm (Fedora, openSUSE) and as a .tar.gz for any distribution, with an install script that adds RustDo to your app menu.
- Step-by-step RustDo Hub setup for Synology NAS (Container Manager), in the hub guide and in RustDo's own "How syncing and sharing work".

### Fixed
- Web app on Android phones and tablets: letters could look uneven, with some clipped or shifted (the graphics chip drew text with too little precision). Text is now drawn at full precision and looks as crisp as in the Android app.
- Android: Settings › Background was missing the "+ Picture…" button, so you couldn't use your own photos. It's there now, and opens RustDo's photo picker.
- Text is easier to read over background images: dates, hints and other light text no longer fade into the picture, in both the dark and light themes.

## 0.4.6 - 2026-11-27

### New
- Background images: choose one for the whole app in Settings › Background, and give any list its own (right-click or long-press the list › Background…). Pick from built-in backgrounds or your own picture (on Android, RustDo shows your photos once you allow it). "Dim background" keeps tasks easy to read.
- Backgrounds sync with Sync my devices, your own pictures too, so a picture chosen on your PC also shows on your phone. (Your RustDo Hub needs to be 0.4.6 or later to carry pictures.)
- Sticky notes can have a picture too: open a note's 🎨 menu › Picture and choose a built-in one or your own. The note's colour tints it so the text stays readable.
- Get RustDo (in the ⚙ menu) lists every way to get RustDo: the Microsoft Store, Windows installer, Android, Linux, the web app and the Hub.
- A "Join the RustDo Discord community" button at the bottom of the lists, for ideas, bugs and help.
- RustDo Hub can run as a Home Assistant app: in Home Assistant's app store, add the RustDo repository and install RustDo Hub. See the hub guide.

### Fixed
- Web app on phones and tablets: letters could look squeezed on some screens. "Sharp text" (on by default, in the ⚙ menu) now works there too, as in the Android app.
- RustDo Hub's Docker image now works when its data folder is owned by root (common on NAS boxes and in Home Assistant).

## 0.4.5 - 2026-11-26

### Fixed
- Android: after the on-screen keyboard was hidden (with its hide key, the back gesture or by switching apps), tapping a text field didn't bring it back. Tapping a field now always opens the keyboard, and it comes back when you return to RustDo.
- "Add a task" has an Add button as soon as you type, so a task can be saved without the keyboard's Enter key.

## 0.4.4 - 2026-11-26

### New
- Show list: a large, easy-to-read page with a list's tasks and their notes, for example a list of medications to show your doctor. Copy it as text to paste into an email or message, or on a computer print it or save it as a PDF. Find it next to the list's name, or right-click (long-press) a list.

### Improved
- Phones: a clear back button (an arrow in a rounded button) replaces the small "<" on the menu, Settings, task details and Sticky notes.
- Android: the back button and back gesture now work in RustDo. Back closes what's open, steps back to the list and to My Day, and from My Day leaves the app.
- Reorder your lists: drag a list up or down in the menu, or on a phone long-press it and choose Move up or Move down. The new order syncs to your other devices.
- New installs in German, Spanish or French start with a 24-hour clock, and the default list's name follows when you switch language.
- "What's new" now appears in your language (German, Spanish or French).
- RustDo Hub keeps a copy of its data every day (the last 14 days) in a backups folder next to hub.json.

## 0.4.3 - 2026-11-26

### New
- RustDo now speaks Spanish and French as well: Settings › Language offers Español and Français next to English and Deutsch, and Automatic picks them when your device uses them. Dates read the local way too, like "Miércoles, 25 de noviembre" and "Mercredi 25 novembre".

## 0.4.2 - 2026-11-25

### New
- Import straight from Microsoft To Do: choose Import from Microsoft To Do in the menu, then Sign in with Microsoft. RustDo reads all your lists, tasks, steps, notes, due dates and reminders and shows what it will import. It only reads your To Do data and never changes it. Works on Windows, Linux, Android and the web app, with personal and work or school Microsoft accounts.
- Android can now import from Microsoft To Do too (by signing in).

### Fixed
- German: a few longer messages that still showed in English are now translated.

## 0.4.1 - 2026-11-25

### New
- RustDo speaks German: Settings › Language (Sprache) offers Automatic, English and Deutsch. Automatic follows your device's language. Dates read the German way too, like "Mittwoch, 25. November".
- Language support is built in from here on, so more languages can follow.

## 0.4.0 - 2026-11-25

### New
- Sync my devices: keep your lists, tasks, sticky notes and settings (theme, clock, sort order) the same on all your devices, including the web app, through your own RustDo Hub. Turn it on in Settings under Sync my devices: your first device gets a sync key, and your other devices use the same hub address and key. Each device keeps its own reminder pop-ups and where its sticky notes sit on screen.
- Lists you share with family stay separate from your own sync: the people you share with see only the shared list, and your other devices join it by themselves.
- RustDo Hub 0.4.0 is needed for Sync my devices (update the Docker image or the Windows hub). It also lets the web app connect when the hub is on an https:// address.
- The hub guide in Settings now covers syncing your own devices as well as sharing lists.

## 0.3.3 - 2026-11-25

### New
- RustDo is in the Microsoft Store: search for RustDo or use the "Get it from Microsoft" button on rustdo.app. The Store version installs without a security warning and updates itself through the Store.

- Settings › Family sharing has a new "How family sharing works" guide: how to start a RustDo Hub (Windows or Docker, with a button to copy the Docker command), share a list and join it on other devices. The share dialog links to it too.

### Fixed
- Sticky notes: choosing a custom note or text colour now opens the colour picker inside the note's menu, with a Done button, and the menu opens on its usual options again next time. A small note grows while its menu is open so everything fits, then goes back to its size.

## 0.3.2 - 2026-11-24

### New
- Getting ready for the Microsoft Store: RustDo can now be installed as a Store app, which Windows trusts without the "Windows protected your PC" warning. The Store version updates through the Store, and its tray icon starts at sign-in the Store way. The regular installer and portable download stay as they are.
- A privacy policy at rustdo.app/privacy.html: RustDo has no accounts, analytics or tracking, and your tasks and notes stay on your devices.

## 0.3.1 - 2026-11-24

### New
- The bottom of the menu now shows the RustDo version, a "What's new" link and a link to the RustDo Discord (they're still in Settings too).
- Windows and Linux: Settings has a new Help section. "Copy diagnostic info" copies your RustDo version, system details and recent log lines to paste into a report; "Open logs folder" shows the log files.
- Windows and Linux: RustDo keeps a small log of each start and of any problems (in RustDo's logs folder), and if it ever has to close because of an error, it says so and where the details are, instead of disappearing.

### Fixed
- Windows: RustDo no longer needs the Microsoft Visual C++ Redistributable. Without it, RustDo 0.3.0 and earlier couldn't start on some PCs.
- Windows: if the graphics driver can't run RustDo with OpenGL (common in virtual machines, over Remote Desktop, or with a missing driver), RustDo now switches to Direct3D instead of not opening, and remembers that for next time.
- Windows: the installer now says that RustDo needs Windows 10 or later, instead of installing on Windows 7 or 8 where it can't run.
- Phones: the Sticky notes buttons fit on the screen (they ran off the left edge), and the text under them wraps instead of being cut off.
- Android: the Sticky notes page says notes are kept on this phone (not "in this browser") and asks you to tap, not click.

## 0.3.0 - 2026-11-24

### New
- Sticky notes on Android. Open "Sticky notes" in the menu: on a phone your notes are a column of colourful cards you can type in, recolour, resize the text of, and delete; on a tablet they're a wall you can arrange by dragging, like the web app.
- Android notes are saved on your phone and included in the daily automatic backups. "Copy backup to clipboard" includes them, "Back up notes" copies just your notes, and "Restore from pasted backup" accepts either.

## 0.2.9 - 2026-11-23

### New
- Subtasks right from "Add a task": after you add a task (say "Bedroom - Organize underbed storage"), a "Subtasks for" box appears underneath. Type "Put comics away", press Enter, and keep going.
- Subtasks show under their task in the list: click the small triangle next to the star to show or hide them, tick them off there, or add more. Right-click (long-press on a phone) a task and choose "Add a subtask" for a task that has none yet.
- Steps are now called subtasks everywhere; your existing steps are your subtasks.

### Fixed
- Windows and Linux: typing in a task's "Add a subtask" box no longer makes the details panel keep growing wider (and grow back after you resized it).

## 0.2.8 - 2026-11-22

### New
- Sticky notes in the web app: the Sticky notes page is now a wall of notes. Drag a note by its top bar to move it, drag its corner to resize it, and the note you touch comes to the front. Tidy up lines them all up neatly.
- Web notes can be any colour, with adjustable text size and colour, just like on the desktop. They're kept in your browser and included in Export backup; Back up notes and Restore notes download and open a notes file.
- On a phone-sized screen, the wall becomes a simple column of notes.

### Fixed
- Dragging a note on a touch screen no longer makes it jump on the first touch.

## 0.2.7 - 2026-11-22

### New
- Sticky notes stay on your desktop after you close RustDo. A RustDo icon in the system tray (by the clock on Windows) keeps them running: click it to open RustDo, or right-click it to add a note, show or hide all notes, or quit.
- The tray icon starts when you sign in, so your notes come back after a restart. Turn this off in Settings under Background ("Start with Windows"), or turn the background notes off completely ("Keep sticky notes running in the background").
- On Windows, reminders now come from the same tray companion, so they keep arriving after you close RustDo, as before.

### Improved
- Adding steps to a task is easier to spot: the step box now looks like a box, the blue + adds the step, and an Add button appears as you type.

## 0.2.6 - 2026-11-22

### New
- Sticky notes are now backed up. The daily automatic backup saves them next to your task backups (and to your extra backup folder, if you set one), keeping the last 14 days.
- Export backup includes your sticky notes, and Restore from backup brings them back. Older backups without notes still restore and leave your current notes alone.
- Back up or restore just your sticky notes, from Settings under Backups or from the Sticky notes page. Restoring notes keeps the ones you have: notes from the backup are added, and a note in both keeps whichever was edited last.

### Fixed
- Windows: automatic updates could fail and leave RustDo closing itself at every start without reopening. The background reminder helper kept the program file in use, so the installer couldn't replace it. The installer and RustDo now stop the helper first, and the helper starts again when the new version opens.
- Windows: if an automatic update ever doesn't finish, RustDo no longer retries it on its own at every start. It stays open and offers "Update & restart" instead.

## 0.2.5 - 2026-11-22

### New
- Sticky notes on your desktop (Windows and Linux). Each note is its own little window: drag it by its top bar, resize it from the corner, and use + to add another. Open "Sticky notes" in the sidebar to see them all, show or hide them, or delete them.
- Notes can be any colour: pick a ready-made one or choose any colour you like. Text size is adjustable, and the text colour follows the note colour automatically (or pick your own).
- Keep a note on top of other windows from its 🎨 menu.
- Sticky notes stay on this computer: they are saved next to your tasks and are never synced to a RustDo Hub or shared.
- Times on a 12-hour clock with AM/PM, now the default. Prefer 21:30? Choose the 24-hour clock in Settings under Time.
- This "What's new" message after each update. You can open it again from Settings.

### Improved
- Reminders that come due while RustDo is open now share one box in the corner instead of piling up on top of each other. Collapse it to a single line, use Dismiss all, and it opens again when a new reminder arrives.
- Phones: Settings opens as its own full-screen page that scrolls, with a Back button.
- Phones: dialogs (join or share a list, import, restore a backup, delete a list) fit the screen and sit near the top so the keyboard doesn't cover them.
- Phones: reminders and the undo message stay above the navigation bar.
- Desktop: the settings menu scrolls when the window is short instead of running off the bottom.
- The reminder editor has an AM/PM switch when using the 12-hour clock.

### Fixed
- The family sharing hint showed an empty box instead of an arrow.

## 0.2.1 - 2026-11-22

### Fixed
- Android: garbled text on some phones (such as the Pixel 10), where letters were cut off on one side and showed a sliver of the next letter.

## 0.2.0 - 2026-11-22

### New
- Family sharing with RustDo Hub: share a list with people at home through a small server on your own network (a Windows program or a Docker image). Shared lists sync every 30 seconds and shortly after a change.

### Improved
- Android: sharper text on screens with fractional scaling (Settings, Sharp text).

## 0.1.8 - 2026-11-19

### New
- Reminder notifications. Windows shows them even when RustDo is closed (a small helper starts with Windows); Linux and the web app show them while RustDo is open.

## 0.1.7 - 2026-11-19

### New
- A link to the RustDo Discord in Settings.
- The web app links to the desktop and mobile downloads.

## 0.1.6 - 2026-11-19

### New
- Linux: AppImage and .deb downloads.

## 0.1.5 - 2026-11-19

### New
- Windows: the installed app updates itself when it starts (on by default, and it waits if you're in the middle of typing).

## 0.1.4 - 2026-11-19

### New
- Touch mode: bigger buttons, text and spacing as soon as you use a touchscreen.

### Improved
- Windows updates install silently and reopen RustDo.

## 0.1.3 - 2026-11-19

### Fixed
- Android: the app now measures the status and navigation bars correctly on more phones.

## 0.1.2 - 2026-11-19

### Fixed
- Android: content stays clear of the status bar, navigation bar, notch and keyboard.

## 0.1.1 - 2026-11-19

### New
- Pull down to refresh.

## 0.1.0 - 2026-11-19

### New
- RustDo: a local-first to-do app with My Day, Important, Planned, lists, steps, due dates, reminders and repeating tasks.
- Import from Microsoft To Do.
- Daily automatic backups, with export and restore.
- Windows installer, web app and Android app.
