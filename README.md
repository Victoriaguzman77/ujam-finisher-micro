<h1 align="center">Ujam Finisher Micro - Preset Macro Effects Processor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Ujam Finisher Micro - audio finisher plugin, macro effects processor, preset driven audio shaping, VST3 effect</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ujam Finisher Micro on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📀 Get Started on Windows</h2>

<p align="center">
  <a href="https://victoriaguzman77.github.io/ujam-finisher-micro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a macro assign menu on the Finisher knob so any two parameters can be mapped to the main dial.
* Fixed preset recall restoring the wrong mix amount when switching snapshots inside the plugin window.
* Improved offline render speed by roughly 18 percent on multi-core machines in both VST3 and standalone builds.
* Removed the legacy 32-bit installer from the download package to simplify driver and plugin path registration.
* Updated the bundled factory preset library with 24 new variations in the Drums and Vocals banks.

## Recent releases

| Version | Date | Highlights |
|---------|------|------------|
| 2.4.0 | 2026-02-10 | Macro assign menu, faster offline render, 24 new presets |
| 2.3.1 | 2025-11-24 | Snapshot mix recall fix, preset browser scroll fix |
| 2.3.0 | 2025-09-15 | Snapshot system, expanded Finisher knob range |
| 2.2.2 | 2025-06-30 | Audio dropout fix on low buffer sizes, path cleanup |
| 2.2.0 | 2025-04-08 | Standalone mode, new Modulations bank, UI scaling |

## Core features

* Shapes incoming audio with preset-driven Finisher chains and a single macro control.
* Ships with curated preset banks covering drums, vocals, keys, bass, and full mixes.
* Provides adjustable mix, tone, and character knobs alongside the main Finisher dial.
* Supports VST3 hosting in common Windows digital audio workstations and a standalone mode.
* Stores user tweaks as snapshots that can be recalled per project without overwriting factory presets.
* Includes a bypass and A/B compare switch for checking processed and dry signal quickly.
* Scales its interface for high DPI displays and smaller laptop screens.
​
## Migration from previous versions

Version 2.4 keeps the 2.3 preset file format and snapshot layout, so existing sessions open without conversion. The main difference is that the 32-bit installer is gone, meaning older 32-bit hosts must switch to the 64-bit plugin, and macro assignments made in custom snapshots are now stored in the preset itself rather than a separate settings file.

Before upgrading, open the plugin in your host and export any custom presets from the preset browser menu, or copy the folder at `Documents\Ujam\Finisher Micro\Presets` to a backup location. Then run the 2.4 installer, confirm the VST3 path points to your plugin folder, and re-import the saved presets through the browser's Load menu.
​
## FAQ

### Can I move a Finisher Micro preset from one Windows machine to another?

Yes. Copy the JSON preset file from the Presets folder under Documents, paste it into the same folder on the second machine, and it appears in the browser after a rescan.

### Does the standalone mode record audio to disk?

No. The standalone build is for auditioning presets against a live input or a loaded audio file, and it does not include a recorder or export function.

### What happens to my snapshots when I open an old project?

Snapshots load with the project as before. Snapshots created in 2.4 also carry their macro assignments, while 2.3 snapshots fall back to default knob mapping until edited.

### Why does the Finisher knob move on its own after a preset change?

Some presets use animated macro modulation. Switch the Modulations slot to off in the preset panel, or load a preset from a bank that does not animate the main dial.

## Notes

Ujam Finisher Micro is a product of Ujam. Windows is a trademark of Microsoft Corporation. Plugin formats, host compatibility, and preset behavior are defined by Ujam's documentation and the host application in use.

<!-- m:fde4869292 -->
