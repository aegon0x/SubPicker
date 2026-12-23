<div align="center">

<img src="docs/logo.png" width="96" alt="SubPicker logo">

# SubPicker

**Collect, pick, sync and mux subtitles on Windows.**

SubPicker puts the subtitles from several streaming providers side by side, picks the best track for each language, puts the tracks in MKVToolNix order with the right names and flags, and writes them into one Matroska subtitle file (MKS).

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?style=flat-square)
![Language](https://img.shields.io/badge/language-Rust-B7410E?style=flat-square)
![UI](https://img.shields.io/badge/UI-egui-2dd4bf?style=flat-square)

[**Download the latest release**](../../releases/latest)

<img src="docs/pick.png" alt="Pick subtitles" width="900">

</div>

## Contents

- [Overview](#overview)
- [Workflow](#workflow)
- [Features](#features)
  - [Download](#1-download)
  - [Pick subtitles](#2-pick-subtitles)
  - [Extract from MKV](#3-extract-from-mkv)
  - [Track order](#4-track-order)
  - [Source tags](#5-source-tags)
  - [Sync](#6-sync)
  - [Export](#7-export)
  - [Themes](#8-themes)
- [Installation](#installation)
- [Requirements](#requirements)
- [Settings](#settings)
- [Privacy and security](#privacy-and-security)
- [Building from source](#building-from-source)
- [FAQ](#faq)

## Overview

The subtitles for one film are usually spread over several releases, one per provider (iTunes, Netflix, Amazon, HBO Max, Disney+ and so on). Each has its own set of languages, SDH versions and forced tracks. Merging them by hand means comparing folders, renaming files, and setting language codes, names and flags one track at a time before MKVToolNix gets the order right.

SubPicker does all of that in one window:

| Step | What SubPicker does |
|---|---|
| Collect | Downloads subtitle folders from your subtitle site, opens local folders or MKS files, or extracts the tracks from an MKV. |
| Select | Groups every subtitle by language and provider and picks the best one per language from your provider order. |
| Arrange | Sorts the tracks the way MKVToolNix lists them and fills in language codes, track names and the SDH, forced and default flags. |
| Synchronize | Fixes timing against a video, an audio track or a correctly timed subtitle, using alass or ffsubsync. |
| Export | Writes one MKS with every track, name, flag, delay and Source tag, or copies plain subtitle files. |

Version 3 is a rewrite in Rust. It is a single 6 MB exe with no runtime to install, it starts instantly, and it has a new interface with 14 colour themes.

## Workflow

1. Get the subtitles. Search your subtitle site on the **Download** tab, open a folder or an MKS file with **Open folder / MKS…**, or pull tracks out of an MKV with **From MKV…**. You can also drop files, folders or an MKV onto the window.
2. Choose the tracks. On **Pick subtitles**, set your provider order and tick the files you want. **Auto-select by priority** does it in one click.
3. Check the result. On **Track order**, review the order, language codes, names, flags, delays and Source tags, and edit anything in place.
4. Sync if needed. Click **Sync…**, choose a reference and sync the ticked tracks.
5. Export. Pick **MKS** or **SRT files** in the export bar and click the button on the right (**Create MKS · 46 tracks**, for example).

## Features

### 1. Download

Search a [copyparty](https://github.com/9001/copyparty) subtitle site and download whole subtitle folders.

- Search by TMDB id (`1698863`), IMDb id (`tt1234567`) or title.
- Results are grouped by title. Each folder shows its file count, size and location on the site.
- Click **▶** on a folder to open its provider folders, and again on a provider to list every file with its language, SDH or FORCED marker and size.
- Tick the folders you need and click **Download & extract**. SubPicker downloads them, unpacks every archive with 7-Zip or WinRAR (archives inside archives too) and loads the result into Pick subtitles.
- The last **Download to** folder is remembered.
- Provider codes it hasn't seen before are learned from the site's folder names (`BB` becomes *Blockbuster*, for example), so they get the right name from then on.

### 2. Pick subtitles

Every subtitle in the current folder, grouped by language, one row per file.

- The side panel lists every provider found. The first one is the primary provider (iTunes by default). Press and hold a provider and drag it to change the order. Double-click a provider to show only its files.
- Languages the primary provider doesn't have are shown in orange, with the providers that do have them in the same row.
- Filter by *All languages*, *Missing from primary* or *Only in primary*. Sort the list by *Missing first* or by *MKV order* (English first, then A to Z).
- **Auto-select by priority** takes every variant (region, SDH, forced) from the highest provider that has it, so a zh-Hant-HK track or an es-ES SDH track that only a lower provider offers still gets ticked. Forced subtitles are pre-selected only for English. **Select none** clears everything, and **Expand** and **Collapse** open or close all languages. Click a file to tick it, or tick a language row to select all of its files.
- SDH and forced tracks are detected from the subtitle text, not only from the file name, and marked **auto**:
  - A file counts as SDH when at least 8 % of its lines (and at least 20 lines) contain sound descriptions such as `[door slams]` or `(sighs)`, or speaker labels such as `JOHN:`. Music notes, Japanese furigana such as `芥子(けし)` and translated on-screen signs don't count.
  - A track is treated as forced when it has fewer than 20 % of the median line count in that folder.
  - For PGS (`.sup`) image subtitles, the forced flag stored in the file is used.
- When a file name has no language, SubPicker detects it from the subtitle text and shows it in blue on both pages, so you can check it. It knows about 70 languages, including Simplified and Traditional Chinese and Malay versus Indonesian, but not regions such as `pt-BR` or `fr-CA`. A short or mixed file stays Unknown. Set the right code in the LANG CODE column if a guess is wrong. In a file name, `hi` always means Hindi.
- Netflix subtitles for the dubbed audio, such as `es-419[es-419_dub].srt`, are read as their language with a **DUB** mark. They get the track name *Dubbed* and aren't ticked by **Auto-select**; tick them by hand if you need them.
- Add more with **Add subtitle files…**, **From MKV…**, or by dropping `.srt`, `.ass`, `.ssa`, `.vtt` or `.sup` files, folders or an MKV onto the window.
- **Open folder / MKS…** opens either one. Pick an `.mks` to load just its subtitle tracks (they are extracted once into a folder named after it), or choose a folder to load only that folder's own subtitle files. Dropping an `.mks` on the window works too.
- Paths longer than 260 characters work everywhere, including in MKVToolNix, 7-Zip, alass and ffsubsync.
- Double-click a file to open it in its default program.

### 3. Extract from MKV

Pull subtitle tracks out of an MKV or MKS with mkvextract.

- Each track gets a row with its language, name, codec, line count (or image count for PGS), size and DEFAULT, FORCED or SDH badges.
- **All** and **None** buttons for quick selection.
- **Save to** is an editable path, with **Browse…**, **Next to MKV** (a new folder named after the file) and **Open folder**. When a folder is already open, it is the default.
- The extracted tracks are added to the folder you have open, next to what is already there. Your edits and track order stay as they are. Tracks saved somewhere else are copied in. With nothing open, SubPicker opens the folder they were saved to.

<div align="center"><img src="docs/extract.png" alt="Extract subtitle tracks from an MKV" width="640"></div>

### 4. Track order

The tracks exactly as they will be exported. Every column can be changed.

| Column | Description |
|---|---|
| # | Position in the output file. |
| SYNC | Whether the track is included in the next sync. Click the header to tick all. |
| LANG CODE | BCP 47 language code (`en`, `pt-BR`, `zh-Hant`, `es-419` …). Editable. |
| LANGUAGE | Language name, for reference. |
| TRACK NAME | The name players show. Filled in automatically, editable. |
| SDH / FORCED / DEFAULT | The Matroska hearing impaired, forced display and default track flags. Click to toggle. |
| DELAY | A time shift in milliseconds, applied at export. |
| SOURCE TAG | Free text or the path to a tags XML (see [Source tags](#5-source-tags)). |
| PROVIDER / FILE | Where the track came from. Double-click to open the file. |

- **Auto sort** puts English first and the other languages A to Z. Regional variants follow a fixed order: Castilian before Latin American Spanish, European before Brazilian Portuguese, Metropolitan, Canadian, Belgian and Swiss French, then Simplified, Singapore, Traditional, Hong Kong and Taiwan Chinese, and so on. The normal, SDH and forced versions of a language stay together.
- Names such as *SDH*, *Forced*, *European*, *Brazilian*, *Latin American*, *Canadian*, *Traditional* or *Alternate* come from the language code and flags. Languages that don't need a name, such as Serbian Latin and Cyrillic, are left empty.
- Double-click a cell to edit it. Enter saves and Esc cancels. Edited cells turn yellow, and **Reset edits** brings back the automatic values and the automatic order.
- Drag a row to move it. Select several rows with Ctrl or Shift and they move together.
- **Undo** and **Redo** (Ctrl+Z, Ctrl+Y) cover edits, moves, ticks, removed tracks and resets.
- Right-click the selected rows to copy a cell, tick SYNC for only those rows, set a delay, type a Source text, use the provider as the Source (for example *iTunes WEB-DL*), or remove them from the list (Del). Removing a track never touches the file on disk.

<div align="center"><img src="docs/track-order.png" alt="Track order" width="900"></div>

### 5. Source tags

A Source tag is a Matroska tag that records where a subtitle came from, such as *iTunes WEB-DL* or *Netflix*. SubPicker can add one to each track in three ways.

#### a) From a tags folder

Keep one XML per provider in a folder, named after the provider code used in the subtitle file names:

```
D:\TAGS\
├─ iT Source Tag.xml       → used for  Movie.2024.iT.WEB.en.srt
├─ NF Source Tag.xml       → used for  Movie.2024.NF.WEB-DL.fr.srt
├─ AMZN Source Tag.xml     → used for  Movie.2024.AMZN.WEBRip.de.srt
└─ HMAX Source Tag.xml     → used for  Movie.2024.HMAX.WEB.es.srt
```

Set the folder in **Settings → Source tags → Tags folder**. Every track whose file name contains a matching code gets that XML. Any code works, and so does the provider's name (`PLYR` or `Player`). Blu-ray subtitles never get a tag on their own, because discs differ from release to release: check which one it is, then add the tag yourself.

While you type in a SOURCE TAG cell, SubPicker lists the XML files in the tags folder whose names match (`arr` finds `Arrow USA Source Tag.xml`). Click one, or use the arrow keys and Enter. If you just keep typing and press Enter, your text becomes the tag. The **…** button browses for a file anywhere. New and renamed files in the folder are picked up when you come back to SubPicker or open Track order, or right away with **Scan**. The table lists each code with its XML; use **+ Add new…**, **Change…** or **Remove** to edit it by hand. A red row means its XML file is gone.

#### b) Typed by hand

You don't need an XML at all. Type any text into the SOURCE TAG cell, such as `iTunes WEB-DL`, or use *right-click → Source text* to set it on many tracks at once. At export SubPicker writes a valid Matroska tags file for you:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<Tags>
  <Tag>
    <Targets />
    <Simple>
      <Name>Source</Name>
      <String>iTunes WEB-DL</String>
    </Simple>
  </Tag>
</Tags>
```

#### c) From the provider name or an existing XML

*Right-click → Use provider as Source* fills in the provider and release type (for example *iTunes WEB-DL*). The **…** button in the SOURCE TAG cell attaches a tags file you already have, to all selected rows if the row is one of them.

### 6. Sync

Fix subtitle timing before exporting.

- Choose the reference **From PC** (a video such as `.mkv`, `.mp4` or `.m2ts`, an audio track such as `.dts`, `.thd`, `.ac3`, `.eac3`, `.flac`, `.wav` or `.opus`, or a correctly timed subtitle) or pick **A track in this list**, for example the iTunes English track.
- Sync with [alass](https://github.com/kaegi/alass) or [ffsubsync](https://github.com/smacke/ffsubsync). When alass can't read the reference (raw DTS, DTS-HD MA or TrueHD streams have no stored duration; WebVTT and files without audio don't work either), SubPicker switches to ffsubsync for that run and says why in the log.
- **Batch sync** runs every track in one pass through `batchSync.py`. **Single file** syncs each track on its own and shows its result.
- The output of alass, ffsubsync or batchSync.py appears line by line while it runs.
- Afterwards SubPicker compares each synced copy with its original and lists how far it moved: `-9.998 s`, `split into 3 parts: …`, or `-10.420 s at the start → -12.105 s at the end (speed changed)`.
- The SYNC column decides which tracks are synced. Selecting rows doesn't change it.
- Synced copies go into a `Synced` folder and the originals are never touched. Synced tracks are marked **⟳**, and *Undo sync* switches back to the original.
- PGS image subtitles are skipped. Use the DELAY column to shift them.

<div align="center"><img src="docs/sync.png" alt="Sync subtitles" width="640"></div>

### 7. Export

- MKS writes a single Matroska subtitle file with mkvmerge, with every track in order and its language, name, flags, delay and Source tag.
- SRT files copies the selected files, optionally numbered in track order (`01.`, `02.` …), with delays applied. PGS files are shifted too.
- When you opened a folder yourself, the export goes into that folder. Downloaded subtitles go to the last export folder you used. **Browse…** picks somewhere else.

### 8. Themes

Click the palette button in the top bar for a quick list, or open **Settings → Themes** for previews. A theme applies as soon as you click it and is remembered for next time.

There are 14: Midnight teal (the default), Charcoal, Catppuccin Mocha, Cappuccino, Violet night, Nord, Dracula, Tokyo Night, Gruvbox, Rosé Pine, Forest, Ocean, Crimson and Latte, a light theme. The logo in the top bar takes on each theme's colours.

<div align="center"><img src="docs/themes.png" alt="Theme picker in Settings" width="640"></div>

<div align="center"><img src="docs/theme-gallery.png" alt="Midnight teal, Cappuccino, Latte and Gruvbox" width="900"></div>

## Installation

1. Download `SubPicker-3.2.0.zip` from the [latest release](../../releases/latest) and unzip it.
2. You get a `SubPicker` folder with `SubPicker.exe` inside. Keep the folder wherever you like (for example `D:\SubPicker`) and run the exe from there. There is no installer, and your settings stay inside that folder.
3. Open Settings (the gear in the top right) once, enter your subtitle site address and login, and check the tool paths. Most of them are found automatically.

## Requirements

| Component | Used for | Found automatically |
|---|---|:---:|
| Windows 10 or 11 | | |
| [MKVToolNix](https://mkvtoolnix.download/) | MKS export, extracting from MKV | Yes |
| [7-Zip](https://www.7-zip.org/) or WinRAR | Unpacking downloads | Yes |
| [alass](https://github.com/kaegi/alass) and/or [ffsubsync](https://github.com/smacke/ffsubsync) | Sync | If on PATH |
| Python with `batchSync.py` | Batch sync (optional) | If next to the exe |

You only need the tools for the features you use. Anything that isn't found can be set in Settings. The app itself needs nothing extra: no .NET, no Visual C++ runtime.

## Settings

| Tab | Options |
|---|---|
| General | Paths to mkvextract (mkvmerge is taken from the same folder), batchSync.py, alass, ffsubsync, 7-Zip and WinRAR, each with a ✔ or ✘. **Auto-detect tools** fills them in again. The default sync tool (alass or ffsubsync). Also the subtitle site URL, username and password, and the default download folder. |
| Source tags | The tags folder and the table of provider codes and their XML files. |
| Themes | The colour theme. |

## Privacy and security

- Settings are kept in `settings.json` next to `SubPicker.exe`. Nothing goes into the registry or your user profile, so the app is portable.
- The site password is encrypted with Windows DPAPI, so only your Windows account can read it.
- A new copy of `SubPicker.exe` starts with empty settings. To share the app, share the exe only, never your `settings.json`.
- SubPicker only connects to the subtitle site you set up.

## Building from source

You need stable [Rust](https://rustup.rs/). The release build uses the `x86_64-pc-windows-gnu` toolchain with a MinGW-w64 gcc such as [WinLibs](https://winlibs.com/); the MSVC toolchain works as well.

```powershell
cargo build --release
```

The result is one file, `target\release\SubPicker.exe`, with the icon, manifest and version info built in.

```
src/
├─ main.rs       Window setup
├─ app.rs        Main window: top bar, tabs, export bar, drag and drop
├─ pages.rs      Download, Pick subtitles and Track order pages
├─ dialogs.rs    Settings, MKV extraction, sync, export
├─ core.rs       Subtitle parsing, SDH / forced / PGS detection, languages, track names, providers
├─ services.rs   Settings, tool detection, processes, subtitle site client, archives
├─ theme.rs      Themes, fonts and the custom widgets
├─ win.rs        Native Windows dialogs and helpers
└─ shot.rs       Screenshot hook used for testing (only active when SUBPICKER_SHOT_DIR is set)
res/
├─ make_logo.py  Draws the icon and the per-theme logos
└─ themes.py     Theme colours
```

## FAQ

<details>
<summary><b>Does SubPicker need anything installed?</b></summary>

No. The exe runs on any Windows 10 or 11 PC. External tools (MKVToolNix, 7-Zip, alass, ffsubsync) are only needed for the features that use them.
</details>

<details>
<summary><b>Why is a track named "European" or "Latin American"?</b></summary>

The name comes from the regional language code: `pt-PT` is *European*, `pt-BR` *Brazilian*, `es-419` *Latin American*, `fr-CA` *Canadian*, `zh-Hant` *Traditional*. You can change any name in the TRACK NAME column.
</details>

<details>
<summary><b>Why is a Source tag row red in Settings?</b></summary>

Its XML file no longer exists. Point it to a new file with **Change…** or delete the row with **Remove**.
</details>

<details>
<summary><b>Why did the sync switch from alass to ffsubsync?</b></summary>

alass can't use some references, such as raw DTS or TrueHD audio (no stored duration) and WebVTT subtitles. SubPicker uses ffsubsync for those and writes the reason in the sync log. A DTS track inside an `.mka` or `.mkv` works with alass.
</details>

<details>
<summary><b>Where are my settings stored?</b></summary>

In `settings.json`, in the same folder as `SubPicker.exe`. Delete it to go back to the defaults.
</details>

<details>
<summary><b>What happened to the C# version?</b></summary>

Version 3.0.0 replaces it. The C# source is still in this repository's history, and the 2.x releases are still on the releases page.
</details>
