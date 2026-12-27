# Platforms

Every operating system has its own idea of what a "custom folder icon" is. FolderSkin
renders the same pixels everywhere (see [ARCHITECTURE.md](ARCHITECTURE.md)) and then hands
them to whichever mechanism the desktop actually reads. This page says exactly what is
written, what revert undoes, and where each mechanism falls short.

## What FolderSkin writes

| OS | apply | revert | files touched |
|---|---|---|---|
| macOS | `NSWorkspace.setIcon(None, path)` then `setIcon(image, path)` with an `NSImage` carrying the 16–1024 px representations, then `noteFileSystemChanged` on the folder and the one around it | `setIcon(None)`, and the same notes | the invisible `Icon\r` file that macOS itself keeps inside the folder |
| Windows | writes `folderskin-<hash>.ico` and a `desktop.ini` with `[.ShellClassInfo]` / `IconResource=folderskin-<hash>.ico,0`, marks both hidden + system, deletes the icon file an earlier apply left, sets the folder's read-only and system attributes, asks Explorer to read the folder again (`SHGetSetFolderCustomSettings`), then calls `SHChangeNotify` | removes FolderSkin's lines from `desktop.ini` (and deletes the file if FolderSkin created it), deletes FolderSkin's icon file, clears read-only and system unless the folder had them before | `desktop.ini`, `folderskin-<hash>.ico` |
| Linux | writes `.folderskin.png` (512 px) and a `.directory` with `[Desktop Entry]` / `Icon=/abs/path/.folderskin.png`, and runs `gio set <folder> metadata::custom-icon file://…` when `gio` is installed | deletes both files when they are FolderSkin's, and runs `gio set -t unset` on the metadata | `.directory`, `.folderskin.png` |

All three writers validate that the path is an existing directory, refuse filesystem
roots, and write atomically (temp file, then rename), so a failure never leaves a folder
half-skinned.

A drive is not a folder to them. Picked as it is, the root of a volume gets a drive-shaped icon,
kept where its system keeps a drive's icon: `.VolumeIcon.icns` at its root on macOS, a per-user
registry key for its letter on Windows, and `.xdg-volume-info` beside the folder files at its root
on Linux. [DRIVES.md](DRIVES.md) has what is written and when a drive is refused.

### The marker lines

On Windows and Linux the icon lives in a text file that the user may also own, so
FolderSkin marks its own work and never deletes anything else:

```ini
[.ShellClassInfo]
; managed by FolderSkin
IconResource=folderskin-6b83b68135b6352f.ico,0
```

```ini
[Desktop Entry]
Icon=/home/you/Pictures/.folderskin.png
# managed by FolderSkin
```

On Windows the legacy `IconFile` and `IconIndex` keys are dropped from `[.ShellClassInfo]`
when FolderSkin writes its own icon, because Explorer prefers that pair over `IconResource`
and the folder would otherwise keep its old icon.

Revert parses the file, drops FolderSkin's marker and the `IconResource` or `Icon` line it
owns, and keeps every other key. If nothing else is left and FolderSkin created the file,
the file goes too. Revert is idempotent: running it on a folder that was never skinned
succeeds and changes nothing.

## Per-platform notes

### macOS

The icon is stored by the system, not by us: macOS writes an invisible `Icon\r` file
inside the folder. Finder is slow to notice a new one when it replaces another: it keeps drawing
the old icon, on the Desktop and in its windows, until the folder is opened. So the icon is
cleared first and then set, which Finder does redraw straight away (Apple's workaround,
developer.apple.com/forums/thread/788252), and Finder is told the folder and the folder around
it changed. A folder counts as having a custom icon, and offers **Remove custom icon**, when the
custom-icon flag is set in its Finder info (the `com.apple.FinderInfo` extended attribute),
whoever set it. On Windows and Linux only FolderSkin's own files count (and, on Linux, a GIO
custom icon), since those are all a revert takes off. Setting an icon needs write access
to the folder, so folders on read-only volumes and inside some sandboxed locations are
refused with the reason the OS gave.

`NSWorkspace.setIcon` works off the main thread, so the app calls it there and the window keeps
animating while a slow disk finishes the write. It isn't safe on two threads at once, though:
overlapping calls garble each other's `Icon\r` (a 37 KB icon came out as 286 bytes) or fail, so
every change of a folder's icon takes one lock for the whole process, and each runs in its own
autorelease pool so a long run over subfolders doesn't hold on to every folder's icon data.

A run over subfolders goes through `setIcon` for its first folder only, since `setIcon` encodes
the icon again and writes it twice for every folder: about 110 ms and 2.5 MB each. The rest get a
copy of what it wrote. On an APFS disk that is a clone of the first folder's `Icon\r`
(`clonefile`), which shares its blocks, so each folder takes about 30 KB and under a millisecond.
On other disks and on network shares the icon is written straight into the folder's `Icon\r`
resource fork, with the same Finder info and hidden flag `setIcon` gives it, but without the
1024 px size: about 1 MB each, and Finder only draws that size for the largest icons on a Retina
screen. A folder a copy can't be made for goes through `setIcon` after all.

Some network shares keep a custom icon's bytes but refuse `setIcon` itself, setting and clearing
alike: `setIcon` returns false and leaves an empty `Icon\r`. There FolderSkin writes the icon
`setIcon` would have written straight in (read back once from a scratch folder in the temp
directory), and a revert that `setIcon` refuses removes `Icon\r` and clears the flag itself.
A drive's own icon on such a share goes the same way: the `.VolumeIcon.icns` that `setIcon`
would have written at its root is written in, the flag set on the root, and both taken off again
on a revert ([DRIVES.md](DRIVES.md#macos)).

The window is transparent over the system's sidebar material (`NSVisualEffectView`), which is
what makes the sidebar translucent. The light/dark switch sets the window's appearance so the
material follows it. Transparent windows need Tauri's `macOSPrivateApi`, which rules out the
Mac App Store, so FolderSkin ships as a DMG. Windows and Linux keep an opaque window.

### Windows

Explorer only reads `desktop.ini` for folders that carry the read-only or the system attribute.
FolderSkin sets both, as Windows' own guidance for customising a folder asks: with read-only
alone, a folder on a OneDrive-synced Desktop kept drawing the plain folder. The attributes are
the mechanism, not a mistake: the folder's contents stay writable, and revert clears them again,
or leaves them on a folder that had them before FolderSkin did.

The icon file is named after its own contents (`folderskin-` plus the first 64 bits of the
`.ico`'s SHA-256) rather than a fixed `folderskin.ico`. Explorer caches an icon against the
path it came from, so writing a second skin over one fixed name left a window that was already
open showing the first skin until it was refreshed. A different picture is now a different path,
which nothing has cached, and the same skin applied twice resolves to the same name, so
re-applying rewrites one identical file rather than churning. The apply deletes the icon file
the previous one left, so a folder never holds more than the one it wears.

Revert still recognises the fixed `folderskin.ico` that versions up to 0.1.1 wrote, so a folder
skinned by an older FolderSkin comes clean. Nothing else is claimed: a file is FolderSkin's only
if it is exactly `folderskin.ico` or `folderskin-` followed by sixteen hex digits and `.ico`.

#### Google Drive's streamed drive

No folder on it can wear a skin, or any icon of its own. Set to **Stream files**, Google Drive is a
virtual drive (`G:` as a rule). Measured on version 135, after
[issue 73](https://github.com/prajwal-svm/folderskin/issues/73):

- It says yes to the read-only and the system attribute on a folder and keeps neither, and without
  one of them Explorer never reads the folder's `desktop.ini`. It keeps only the hidden one.
- A `desktop.ini` written straight into a folder reads back as Google Drive's own, which names an
  icon in `GoogleDriveFS.exe`. The same goes for one that Windows' own call for setting a folder's
  icon, `SHGetSetFolderCustomSettings`, writes.
- One renamed into place, which is how FolderSkin writes it, is taken and then isn't there. What is
  left is a `desktop.ini` that is listed and can't be opened, moved or deleted, so the folder can't
  be deleted either, in Explorer or out of it. Restarting Google Drive doesn't clear it.

Versions up to 0.1.14 ran into the last one: the apply stopped with "The system cannot find the file
specified" as it went to hide the file, and left that behind, with a hidden `folderskin-<hash>.ico`.
So an apply now puts the attributes on first, looks whether they stayed, and takes them off again
until the files are written. On a drive that drops both it writes nothing and says why. It asks what
the drive does rather than what it's called, so any other drive like it is refused as well.

**Mirror files**, in Google Drive's settings, keeps My Drive in an ordinary folder on your disk. That
one hasn't been measured.

#### Telling Explorer, so the folder changes on screen

Three things are needed. Each was confirmed on its own, by applying a skin to a folder that was
already on screen and watching whether the icon changed without a refresh:

1. **The icon file must be at a new path** (the content hash above). With a fixed
   `folderskin.ico`, the folder kept the icon it already had. On the first apply after a revert
   it did not even pick the icon up. Explorer caches an icon against the path it came from.
2. **`SHChangeNotify` must name the folder's parent.** *The view that draws a folder's icon is
   the view listing it* (the Desktop, for a folder on the Desktop), not a window showing what is
   inside it. Notifying only the folder, as the app did, left that view holding the icon it had
   already drawn, so the app wrote everything correctly, `SHGetFileInfo` resolved the new icon,
   and the folder on screen did not change. `SHCNE_UPDATEDIR` therefore goes to the parent as
   well, and the folder itself also gets `SHCNE_ATTRIBUTES` (applying sets its read-only bit) and
   `SHCNE_UPDATEITEM`.
3. **Explorer must read the folder's `desktop.ini` again.** Explorer keeps what it read of a
   folder's `desktop.ini` for about a minute, and draws the folder from that however often it's
   told to draw it again. Measured with a capture of what the Desktop draws, on a OneDrive-synced
   Desktop, redrawn after every skin: a skin applied up to 57 seconds after Explorer last read the
   folder never showed, and one applied 70 seconds after or later always did. So a second skin
   within a minute left the Desktop showing the one before, or the plain folder once that one's
   icon file was gone, until the next redraw after the minute, such as applying a skin to another
   folder. None of these made Explorer read the file again: the notifications above, the same
   ones naming `desktop.ini` itself, `SHCNE_ASSOCCHANGED`, the Desktop's own refresh, the folder's
   attributes taken off and put back, its time moved on, or `desktop.ini` rewritten in place.
   Windows' own call for setting a folder's icon, `SHGetSetFolderCustomSettings`, did every
   time, within a second or two. So an apply ends with it, asked for the `IconResource` line
   FolderSkin has just written, before the notifications go out. It writes that line back through
   the old INI routines, which read a file without a UTF-16 mark in the system's code page, so
   it's only asked when the file is ASCII or UTF-16, and the file and both attributes are checked
   afterwards and put back if they differ.

With any of the three missing, the icon doesn't change. With all three it changes as the apply
finishes. A machine-wide cache rebuild (`ie4uinit.exe -show`) is never needed for a folder we just
wrote.

A run over subfolders asks `SHGetSetFolderCustomSettings` of its folder alone, the one most likely
on screen, since it takes a tenth of a second or more a folder. The rest of the run, a folder whose
custom icon came off, and a folder it couldn't be asked about are drawn again 65 seconds after the
latest change, once Explorer's reading of them has run out: named one by one for up to 32 folders,
and with one refresh of every icon (`SHCNE_ASSOCCHANGED`) past that.

`desktop.ini` and the icon file are hidden + system, so they do not show up unless
"Show hidden files" and "Hide protected operating system files" are both switched.

#### The icon a folder already wears

The folder panel shows a dropped folder's real icon, not a stand-in: FolderSkin reads the
folder's own `desktop.ini`, takes the `IconFile`/`IconIndex` pair if it is there and
`IconResource` otherwise (the order Explorer itself prefers), expands any `%VAR%` in the path,
and draws that icon with `PrivateExtractIcons`. A folder with no `desktop.ini` has no icon of
its own, and the app draws its own plain folder instead.

Reading the ini rather than asking `SHGetFileInfo` is deliberate: the shell would answer with
whatever it has cached for the folder, which is the stale picture the hashed icon name exists to
get away from.

### Linux

There is no single standard, so FolderSkin writes both mechanisms:

| file manager | reads |
|---|---|
| Dolphin, Konqueror (KDE) | `.directory` |
| Nautilus (GNOME), Nemo (Cinnamon), Caja (MATE) | GIO metadata, set through `gio` |
| Thunar (XFCE) | its own per-folder metadata, which isn't covered: set the icon from its properties dialog |
| PCManFM (LXDE/LXQt) | `.directory` in most builds |

`gio` ships with GLib and is present on nearly every desktop install. When it is missing,
FolderSkin still writes `.directory` and `.folderskin.png` and the GNOME family keeps the
default icon until `gio` is available.

The two files are replaced whole, or written into on a mount that can't rename one file over
another. A `.directory` that isn't UTF-8 is refused before anything is written, and an apply that
fails part-way puts back what was there.

`Icon=` must be an absolute path, so a skinned folder that is moved or renamed loses its
icon. Apply again after moving it.

## A folder and its subfolders

With **Include subfolders** on, every folder in the tree gets exactly what a single apply
writes, as if each had been applied on its own: the `Icon\r` on macOS, `desktop.ini` and
`folderskin-<hash>.ico` on Windows, `.directory` and `.folderskin.png` on Linux. Each folder keeps its
own copy, so the space adds up: on macOS a painted skin takes about 2.7 MB a folder, because
macOS stores the icon in its own, larger encoding, and the confirmation before a run over more
than ten folders gives the total. On Windows and Linux a copy is the icon file plus a disk block
for the text file.

The run leaves alone, along with everything inside them: symlinks and junctions, folders whose
names start with a dot, folders the OS hides (Finder's hidden flag, or Windows' hidden
attribute), packages such as apps, photo and music libraries, Xcode projects and Keynote or
Pages documents, the system locations listed under Known limits, and another disk or network
share mounted inside the folder. A Windows folder with only the system attribute is shown by
Explorer and taken: it's the mark of a folder with an icon of its own, and every folder
FolderSkin skins carries it, so a second run reaches the folders the first one skinned. There's no limit to how many folders a run takes. They're
counted in the background as soon as the folder is picked, and a run can start before the count
ends: it finds the folders as it goes, so it reads **3,120 of 12,000+** until they're all found.
A run over more than 5,000 folders, or over a tree still being counted, asks first with the count
so far and the space it takes. On a Mac a folder takes about a tenth of a second to skin and a
thousandth to revert. On Windows it takes about 45 milliseconds either way, most of it spent
telling Explorer about the folder (measured on 200 folders).

A run goes on in the background: another folder can be picked and the rest of the app used
meanwhile. The sidebar shows it on every view, with the skin, the folder, how far it has got and
**Stop**, and once it ends, how it went, with **Carry on**, **Try them again** and **Undo** where
they apply, until it's put away. A click on it brings the folder back. In a window shorter than
the one FolderSkin opens in, it's a single row, and what comes next after a run is in the folder
panel. When a run ends while FolderSkin isn't in front, a system notification says how it went,
if the system's notification settings let it show. One run goes at a time: starting another
while one is going says to let that one finish or stop it.

**Choose**, at the end of the switch's row, opens the folders inside as Finder's column view, to
tick the ones that go. Each column reads only its own folder's folders as it opens, so a folder
with any number inside opens at once. A folder's box stands for it and everything inside it, and
the row then says how many of them go (**22 of 28 folders inside**), filling in as the count gets
to them. A run takes only those, and so does **Remove custom icons**.

Reverting a run takes off exactly the folders it changed. Reverting the whole tree instead
(**Remove custom icons**, with the switch on) takes the custom icon off every folder that has one.
On macOS that is any custom icon, whoever set it, as with a single folder. On Windows and Linux
it is only FolderSkin's own files, as always. Cloud-synced trees sync every folder's copy.

## Known limits

- **Explorer's icon cache.** A skinned folder repaints as the apply finishes (above). The
  folders of a run over subfolders, and a folder whose own icon came back with **Remove custom
  icon**, can show what they were for up to a minute, until FolderSkin draws them again. A view
  that is not listening (a third-party file manager, or a window opened from a shell
  extension that does not subscribe to change notifications) can still need `F5`.
- **Cloud-synced folders.** iCloud Drive, OneDrive, Dropbox and Google Drive see
  `desktop.ini`, `folderskin-<hash>.ico`, `.directory`, `.folderskin.png` and `Icon\r` as ordinary
  files and will sync them to your other machines, where a different OS ignores them. They
  are small, but they are visible in the sync history. OneDrive's "Files On-Demand" can
  also block the read-only attribute Windows needs.
- **File managers that read neither mechanism.** Most tiling and minimal managers (ranger,
  lf, nnn, and Thunar's own metadata store) show the default folder icon whatever is on
  disk. FolderSkin still writes the files, so the icon appears if you later switch to a
  manager that honours them.
- **Network and read-only volumes.** SMB, NFS and read-only mounts often refuse the
  attribute a folder needs. The failure surfaces in the drop zone with the reason from
  the OS. One that refuses only the hidden flag takes the skin, with its two files in view.
- **Google Drive set to stream files, on Windows.** Its drive can't show a folder's own icon,
  whoever sets it, so a skin is refused before anything is written ([above](#google-drives-streamed-drive)).
- **Folders inside an app bundle or a system directory.** Refused before anything is written:
  `/System`, `/Library`, `/usr`, `/bin`, `/sbin`, `/etc`, `/var`, anything inside a `.app`
  bundle, and on Windows the `Windows`, `Program Files` and `ProgramData` trees. Your home
  folder itself is refused too. A drive's root takes an icon of its own ([DRIVES.md](DRIVES.md)),
  except the startup disk on macOS and Linux and a drive mounted read-only.
- **A Windows drive's icon belongs to its letter.** Another drive that gets the same letter
  shows it too, and the drive shows its own again under another letter.

## Reverting by hand

If you uninstall FolderSkin before reverting, the icon is easy to remove yourself:

- macOS: select the folder, `Cmd+I`, click the icon at the top of the info window, press
  `Backspace`.
- Windows: delete `desktop.ini` and `folderskin-<hash>.ico` from inside the folder, then clear the
  folder's read-only attribute (`attrib -r <folder>`).
- Linux: delete `.directory` and `.folderskin.png`, then run
  `gio set -t unset <folder> metadata::custom-icon`.

A drive, the same way on macOS and Linux (on Linux, also take `IconFile=.folderskin.png` out of
`.xdg-volume-info` at its root). On Windows, delete the key
`HKEY_CURRENT_USER\Software\Classes\Applications\Explorer.exe\Drives\<letter>` in the Registry
Editor, or put back the value it kept as `FolderSkinBefore`, and delete the drive's icon files from
`%APPDATA%\app.folderskin.desktop\drive-icons`.
