# Changelog

All notable changes to FolderSkin are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[semantic versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Security

- **Safer connections.** FolderSkin's secure connections, to AI providers, the community and
  updates, take rustls 0.23.46 and the root certificates of webpki-root-certs 1.0.11, which fix
  published flaws: a downgrade of later connections, TLS secrets shown in debug output, a
  certificate that could take 1 GiB of memory to unpack, and trust in certificates that are no
  longer trusted. FolderSkin is on Tauri 2.12.
- **Published flaws in four libraries.** SQLite 3.54.1, `url` 2.5.9, `serde_json` 1.0.157 and
  `cookie` 0.18.4 fix memory that a crafted database could expose, crashes on deeply nested input,
  and cookie nonces that could repeat.

### Fixed

- **Google Drive's streamed drive (Windows).** Applying a skin to a folder on it stopped with "The
  system cannot find the file specified", and left files behind that kept the folder from being
  deleted ([#73](https://github.com/prajwal-svm/folderskin/issues/73)). That drive can't show a
  folder's own icon, whichever program sets it. FolderSkin now finds that out before it writes
  anything, and says so, with the Google Drive setting that keeps your folders on your computer.
- **A folder whose `desktop.ini` another program has open (Windows)**, such as a sync client, takes
  a skin.
- **A skin that can't go on says why, and leaves nothing behind (Windows and Linux).** The message
  names the step that failed, where a run over subfolders used to say the folder "isn't there any
  more", and the folder is put back as it was. On Linux a failed apply could leave
  `.folderskin.png` behind, and the folder then passed for a skinned one. A Windows drive that only
  refuses to hide FolderSkin's files takes the skin, and so does a Linux mount that can't rename one
  file over another.

## 0.1.14 - 2026-09-30

### Added

- **FolderSkin's official collection.** Community opens on **Official**: skins made by
  FolderSkin that belong to no pack, free to use under MIT with credit to FolderSkin. Search
  them, sort them by newest or by name, and open any one to see it large. The collection grows
  over time, with no limit on how many skins it holds.
- **Take one skin, not the whole pack.** **Use** on an official skin, or on any skin in a pack's
  viewer, downloads just that picture, checks it and saves it in your library, picked and ready
  to apply. **Add** still takes a whole pack and keeps it up to date. A check mark shows which
  skins are in your library already, on a pack's skins, its card and the official grid.
- **One skin from the website.** Each skin in folderskin.app's gallery can open FolderSkin and
  take just that skin, as a pack's Install button takes the pack.
- **Official skins in search.** Typing in Community lists the official skins that match at the
  head of the matching skins.
- **The collection from the command line.** `folderskin-tools collection add` prepares pictures
  the way `packs make` does and adds them to the collection, and `collection check` checks it.
  `packs check` includes the collection, and `packs catalog` publishes it.

### Fixed

- **A small pack's preview keeps its folders square.** In Community's gallery a pack of one, two
  or three skins showed tall, narrow folders, and the third of three sat to one side. Every folder
  now keeps its shape, a lone one is centred, and the panel behind them is as wide as the card.

## 0.1.13 - 2026-09-27

### Fixed

- **The x86_64 AppImage starts for every user.** Its launcher could be run only by the account
  that owned it. Started by anyone else, for example in a firejail sandbox, the AppImage stopped
  with "Permission denied" before a window opened. The ARM64 AppImage wasn't affected.

## 0.1.12 - 2026-09-27

### Added

- **Export a skin as any kind of icon.** **Export icon**, in a skin's ⋯ menu, saves it as an
  ICNS for macOS or an ICO for Windows with every size in it, a PNG or a JPEG, an iconset for
  Xcode and iconutil, an iOS app icon, the favicons a website needs, or a new folder wearing it.
  Each is drawn as its preview shows it, to use for an app, a website or another computer.
- **Press a symbol into a folder, from the command line.** `folderskin glyph logo.png ~/Music`
  presses a black-and-white picture (a logo, a symbol, a letter) into FolderSkin's folder, as
  the composer presses an icon in: a deeper shade of the folder's colour, with a lit lip below
  it. `--colour` fills the folder with a colour of your own, `--depth` sets how deep it goes,
  and `--empty` leaves out the paper.
- **Icon files from the command line.** `render` and `glyph` save the same kinds, all but the new
  folder: by the name's ending (`.icns`, `.ico`, `.iconset`, `.appiconset`, `.png`, `.jpg`) or
  with `--format`, which does `favicon` too. A JPEG from `render` is on white now.
- **Shell completions.** `folderskin completions zsh` (or bash, fish, PowerShell, elvish) prints
  them for your shell.

### Changed

- **Crisper icons in lists.** The small sizes that list and column views show, 16 to 64 px, are
  now each finished on their own. A folder's or a drive's straight edges land on whole pixels,
  the pale line that ran just inside the outline is gone, and a picture or lettering on the icon
  is a little sharper, with no halo round it. Every skin gets this, the finished pictures in
  community packs too. From 128 px up, icons are exactly as they were.
- **The folder panel's button on Windows is a round one**, like the library's search and filter
  and in line with them: at the panel's top left while it's open, and at the end of the same row
  once it's closed, beside the window's own buttons. It was a square button among those.

### Fixed

- **A new skin shows on the Windows Desktop at once.** Explorer draws a folder from what it read
  of it up to a minute before, so a skin applied soon after another left the Desktop showing the
  one before, or a plain folder, until something else drew it again, such as applying a skin to
  another folder. FolderSkin now has Windows read the folder again as the skin goes on, as
  Windows' own Change Icon does, and the new skin shows within a second or two. A run over
  subfolders does this for its folder, and draws the folders inside it again a minute later, as
  it does a folder whose own icon came back with **Remove custom icon**.
- **A second run over a tree reaches every folder on Windows.** Runs over subfolders took the
  mark Windows gives a folder with an icon of its own for hidden, so they passed by every folder
  FolderSkin had skinned before: a new skin reached only the folder itself, and **Remove custom
  icons** left the folders inside wearing theirs.
- **The window moves, minimises and closes with a dialog open, on Windows.** Settings, the
  subfolder chooser and every other dialog left the window's own buttons out of reach, and the
  first-launch welcome had none. Every dialog now keeps them, and a strip to move the window by,
  above it. With the folder panel closed, Community's header moves the window too.
- **An update leaves no folder half done on Windows.** Installing an update closed FolderSkin at
  once, even in the middle of a run over subfolders. The run now finishes the folder in hand
  first, as it does when you quit.
- **AltGr types a backslash on Windows.** On German and French keyboards AltGr+ß and AltGr+8
  folded the sidebar or closed the folder panel instead.
- **Windows gets its own words and choices.** Design your own says Shift where it said ⇧ and
  measures Windows' icons in pixels, and Include subfolders mentions app bundles only on a Mac.
  The emoji picker leaves out countries' flags, which Windows draws as two letters, and the file
  pickers no longer offer HEIC pictures, which only a Mac can read. The window no longer opens
  looking like a Mac's for a moment.
- **Print and find stay out of the way on Windows.** Ctrl+P, Ctrl+G, F3 and Ctrl+F no longer open
  the web view's print dialog, or its find bar over the window's own buttons.
- **The command line's `apply`, `revert` and `glyph` refresh Explorer.** On Windows they ended
  before the refresh they asked for went out.
- **`folderskin ai theme` paints without lettering.** The Local Model often wrote a folder's
  name on the picture it painted for it, and misspelled it ("GAMEES", "Budget- truchcher"). A
  theme now asks for no words or letters, since Finder and Explorer show the name under each
  icon, and reads a name like `weather-app` as the words "weather app". On 16 test folders,
  misspelled names went from 5 to 1.

## 0.1.11 - 2026-09-27

### Fixed

- **Quitting is over at once.** After FolderSkin had read a folder on a network share, macOS
  could keep it running for over a minute after the window closed, and the Dock showed it open
  with nothing to show. It now leaves the Dock the moment you quit, stops reading the share, and
  finishes the folder a run has in hand so none is left half changed.
- **A neon sign comes off its wall.** On Windows, Linux and Macs before macOS 14, a free icon of
  a neon sign kept the dark wall inside its tubes, lit by their glow. Now only the tubes come off
  the wall, as Preview lifts them.
- **A painted shadow goes, even from a JPEG.** A grey wash painted under a watercolour subject
  stayed on it when the picture came as a heavily compressed JPEG. It goes with the backdrop now,
  as it does from a PNG.

## 0.1.10 - 2026-09-27

### Added

- **Skin a drive.** Drop a drive on the window, or pick one, and the folder panel says what it is
  ("External drive", "USB drive (F:)", "Network drive") and shows every skin drawn on that kind
  of drive, with the skins made for drives first. **Apply skin** gives the drive its own icon: on
  the drive itself on a Mac and on Linux, and for its letter in Windows' own settings, so nothing
  is written to the drive there. **Include subfolders** gives the folders on it the skin as
  folders. The startup disk on a Mac and on Linux, and a drive that's read-only, can't have an
  icon of their own, and the panel says so before anything is tried.
- **A drive shape for every kind of drive each system shows**, drawn by FolderSkin: nine on the
  Mac, from the startup disk to Time Machine, six on Windows, and ten on Linux, from a USB stick
  and a memory card to a server and a RAID set. Each one still reads at 16 px.
- **Every folder and drive in its parts, in Design your own.** A drive's case, face, port and the
  rest, and a folder's tab, back, paper and front, are in the layers list under the design, and a
  click on the canvas picks one. Give a part a colour of its own, its light and shade kept, make
  it see-through, hide it or remove it: a red USB stick with no label, a folder with a yellow tab
  and no paper. Drag the whole folder or drive to move it, a corner to size it and its knob to turn
  it, the design on it going too. Saved, the skin is the icon on the canvas. Left as it is, the
  folder or drive is exactly the one it always was.
- **Design your own on a drive.** Start a new design on any of those shapes, with the drive you
  chose first, and words, shapes and pictures land on its face in a colour that reads there. The
  list of drives shows each one's picture, under its system. The Linux folder is there too,
  beside the Mac's and Windows'.
- **Paint for a drive, or the Linux folder.** Every drive shape is in the AI prompt's list of
  shapes and in @, beside the folders, and a new chat starts on the drive on show. **Whole
  drive** paints the drive on FolderSkin's drawing of it and cuts it out along the drive's own
  outline, **Just the art** paints its face, and the picture goes with the drive skins.
- **Packs of drives.** `folderskin-tools packs make --drives` makes one and `packs check` checks
  it, and Community marks it **Drives**. Its skins wait behind the folder skins until a drive is
  chosen. FolderSkin 0.1.9 doesn't see packs of drives at all, so it never puts one on a folder.
- **Runs over subfolders go on in the background.** Applying a skin to a folder and the folders
  inside it, or removing their custom icons, no longer holds the app up: pick another folder,
  look through Community or make a skin while it goes. The foot of the sidebar shows the run on
  every view, with the skin, the folder, how many folders are done and **Stop**, and a click on
  it brings that folder back. Once the run ends, the same place says how it went, with **Carry
  on**, **Try again** and **Undo** where they apply, until you put it away.
- **A notification when a run ends** while FolderSkin is behind other windows: "Dune is on
  48,210 folders in Projects", and how many couldn't be changed when some couldn't.
- **Big runs ask first.** A run over more than 5,000 folders, or over a folder still being
  counted, says how many folders it has found so far, about how much space the icons take, and
  that it goes on in the background.
- **More models to choose from:** Grok Imagine 2.0, Gemini 3.1 Flash Lite Image, FLUX.2 pro,
  max, flex and klein 4B, Recraft V4.1 Flash and Stable Image Ultra.
- **Details says what a picture cost**, as the provider reports it: the price from xAI, Black
  Forest Labs and Recraft, and the tokens OpenAI and Gemini used, with OpenAI's worked out in
  dollars.
- **Paint for Windows' folder, or a free icon.** The chip beside the model's name, under the AI
  prompt, says what a picture is for: the Mac's folder, Windows' folder, or a free icon that
  stands on its own, such as a mascot, an object or a character. Click it, or type @ in the box
  and pick one by name. A chat keeps its shape, an older chat opens on the one it was using, and
  every provider and the Local Model paint for it.
- **Thirty styles under /.** Type / in the prompt box for thirty styles in five groups, from
  Studio photo and Clay to Risograph and Synthwave, with ideas to start from. Type a few letters
  to narrow the list. A style goes in its own slot beside the box and leaves your words as they
  are.
- **Save a prompt to use again.** **Save as a prompt**, in the / menu, keeps what's in the box
  and its style under a name, listed under **Your prompts** from then on. The x beside one of
  yours removes it, with **Undo** in case.
- **Say what a reference picture is for.** A picture added to a prompt is the subject, kept
  recognisable. Click its chip to use it as a style to match, or for its colours alone.
- **Lettering in quotes.** Words in quotes are lettered on the skin exactly as written, once, in
  the style's own lettering. Without quotes, the picture has no text at all.
- **Close the folder panel.** The button in the window's top right corner, or ⇧⌘\ (Ctrl+Shift+\
  on Windows and Linux), closes the folder panel and opens it again, in every view where it
  shows. It stays as you left it, like the folded sidebar, and choosing a folder opens it.
- **A skin keeps how it was made:** the prompt exactly as it was sent, its style, its lettering,
  its pictures and the template it was painted on, so a result can be traced and made again.

### Changed

- **The AI view, Design your own and Community open at once.** They used to load the first time
  they were opened, and the list of shapes in the AI view stayed empty for seconds while its
  pictures were drawn. FolderSkin now gets them ready behind the library as soon as it's on
  show, draws the shapes' pictures ten times faster, and wherever something is still on its way,
  a spinner says so: a view, a list of shapes, a drive's picture. A library thumbnail still being
  drawn holds its place with a faint card.
- **Thumbnails, shape pictures and cut-outs are drawn about 1.6 times faster.** The parts of
  FolderSkin that draw and code pictures are now built for speed, where the rest of the app is
  built small, for half a megabyte more to download.
- **An empty design's hint sits at the foot of the stage**, beside an info icon, where it never
  covers the folder or the drive.
- **Switching folders is instant.** Choosing the Mac's, Windows' or the Linux folder used to
  send every skin's thumbnail to the window again and say "Drawing your skins" while it did, for
  seconds with a big library and over a minute the first time. The thumbnails for every folder are
  now drawn ahead in the background, and the library shows each one as it's needed, so a switch
  and a launch no longer wait for any of them.
- **Runs over subfolders on a Mac are about 100 times faster, and take a fraction of the
  space.** On the Mac's own disks the folders share one copy of the icon, so each takes about
  30 KB instead of 2.5 MB. On network drives and other disks each folder gets a copy of about
  1 MB, without the icon's largest size, which Finder only draws for the biggest icons on a
  Retina screen.
- **Subfolders have no limit.** A folder's tree used to stop at 5,000 folders. Now it's counted
  in the background however big it is, and the switch shows the count as it grows until it has
  them all ("48,210 folders inside"). Picking another folder stops the count.
- **Choose reads one folder at a time.** Each column lists only the folders in the one it
  shows, so it opens at once however much is below, and "22 of 28 folders inside" fills in as
  the count gets there. A tick takes the folder and everything inside it unless a tick further
  down says otherwise, so ticking a folder with 40,000 inside costs no more than ticking one.
- **A run starts at once** and finds its folders as it goes: it says "3,120 of 12,000+" until it
  knows how many there are.
- **One run at a time.** Starting another while one is going says which folder that one is in,
  until it ends.
- **A stopped run says how many couldn't be changed** before it stopped, as well as how many
  wear the skin and how many weren't reached.
- **Google's picture model is now Gemini 3.1 Flash Image**, with Gemini 3 Pro Image beside it for
  sharper lettering. Google shuts Gemini 2.5 Flash Image down on 2 October 2026, and FolderSkin
  moves you to the new one on its own.
- **GPT Image 2 takes the place of GPT Image 1**, which OpenAI shuts down on 23 October 2026.
  FLUX.2 pro takes FLUX 1.1 Pro's place, and Recraft V4.1 takes Recraft V3's. A model you chose
  that FolderSkin no longer offers moves to the one that took its place, and the skins it made
  keep its name.
- **The price under the box is the price you pay.** Every price is the provider's own, at the
  settings FolderSkin sends, and OpenAI is asked for a set quality (high for Flare, max for
  Sunburst, medium for GPT Image 2) instead of one it picks.
- **Each picture is asked for at its shape's own size**, as a setting rather than in the words:
  exactly 1024 × 960 for the Mac look at OpenAI and Black Forest Labs, and the nearest size or
  aspect ratio each other provider offers.
- **Your idea is painted as you wrote it.** Ideogram's Magic Prompt and FLUX.2's prompt rewriting
  are off. Stability AI and Ideogram get a real negative prompt, and their own style preset
  where a style has one.
- **Gemini paints whole folders on green** instead of magenta, which it tends to leave as a dark
  rim around the folder. The greens painted on the folder itself stay.
- **Prompts are written for each kind of model.** FolderSkin builds every prompt from one recipe
  and writes it the way each provider reads best: labelled lines for OpenAI and Gemini, Grok's
  own names for pictures, plain prose with the subject first for FLUX and the Local Model, a
  short brief for Ideogram and Recraft, and a short list for Stability AI. Your words are never
  rewritten.
- **Each style says more.** A style is now its medium and technique, light, colour and texture
  in a sentence the models follow, and leaves out what it tends to add unasked, such as Mount
  Fuji in a woodblock print unless you ask for it. The ten styles there were are among the
  thirty, and their old names still work. Film still is now Film photo, and Tiny diorama is
  Tilt-shift miniature.
- **A whole folder keeps FolderSkin's outline.** It's painted on FolderSkin's template of that
  folder, with your own pictures after it, and cut out along the template's own edge, with any
  provider that can work from a picture. Pink or violet art is painted on green too, like
  Gemini's, so the cut-out doesn't eat it.
- **A pack is all folders or all drives.** Share your skins says so when both are ticked, and for
  now a pack of drives is saved as a folder rather than sent.

### Fixed

- **The canvas's knobs sit on their corners.** Every knob in Design your own was drawn half its
  size down and to the right of where it works, so a click on the middle of the turn knob missed
  it.
- **Network drives that refused custom icons take them now.** Some network drives keep a
  folder's custom icon but refuse the way macOS sets one, so every folder on them failed, and
  Remove custom icons left them half done. FolderSkin now writes the icon in itself there, and
  takes it off itself.
- **Free icons come out on their own.** A free icon the model painted on a lavender or rose
  studio sweep instead of the flat colour it was asked for used to stay a square picture, and
  one on a flat colour kept a smudge of its painted shadow. FolderSkin now lifts the subject off
  whatever it stands on: on macOS 14 and later as Preview does, and on Windows, Linux and older
  Macs with a cut of its own that follows the subject's edges and knows the backdrop's colours
  and shadows. A white robot, a grey camera or a watercolour cactus comes out whole, with no rim
  and no shadow. A whole folder the model reshaped is cut out along its own outline the same
  way.
- **A whole folder is cut out when the model's backdrop drifts.** The Local Model turns the
  magenta around the folder into a dusty pink that brightens towards a corner, or a dark grey
  behind a night scene, and a painting that shared those colours, such as a sunset's clouds or a
  street at night, was taken for a reshaped folder and left on its backdrop. The backdrop is now
  measured where it is, the cut keeps FolderSkin's outline exactly, and backdrop showing inside
  it is painted over with the art beside it, with no pink rim. The faint line the Local Model
  leaves down a picture's right edge no longer makes a folder that kept its shape look reshaped.
- **Grok works from pictures.** Every whole folder, and every picture of your own, went to xAI in
  a form it doesn't take.
- **Ideogram gets the form its reference documents**, and a Recraft whole folder keeps the style
  you asked for instead of turning into a flat poster illustration.
- **A picture Gemini didn't make says so**, and offers Try again. FolderSkin still makes one
  request per press and never tries again by itself.
- **A picture Stability AI blurred for its filter is no longer saved as a skin**, and its
  moderation no longer reads as a rejected key.
- **A provider's own words show when it turns a request down**, such as "xAI Grok said: …", so
  it is clear what went wrong and easy to report.
- **Another disk mounted inside a folder** is left out of its subfolders, as links to other
  folders already were.
- **The folder panel scrolls from the top** in a short window. A long summary used to push the
  folder's picture out of reach at the top and squash the Include subfolders box.
- **The AI chat stays as you left it.** Going to another view and coming back started a new chat,
  and the one you were in, with any picture still being made, went to the chat list. The chat,
  its scroll and anything still painting now wait for you, until FolderSkin is opened again.
- **Share your skins with none of your own to pick** says so on one line. It used to break the
  sentence over three.

## 0.1.9 - 2026-09-25

### Added

- **Choose which subfolders get the skin.** With **Include subfolders** on, **Choose** opens the
  folders inside as Finder's column view: go from the first level down to the deepest with a
  click or the keys Finder uses, and tick the folders that go. A folder's box ticks or clears
  everything inside it, and a dash shows a folder with only some of it ticked. The row then says
  how many go ("22 of 28 folders inside"), Apply says how many folders it changes, and **Remove
  custom icons** takes the icons off only those. It keeps up at the most a run takes, 5,000
  folders, however many are in one folder and however deep they go.
- **Search everything instead.** When nothing in a tag matches a search, **Search all packs
  instead** (or **Search all skins instead**) looks in All with the same words.

### Changed

- **A search in a tag says so:** "Search packs in Mountains", "Search skins in Painting". It used
  to look like a search of everything.
- **The theme row is one button.** It says **Dark mode** with a moon in light mode and **Light
  mode** with a sun in dark mode, and a click swaps them. The switch beside it is gone.
- **Community is tidier.** How packs are checked is an info icon beside the count, with the
  sentence in its tip and the guide a click away. A pack's **Update** comes before **View**, so
  View always sits beside the last button. The pack viewer no longer links to GitHub.

### Fixed

- **French** no longer puts "de" or "que" in front of a name: "Essai de Isaac Newton" is now
  "À l'essai : Isaac Newton", and the same for packs, files and providers.
- **Carrying on after stopping Remove custom icons** leaves the folders with no icon of their
  own alone, as the rest of the run did. It used to write to them.

## 0.1.8 - 2026-09-25

### Added

- **FolderSkin speaks six languages:** English, 简体中文, 日本語, 한국어, Français and Español. Pick
  one from **Language** in the sidebar, under Dark mode. The first time you open FolderSkin it
  follows your system's language. Numbers, sizes, times and dates follow the language too, and
  links to the guides open them in it.
- **macOS speaks it too.** The menu bar changes with the language at once, and the parts macOS
  draws itself, such as the open panel and the Services menu, follow it from the next launch.
- **The guides, the READMEs and folderskin.app** are in the same six languages. The website's
  pages are at folderskin.app/zh-cn/, /ja/, /ko/, /fr/ and /es/, each with its own guides.

### Changed

- **Plainer English everywhere:** no em dashes and no semicolons in anything the app says, and
  the sentences that had them read more simply now.
- **The MIT licence says what it means** in the share dialog: anyone can use the pack, as long
  as the licence notice goes with it. It used to say it was FolderSkin's own licence, which has
  been GPL-3.0 since 0.1.7.
- **Two people can share under the same name.** Names repeat the way pack names do, and each
  computer is told apart by its own key, which nobody sees.
- **Pack tools:** `packs make` gives a pack's finished folders one shape, `packs normalize` does
  it for packs already made, and `packs check --require-one-shape` holds a pack to it.

## 0.1.7 - 2026-09-25

### Added

- **Sending a pack tries again by itself.** When the connection drops or FolderSkin's sharing
  service is busy while a pack is on its way, the share dialog waits a moment and sends again, up
  to five times, waiting a little longer each time and never less than the service asks. When the
  service says to leave it for longer, because too many requests from your computer were turned
  down or sharing is paused, the dialog shows what the service said and doesn't try again on its
  own.

### Changed

- **FolderSkin is now GPL-3.0.** From this release on, the code is licensed under the GNU General
  Public License v3.0 (`GPL-3.0-only`). Anyone can still use, study, change and share it, and a
  changed version someone shares has to come with its source, under the same licence. Releases up
  to 0.1.6 came out under MIT and keep it. The FolderSkin name and logo aren't covered by either.
  [TRADEMARKS.md](TRADEMARKS.md) says how to use them. Skins keep their own licences.
- **Packs are shared through FolderSkin.** The share dialog sends every pack to FolderSkin's review
  queue: verify your computer once in the browser, with no account anywhere, and a person looks at
  the pack before it joins Community. With one way in, every pack gets the same checks and the
  same review, whether or not you have a GitHub account. **Save a folder** is still there for
  anyone who wants the pack as files.
- **Packs can share a name.** Every pack now has an id of its own, made from its name and six
  random characters, such as `classic-art-k7q2mx`, so two packs can both be called Classic Art.
  A pack saved as a folder gets one too.
- **Packs download faster.** The list of packs and their pictures now come from
  packs.folderskin.app, served from close to where you are, with the packs repository on GitHub
  as the fallback. Every file is still checked before it's used, wherever it came from.
- **Packs you added keep updating when their ids change.** A pack added under the id it had
  before still shows as added and still gets its updates under its new id, and an Install link
  with the old id still finds it. The first launch still starts with Classic Art picked.
- **The pack terms are at version 2.** They describe sharing through FolderSkin rather than
  through pull requests on GitHub: a pack is credited to the name your computer was verified
  under, and the version you agreed to is recorded with the pack when you send it. The rules
  themselves are the same. FolderSkin sends a pack under whichever version the sharing service
  asks for, so the terms can change without a new FolderSkin.
- A pack's author shows as plain text in Community and when you look through a pack, rather than
  as a link to a GitHub profile: authors are FolderSkin names now.
- **Pictures are shared losslessly.** Every picture in a pack you share or save as a folder is now
  a lossless WebP, so the pack looks exactly as you made it: no blur in a gradient or around
  lettering, and a finished folder's transparent edge exactly as drawn. The limits are 1024 px
  and 1.5 MB a picture, and 64 MB a pack. A picture too detailed to fit is made 896 px, then
  768 px, still lossless, and the dialog says which. A pack over 64 MB is turned down with a
  suggestion to split it in two. Making the pictures ready takes under a second each, and the
  dialog counts them as it goes.
- **Your library takes less space.** A picture you add, paint or design is now saved as a
  lossless WebP rather than a PNG: every pixel the same, in about two thirds of the space.
  Pictures saved before stay as they are, and work as they always did.
- For pack maintainers: `packs make` writes every picture as a lossless WebP of at most 1.5 MB,
  with the encoder built in, so it no longer needs `cwebp`. `packs check` holds each pack's
  pictures to 64 MB together, and `--require-lossless` holds every picture to the rules new packs
  follow: PNG or lossless WebP, at most 1.5 MB.

### Removed

- **Sharing through GitHub.** The share dialog no longer signs in to GitHub, forks
  folderskin-community or opens a pull request, and Settings → Sharing no longer has a GitHub
  section. A GitHub sign-in an earlier version kept is forgotten.
- Setting up the local AI model no longer downloads `cwebp` on Windows, or asks for it on macOS and
  Linux: packs were its only use, and they no longer need it.

## 0.1.6 - 2026-09-25

### Added

- **Share packs without GitHub.** The share dialog now sends a pack to FolderSkin's community
  service unless you choose GitHub: verify your computer once in the browser, and the pack goes to
  the maintainer for review, with no GitHub account needed. Sharing through GitHub is still one
  click away in the same dialog.
- **Install packs from the website.** The Install button on a pack in the gallery on
  [folderskin.app](https://folderskin.app/community/) opens FolderSkin on that pack in Community
  and adds it, with the same progress and message as its Add button. A link to a pack Community
  doesn't have says so and suggests searching for it. The links are `folderskin://install?pack=<id>`,
  and FolderSkin ignores any other kind.
- **Official packs.** Packs the maintainer vouches for wear an Official badge in Community and
  when you look through them.
- **How often each pack is added.** Adding a pack from Community tells FolderSkin's community
  service the pack's id, and nothing else, so the gallery on folderskin.app can show how many
  times each pack has been added. The service counts an add once a day per network, and deletes
  the hash of the network it counted from when the day is over.
- For pack maintainers: `official.json` beside `packs/` in folderskin-community lists the official
  packs, and `index.json` now says when each pack was added and whether it is official, for the
  website. `head.json` lists the official packs too.

### Changed

- On Windows and Linux, opening FolderSkin while it's already open brings its window forward
  instead of starting a second copy.
- The pack guide and the pack terms open on [folderskin.app](https://folderskin.app/docs/),
  FolderSkin's new website.

## 0.1.5 - 2026-09-24

### Fixed

- **Painting with the local model no longer freezes the Mac.** As the picture was decoded, the
  model briefly used 23 GB of memory, enough to make even a 36 GB Mac stall for seconds while it
  made room. It now decodes the picture in tiles and peaks at 8 GB, with no difference to see,
  and finishes a few seconds sooner.
- **The model downloads faster.** Big files come down in pieces over eight connections at once
  instead of one, and a stopped download carries on with the pieces it still needs.
- **File pickers open sooner on a Mac.** The first one used to take a second to appear. Saving a
  chat or a key no longer holds up the window or a picker while the disk is busy.
- **The local model sets itself up on any Mac.** Setting it up on Apple Silicon used to stop and
  ask for uv to be installed first. Now it installs everything it needs, uv and Python included,
  in its own folder. A Mac fresh out of the box needs nothing else, and your own Python stays
  as it is. Removing the model removes all of it. On a Mac too old for the model (it needs
  macOS 14 or later), the settings say so before anything is downloaded.
- **Escape closes a filter panel and keeps your search.** In the library and in Community,
  Escape used to empty the search as well, and the skins that matched it went with it.
- **Carrying on with a stopped setup counts to the end.** Pressed straight after a stop, it could
  count against the old total and finish with the bar at 82%. It now waits to know what's left.

## 0.1.4 - 2026-09-24

### Added

- **Generate with AI is a chat.** Describe a folder, look at what comes back, ask for changes,
  and apply a result from the conversation. The chat has the window to itself until a folder is
  chosen, keeps its history across restarts (chats can be found, renamed and deleted), and shows
  what's happening while a picture is painted, with **Stop** when it's taking too long.
- **Paint on this computer, with no account or key.** Settings → AI Provider → Local Model sets up
  an open model that runs on your own machine: one download, which can be stopped and picked up
  again, and pictures made without sending anything anywhere.
- **Search every community pack.** Community searches all packs and their skins as you type, on
  this computer, and still answers while it refreshes or when you're offline, showing the packs
  from your last visit.
- **The Mac's folder or Windows'.** The folder panel switches every skin between the two folder
  looks, and the composer designs for whichever is chosen.
- **The composer grew up.** New designs start from a dialog, with the Mac's and Windows' own
  folders to start empty on. There's an icon library whose icons can be tried on the canvas in
  place, layers have names of their own, and a fill can cover the whole folder or just its front.
- **Settings has pages down the side**, a search that finds any setting, an accent colour, a
  setting for less motion, and licence profiles for the packs you share.
- **The `folderskin` command line.** Paint, theme a whole folder tree from its folder names, clean
  pictures up, and make and check packs from a terminal. It's released on its own, with install
  scripts for macOS, Linux and Windows.

### Changed

- **Community packs have a repository of their own.** They moved, with their history, from
  `community/` here to [folderskin-community](https://github.com/prajwal-svm/folderskin-community),
  and the app reads them from there. Nine packs arrived with the move: Everyday Folders,
  Subjects, AI Providers, Hollywood, Sound & Music, Cinema & Photography, Retro Travel Posters,
  Science & Space, and Money & Work.
- **Sharing a pack goes through GitHub.** Publishing forks folderskin-community, a small
  repository of packs rather than all of FolderSkin, and opens the pull request there. Sharing
  without GitHub is built but not on yet. The share dialog doesn't offer it until its service is.
- The sidebar folds to a rail, and the edges between the panels can be dragged.
- Tooltips, dropdowns and dialogs are the app's own everywhere: one dialog at a time, the focus
  kept inside it, Tab stopping once at a group, and Escape closing an open list first.

### Fixed

- Adding or updating a pack shows how far it has got, and a picture that arrives bigger than its
  pack says is refused as damaged.
- Community packs keep the same line endings on every computer, so a pack's version matches on
  Windows too.
- Chats that were waiting to be saved are saved when the window closes, and a new chat no longer
  starts with the last one's reference pictures.

## 0.1.3 - 2026-09-20

### Fixed

- **The library was empty until you clicked the window.** 0.1.2 paused every animation while the
  window was behind another, to stop a decorative border repainting for nobody. Skins arrive with
  an animation that starts them invisible, and pausing caught those too: a gallery first drawn
  while the window was not in front stayed blank (the counts said 59 and the shelf showed
  nothing) until the window was clicked. It hit hardest right after an update, which restarts
  the app behind whatever you were doing. Animations that never end still pause, but the ones
  things arrive with always finish.

## 0.1.2 - 2026-09-20

### Added

- **Share a pack straight to GitHub.** Sharing used to end with a folder on your desktop and a
  set of instructions for doing the GitHub part yourself. FolderSkin now signs you in with
  GitHub's device code (a short code, typed into a page, approved once), forks the repository
  if you can't push to it, and opens the pull request for you. Saving a folder is still there
  for anyone who would rather do it by hand. The sign-in also lives in Settings → Sharing.
- **[docs/PACK-TERMS.md](docs/PACK-TERMS.md)**: what a pack may and may not contain, in eighteen
  points you agree to before one goes up. The pull request records which version you agreed to.

### Changed

- **The share dialog is built around a pack holding several skins.** The skins are a grid of
  ticks rather than a single choice, so sharing one and sharing twenty is the same dialog, and
  you can add more to a pack you opened from one skin. What you are agreeing to runs the full
  width underneath, because the terms cover the whole pack, and the author comes from GitHub
  rather than being typed.
- **Windows: no system title bar.** The window is undecorated and its minimise, maximise and
  close buttons sit in the folder island, so the app no longer wears a grey caption strip the
  design has no room for. macOS and Linux are unchanged.
- Labels no longer trail off in an ellipsis anywhere in the app, and a link that opens a browser
  carries the same mark wherever it appears.

### Fixed

- **Windows: the folder panel shows a folder's real icon.** A folder dropped on the window
  showed the plain default folder however it actually looked, and applying a skin left that same
  plain folder on screen, so nothing seemed to have happened. The panel now draws the icon the
  folder's own `desktop.ini` names, as it has always done on macOS.
- **Windows: the folder itself changes as the skin is applied.** Applying a skin wrote
  everything correctly but the folder on screen kept its old icon until the view was refreshed
  by hand. Two causes, both needed fixing:
  - `SHChangeNotify` only ever named the folder. The view that draws a folder's icon is the one
    listing it (the Desktop, for a folder on the Desktop), so the parent is now told too.
  - The icon file had a fixed name, and Explorer caches an icon against the path it came from.
    It is now named after its contents (`folderskin-<hash>.ico`), so a different skin is a
    different path. Applying the same skin twice still resolves to the same name and rewrites
    one identical file. The icon file an earlier apply left is removed, and revert still
    recognises the `folderskin.ico` that earlier versions wrote.
- **Windows: a folder keeps the attributes it came with.** Telling Explorer to read a folder's
  `desktop.ini` means marking the folder read-only and system, and revert took both off again
  whether or not the folder had them to start with. What the folder was is written down when it
  is skinned and put back when it is reverted.
- **Windows: applying a skin no longer waits on the shell.** The pause that lets the shell take
  a change in before it is asked to redraw was spent on the thread the app was waiting for, so
  every apply and revert took 600 ms longer than the work did. It happens out of the way now.
- **Windows: reading a folder's icon could write past a buffer.** Asking GDI for the mask of an
  icon with no alpha channel (every 24-bit icon, which is what `imageres.dll` and anything old
  holds) had it write a two-entry colour table into room for one.
- **Windows: the installer wears FolderSkin's icon**, not the NSIS default.
- **The app no longer quits when something goes wrong.** Release builds aborted the process on
  any panic, so a fault while applying a skin closed the window with nothing said. Commands
  unwind instead, and a panic comes back as a message. It is also written to `panic.log` in the
  app's log folder, which a release build had no console to print to.
- **An invisible border was being animated.** The drop-target glow spins a conic gradient on
  every island, and it ran the whole time the app was open on elements nothing could see: about
  46% of a core and 130 MB of GPU layer buffers while the app sat idle. It turns only while
  something is dragged over the window now, animation pauses while the window is hidden or
  behind another, and gallery tiles decode only once they are in sight.

## 0.1.1 - 2026-09-19

### Added

- **Design your own**: a composer for making a skin yourself, offline. It starts from one of
  sixteen templates (plain, a colour, a label, an emoji, a tab label, two-tone, glass, tinted
  glass, stripes, gingham, polka dots, sunset, neon, a badge, a photo with a caption, a sticker).
  From there it takes:
  - any colour with transparency, and linear and radial gradients
  - text in seventeen font styles, with spacing, curves and an outline
  - emoji, thirteen shapes, and ten patterns including confetti and film grain
  - your pictures (from a file, your skins, a drop or the clipboard) with adjustments
  - shadows, glows, sticker edges, opacity and blend modes, on as many layers as you like, with
    undo

  The **Folder skeleton** switch shows the design on the folder or flat with the folder's edges,
  and it can be seen on a light, dark or colourful desktop and at the sizes Finder draws.
  **Free icon** makes the design the whole icon, any shape. **Save & apply** puts it on the chosen
  folder, **Edit design** opens a saved design again, and any other skin can be remixed. See
  [docs/COMPOSER.md](docs/COMPOSER.md).
- `folderskin-tools composer-layers` writes the folder template's layers the composer draws a
  design between.
- **Include subfolders**: a switch under the chosen folder puts the skin on that folder and every
  folder inside it, all levels down, and says how many that is before anything changes. Runs over
  more than ten folders ask first, with roughly the space the icons take (each folder keeps its
  own copy). A run shows how far it has got, can be stopped, and ends with what happened: how many
  folders changed, which couldn't be and why, with **Carry on** after a stop and **Try again** for
  failures. **Revert** takes off exactly what the run put on. With the switch on and no run to
  undo, **Remove custom icons** clears the whole tree after asking. Hidden folders, app bundles and
  other packages, symlinks and system locations are left alone, and a tree of more than 5,000
  folders is refused. The composer's **Save & apply** follows the same switch.

### Changed

- The composer's **Layers** and the settings below them are each opened and closed from their
  heading, and the bar between them is dragged (or nudged with the arrow keys) to share out the
  height. How they were left is remembered. A layer can be deleted from its own row, and
  **Delete all** clears the design, with **Undo** in the toast. A heading's buttons, like a row's,
  show when it is pointed at, and stay reachable from the keyboard.
- The sidebar's **Create** group holds **Design your own** and **Generate with AI**, and
  **Community** is under **Explore**.
- A pack can be shared from designs made in the composer too.
- A skin's ⋯ menu shows its name as a labelled field with a pencil, so it's clear it can be
  renamed there. A double click on a name in the gallery opens it ready to type over, as F2 does.
  Only your own skins can be renamed: a skin from a community pack keeps the name it was shared
  under, and shows its tags and details as before.
- Long names are cut short with an ellipsis everywhere they appear, with the full name on hover:
  in the folder panel, gallery, dialogs, toasts, buttons and the composer.
- Disabled buttons and switches show the not-allowed cursor.
- The browser stand-ins used by `pnpm dev` are left out of release builds, and the AI view loads
  the first time it's opened, which keeps the first screen's script under 500 kB.

### Fixed

- The emoji picker scrolled sideways. Every list, grid, panel and dialog in the app now shows a
  scrollbar only while the pointer is over it, instead of a few of them.
- Sliders showed the text cursor instead of the hand.
- **You're up to date** is now plain text with the same green tick as everywhere else, rather than
  green writing.
- On macOS, two icon changes at once (an apply starting while another was still being written)
  could garble each other's icon or fail. Changes now go one at a time.
- F2 on a skin opened its menu without putting the cursor in the name field.
- A dropdown lost the chevron drawn on it while the pointer was over it.
- Typing a number into a box applied a clamped value with every keystroke, so typing 50 into a
  field that allows 10 to 100 jumped to 10 and moved the design with it. It now applies what is
  already in range while you type, and clamps when you leave the box.
- A switched-on row, such as **Include subfolders**, showed nothing when hovered or focused, so
  there was no sign of where the keyboard was.
- A button's icon no longer shrinks to a sliver beside a long label.

## 0.1.0 - 2026-09-19

The first release.

### Added

- Apply a folder icon on macOS, Windows and Linux from one rendering path in
  `folderskin-core`, so the gallery preview and the icon written to disk are the same
  pixels. On macOS the Desktop and Finder show the new icon straight away, even when it
  replaces another.
- A first-launch welcome: five folders try on 26 skins, none of them twice and no two neighbours
  from one pack (paintings, pop-art portraits and marble statues, with a couple of plain folders),
  fold into one and land on the logo, whose **Let's go** arrow nudges until it's pressed. Then the
  community's packs are offered with Classic Art picked for you, going soft and fading out under
  frosted glass as they scroll down to the buttons. Each pack shows its progress, nothing can be
  skipped or undone while one is being added, and a pack that fails can be tried again or left for
  later from Community. It shows once. A click or a key skips the animation, and reduced motion
  shows its last frame straight away.
- FolderSkin ships no skins of its own: the library holds community packs, your own pictures
  and AI results, and an empty library points to all three.
- Use your own photo as a skin: drop a picture on the window, or pick one with the
  "your photo" button.
- An optional AI assistant that makes skins with your own API key for OpenAI, xAI,
  Recraft, Google, Black Forest Labs, Stability AI or Ideogram. Keys are encrypted on your
  computer (AES-256-GCM, tied to that computer) in a file only your account can read, so there
  are no keychain password prompts. See [docs/AI.md](docs/AI.md).
- Revert, which restores the operating system's default folder icon and removes the
  files FolderSkin wrote. A folder that already wears a custom icon when you pick it offers
  **Remove custom icon** straight away, and waits for you to try a skin on instead of doing it
  for you.
- Animated icons, adapted from lucide-animated, that play when their button is hovered or
  focused.
- Everything you add is saved: pictures you import and every AI result come back after a
  restart under **Yours**. Deleting one asks first.
- Tags on every skin. The tags in view become the filters along the top of the library, AI
  results are tagged with their style, and a skin's ⋯ menu renames it, edits its tags and shows
  how it was made.
- Filters and a sort order behind a button beside the search: favourites only, where a skin came
  from, its pack, its colours and whether it's light or dark (read from the picture itself), when
  it was added, and the AI model, author or licence behind it. Only the filters that can narrow
  what's in view are offered, each saying how many skins it would show, and the button counts the
  ones that are on. The search also finds a skin by its pack, its author or the idea behind an AI
  result.
- Community packs: free skins shared on GitHub under `community/packs/`, added from the
  Community view and filtered by tag. Share one skin or a pack of up to 50 from the app, which
  saves a folder ready for a pull request. The contract, its limits and the licences (CC0, CC BY
  4.0, MIT) are in [docs/PACKS.md](docs/PACKS.md). `folderskin-tools packs check` runs the same
  checks in CI, and a workflow publishes the list and previews.
- Settings: theme, AI keys, sharing defaults and where skins are saved, in one dialog. About
  opens from the version badge beside the logo, with GitHub in its corner (View Source), Report
  issues and Star project side by side, and a check for updates.
- Finished folder pictures on a flat magenta background, such as ones painted in Grok's or
  ChatGPT's chat from [docs/PROMPTS.md](docs/PROMPTS.md), are cut out and used as they are.
- A layout built around the folder: the library and the folder each sit on their own island,
  the folder tries skins on before anything is written, and every step (drag, drop, preview,
  apply, revert) has its own feedback. A different folder shows up as it is first, wearing its
  own icon, and then tries the chosen skin on.
- The AI assistant is a composer that moves out of the way once used. Results develop in
  place and can be tried on straight away, and provider settings live in a dialog.
- A translucent sidebar on macOS: the window sits on the system sidebar material, which
  follows the light/dark switch.
- Favourites, stored locally.
- The sidebar shows how many skins All skins, Yours and Favourites hold, and nothing for none.
- `folderskin-tools`, a workspace binary that makes, checks and indexes packs, renders any
  picture as the folder it makes, draws the template's safe areas, and applies or reverts an
  icon from a terminal. See [docs/SKINS.md](docs/SKINS.md).
- A Claude Code skill for making packs at
  [.claude/skills/folderskin-skins/SKILL.md](.claude/skills/folderskin-skins/SKILL.md).
- `folderskin-tools packs make` turns a folder of pictures, such as renders from an image model,
  into a community pack: finished folders on magenta or transparency are cut out and saved as
  WebP, everything else as artwork, each within 400 KB. See [docs/PACKS.md](docs/PACKS.md).
- A pack is added whole or not at all: its pictures download four at a time and are all checked,
  then saved in one step, so a dropped connection, a full disk or a crash never leaves half a
  pack, and files a crash left behind are cleared on a later launch. Adding one reports its
  progress, and its skins keep the pack's order in the library. See
  [docs/PACKS.md](docs/PACKS.md).
- A Classic Art community pack: sixteen public-domain paintings, from the Mona Lisa to
  Composition VIII, each painted onto a folder.
- A Soft Rainbow community pack: ten pastel folders, from Lemon Chiffon to Celadon.
- A Scientists - Pop Art community pack: 42 scientists as comic-book folders, from Archimedes to
  Stephen Hawking, in the order they were born.
- A Greek Art community pack: 15 marble statues and temples as folders, from Open Arms and the
  Parthenon to Poseidon in the Clouds.
- Community opens on a gallery of cards with four of each pack's folders, with a list a click
  away, and a pack you've added wears a green tick by its name. **View** opens a pack to look
  through all of its skins before adding it. One looked through in the last week opens straight
  away from a copy kept on this computer, drawn again whenever the pack changes. **Refresh**
  reads the list from GitHub again, and a pack that changed since you added it offers
  **Update**.
- `packs make --flat-backdrop` for renders whose magenta drifted to pink or raspberry: it
  removes each picture's own flat background where it reaches the edge, drop shadow included,
  and splits the edge pixels back into painting and background so no pink rim is left. On a
  plain grey or black background it keeps to that background's own noise and never grows
  upward, so dark clothes and ink lines on the folder's edge stay.
- The AI providers' own logos (from lobe-icons) on their key tiles and on the studio's model
  button, and animated icons on the appearance choices and the About links. The Settings tabs
  are centred.
- Installers for macOS (one universal app, signed and notarized), Windows, and Linux on both
  x86_64 and ARM64, built as a draft release from a tag and published by hand once tried. See
  [docs/RELEASING.md](docs/RELEASING.md).
- FolderSkin updates itself. A few seconds after it opens it looks for a newer release on
  GitHub. If there is one it shows what changed and, on **Update and restart**, downloads it,
  checks its signature against the key built into the app, installs it and restarts. About and
  Settings → About check on request, and the version badge wears a dot while an update waits.
- A release build behaves like an app, not a web page: no right-click menu, no web inspector,
  and the reload and inspector shortcuts do nothing. Development builds keep them.

### Notes

- No accounts, no paywall, no telemetry. The network is used only by the optional AI
  assistant, which calls the provider you pick directly, by Community and the first-launch
  welcome, which read the shared packs from GitHub, and by the update check, which reads the
  newest release's `latest.json` from GitHub when the app opens.
- The macOS app is 8.8 MB installed. The DMG and the Windows and Linux packages have not been
  measured yet.
