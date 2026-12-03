<h1 align="center">Heavyocity Novo - Cinematic String Instrument on Windows 10/11</h1>

<p align="center"><i>Heavyocity Novo is a sample-based virtual instrument that combines traditional string ensembles with granular sound design tools. Composers for film, television, and games use it to build evolving textures and hybrid string beds without leaving their DAW. It ships with an arpeggiator, a built-in effects rack, and a preset browser tuned for scoring sessions.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Heavyocity Novo on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://long-graham.github.io/heavyocity-novo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Heavyocity Novo

Heavyocity Novo is a virtual instrument plugin from Heavyocity that runs inside a digital audio workstation on Windows. It pairs a recorded string ensemble with a granular engine, so the same patch can play a natural sustained chord or stretch a single bow stroke into a slow-moving cloud of sound. Where most orchestral libraries give you one clean performance and stop there, Novo lets you blend the two layers, morph between them, and arpeggiate the result.

The instrument was built for scoring work where strings need to sit under dialogue or drive a cue without sounding like a stock patch. On Windows it loads as a VST3 or standalone application, reads its samples from a library you install once, and saves your edits as presets that live alongside your project files. It is a quick one-click "save as" into a folder, not a separate export routine.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1809 or later) | Windows 11 (64-bit, latest build) |
| CPU | Quad-core Intel or AMD, 2.5 GHz | Six-core or higher, 3.5 GHz |
| RAM | 8 GB | 16 GB or more |
| Storage | 25 GB free for the sample library | 60 GB free on an SSD |
| Host | A VST3-compatible DAW or the standalone app | A DAW with sidechain and multichannel support |
| Audio | Any ASIO-capable interface | An interface with 256-sample or lower buffer |

## What It Does

* Layers a recorded string ensemble with a granular synthesis layer that stretches and reshapes the same source samples.
* Runs a step arpeggiator that can be driven by tempo and synced to the host clock.
* Applies a built-in effects rack with reverb, delay, saturation, and filtering without needing external plugins.
* Browsers presets by category and lets you audition patches without loading them into a track first.
* Maps performance controls such as mod wheel and expression to the granular and ensemble layers separately.
* Saves user patches and multis to disk so a sound design session can be recalled later.

## Why It's Useful

A composer working on a tense scene often needs a string sound that holds still and breathes at the same time. A normal sustain patch goes static after a few seconds; a granular pad loses the bow and rosin character that makes strings feel real. Novo's two layers let you keep the ensemble attack and smear the tail, which is hard to fake with a reverb send alone.

When a cue has to change tempo or intensity under a cut, the arpeggiator and the mod wheel mappings give you a way to evolve the part without rewriting MIDI. You can hold a chord and let the engine do the movement, then automate the filter to follow the picture. That saves the time you would otherwise spend printing separate takes and editing them together.

The built-in effects matter most on laptops and smaller rigs. If a session is already heavy, adding a reverb plugin on top can push the CPU over the edge. Because the rack is inside the instrument, the whole string part stays in one plugin instance, which keeps the project lighter and easier to hand off to a collaborator.

## Getting Started

1. Run the installer and point the sample library to a folder on your fastest drive when the installer asks.
2. Open your DAW on Windows, add a new instrument track, and load Heavyocity Novo from the VST3 list.
3. In the plugin, click the browser icon and load a preset from the Strings or Granular category to confirm the library is found.
4. Set the mod wheel and expression mappings on the main panel to the controls your keyboard actually sends.
5. Play a chord and move the granular layer slider to hear the two layers blend, then save the result with the preset Save button.

## Common Tasks

**Build a hybrid string pad.** Load a sustained ensemble preset, raise the granular layer mix, and slow the granular playback rate until the tail smears. Automate the filter cutoff over eight bars to follow the scene.

**Lock an arpeggio to the project tempo.** Open the arpeggiator panel, set the rate to 1/8 or 1/16, and enable host sync. Hold a chord and the pattern follows the DAW transport.

**Audition presets before committing.** Open the browser, click a category, and use the arrow keys to step through patches while a chord is held. The current patch unloads as the next one loads, so you hear the change immediately.

**Save a custom patch for a session.** Tweak the layers and effects, then click Save in the preset header and choose a name and folder. The patch appears in the user category the next time you open the browser.

## FAQ

### Does Heavyocity Novo run as a standalone app or only inside a DAW?
It installs both a VST3 plugin and a standalone application, so you can sketch ideas without opening a host and then move the same patches into your DAW later.

### Can I move the sample library to a different drive after installation?
Yes. Re-run the installer or use the library location setting in the standalone app to point Novo at the new folder, then rescan so the browser picks up the samples.

### Does the arpeggiator work without host tempo sync?
It does. Turn off host sync and set the rate manually in the arpeggiator panel, which is useful when you want a pattern that drifts against the project grid.

### How much RAM does a typical Novo patch use?
A single layered patch usually loads in the low hundreds of megabytes, but stacking several instances in one project adds up, so 16 GB is a comfortable starting point for scoring sessions.

## Notes

Heavyocity Novo is a product of Heavyocity Media. Windows, VST, and ASIO are trademarks of their respective owners. Sample library size and CPU load depend on the patches you load and your host settings.