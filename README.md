<h1 align="center">Image Line FL Studio 21 Producer Edition - Beat Sequencing and Audio Mixing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Image Line FL Studio 21 Producer Edition - piano roll, step sequencer, multitrack mixing, VST3 plug-in host</i></p>

<p align="center"><img src="./assets/cover.png" alt="Image Line FL Studio 21 Producer Edition on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://open-git45.github.io/image-line-fl-studio-21-producer-edition/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a redesigned Mixer track routing panel so insert chains can be reordered by drag and drop, with the routing matrix remembering its expanded state per project.
* Fixed an audio dropout on the Playlist when both Retrograde and Align Tracks to Bar were enabled on a selection containing automation clips.
* Improved Piano Roll note drawing latency by about 15 percent on dense patterns with more than 4000 notes, measured on the DirectSound and ASIO drivers.
* Removed the legacy 32-bit VST2 wrapper from the Pickers, so only 64-bit VST2 and VST3 plug-ins scan on a fresh install.
* Updated the bundled Fruity Parametric EQ 2 to build 21.8, which adds a spectrum analyzer averaging slider and a smoother frequency drag curve.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 21.7.0 | 2025-06-18 | Mixer routing redesign, parameter clipboard, EQ 2 update |
| 21.6.2 | 2025-04-09 | Playlist automation fix, faster pattern undo, MIDI import |
| 21.6.1 | 2025-02-21 | Plug-in scan fixes, installer cleanup, Stem separation stability |
| 21.6.0 | 2025-01-14 | Stem separation in the Sampler, tempo detection, browser search |
| 21.5.3 | 2024-11-06 | Piano Roll zoom snapping, export dialog fixes, ASIO recovery |
​
## Core features

* Step sequencer with per-channel swing, pattern length override and note color by velocity.
* Piano Roll with note pitch and time tools, stamp, strum, arpeggiator and scale highlighting.
* Playlist arrangement with audio clips, pattern clips, automation clips and track level snap.
* Mixer with 125 insert tracks, send buses, per-track effects chains and an internal sidechain source picker.
* Multitrack audio recording through the Mixer, with disk recording folder configurable per project.
* Support for 64-bit VST2, VST3 and FL native plug-ins in the channel rack and mixer inserts.
* Export to WAV, MP3, OGG, FLAC and MIDI from the File menu, with optional per-track split.
* Project support for saving and reopening groups of channels and effects as a single library item in the Browser.

## Migration from previous versions

Projects saved in FL Studio 20 and earlier open in FL Studio 21, but the channel rack and browser layout have moved to the new Dock, so custom browser folder trees need a manual adjustment after the first open. The 32-bit VST2 wrapper is no longer shipped, and the installer writes projects to the Documents folder (`C:\Users\<name>\Documents\Image-Line\FL Studio\Projects`) instead of the legacy Program Files path. Fruity plug-ins present in FL Studio 20 are still installed, but any third-party 32-bit plug-ins will not load and must be replaced or bridged.

Before upgrading, export a channel and effects preset dump from every project you need and copy your sound libraries, sample folders and plug-in presets to a backup drive. Run the FL Studio 21.7.0 installer, let it complete the plug-in scan, then import your saved folder list through Options, File settings, Browse extra search folders. Verify each plug-in loads and reassign any 32-bit replacements before reopening client projects.

## FAQ

### Can FL Studio 21 open projects made in FL Studio 12 through 20?
Yes. The installer keeps the older formats readable, and File, Open lists .flp files from all versions back to FL Studio 12. Channel routing, patterns and automation convert on load, but custom mixer layouts and browser folder sets must be reapplied after opening.
​
### Where does FL Studio 21 store projects and recordings by default?
Projects go to `Documents\Image-Line\FL Studio\Projects`, exported audio to `Documents\Image-Line\FL Studio\Exported Audio`, and disk recordings to the path set in Options, File settings. Each is changeable there and the setting is stored in the user config file, not in the project.

### Does the FL Studio 21 installer remove FL Studio 20?
No. The installer adds FL Studio 21 alongside the previous version, and both share the same Documents folder for projects and presets. You can keep FL Studio 20 for old plug-in sessions and remove it later from Settings, Apps, without affecting the new install.

### How do I get Stem separation to work on an audio clip?
Drag the clip into the Sampler channel, open the channel wrapper and select Tools, Stem separation. The feature writes four mono/stereo stems into the project folder and requires a 64-bit Windows 10 build 1909 or later with the CPU stem model downloaded once from the plug-in manager.

## Notes

FL Studio, Fruity Loops, Image-Line and Producer Edition are trademarks of Image Line Software BV. Windows is a trademark of Microsoft Corporation. This page is an independent release-notes reference and is not affiliated with or endorsed by Image Line Software BV.

<!-- m:52eafaa033 -->

