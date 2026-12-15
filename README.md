<h1 align="center">Ujam Symphonic Elements Striiiings - Orchestral String Ensemble Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat&labelColor=24292e" alt="Version v1.0"></p>
​
<p align="center"><i>Ujam Symphonic Elements Striiiings - orchestral string plugin, ensemble articulations, bow attack shaping, section mixing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ujam Symphonic Elements Striiiings on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Setup Button</h2>

<p align="center">
  <a href="https://johnsonandres.github.io/ujam-symphonic-elements-striiiings/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a bow attack shaping curve editor to the Articulation panel with per-section start offset and bow noise amount.
* Fixed a bug where loading a saved ensemble preset for sessions with more than three sections reset the Celli balance slider to zero.
* Improved streaming performance so first-note latency drops by roughly 40 percent on libraries stored on external USB drives.
* Rebuit the section mixer meters to read peak levels in dBFS and added a solo-in-place toggle for each section.
* Removed the legacy 32-bit VST2 build, which is no longer installed alongside the VST3 and AU packages.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Bow attack curve editor, faster streaming, solo in place |
| 2026.1 | 2026-01-09 | Section mixer dBFS meters, preset load fix |
| 2025.4 | 2025-11-14 | Legato transitions rework, key range editor |
| 2025.3 | 2025-09-03 | VST3 default install, AU packaging, library indexer |
| 2025.2 | 2025-06-20 | Ensemble divisi control, articulation search field |

## Core features
​
* Ensemble articulations covering sustains, spiccato, staccato, tremolo, pizzicato and sforzando across five string sections.
* Bow attack shaping with independent controls for attack time, bow noise and softness per section.
* Section mixing panel with volume, pan, reverb send and width controls for Violins, Violas, Celli and Basses.
* Articulation keyswitch mapping editable in the Articulation panel and saved per preset.
* Built-in room and hall reverb with convolution impulse selection and wet/dry mix.
* Library indexer that scans Kontakt-free content folders and rebuilds its index on demand.
* MIDI learn for all mixer and articulation parameters, mapped into the host plugin wrapper.
* VST3 and AU plugin wrappers with 64-bit processing and sample rates up to 192 kHz.

## Migration from previous versions

Version 2026.2 changes how presets store bow attack data: the per-section curve is now a separate block inside the `.sjp` preset file. Presets saved in 2025.x still load, but any custom attack shaping reverts to the default linear curve until you re-save the preset, and the 32-bit VST2 component is no longer installed. Library folder locations and articulation keyswitch maps are unchanged.
​
Before upgrading, back up the preset folder at `C:\Users\<username>\Documents\Ujam\Striiiings\Presets` and export any custom keyswitch maps from the Articulation panel. Install 2026.2 over the existing version, then open each saved preset once and re-save it so the attack curve data is written in the new format. If your host still lists an old VST2 entry, rescan plugins after installation.

## FAQ

### Can I load presets made in the previous major version?

Yes. Files saved in 2025.x open in 2026.2 without conversion. Custom bow attack shaping is not carried over and must be reapplied and saved again.

### Does the plugin need the original sample library installed separately?

No. Installation places the string content into the shared Ujam content folder and the indexer registers it automatically on first launch of the plugin.
​
### How do I move my custom keyswitch maps to another Windows machine?

Export the map from the Articulation panel to a file, copy it to the target machine, and import it from the same panel. The exported file is portable between hosts.

### Can I run multiple instances for separate string sections?

Yes. Each instance holds its own section selection and mixer state, so splitting violins and celli across two instances works and presets load independently per instance.

## Notes

Ujam, Symphonic Elements and Striiiings are trademarks of UJAM Music Technology GmbH. Windows is a trademark of Microsoft Corporation. Plugin formats and host compatibility are governed by the vendor's current release documentation.

<!-- m:485bd731d2 -->
