<h1 align="center">Liquidsonics Lustrous Plates - Plate Reverb Plugin on Windows 10/11</h1>

<p align="center"><i>Lustrous Plates is a studio reverb plugin built around twin plate resonators and spectral modelling. It is made for mixing engineers, composers, and sound designers who want the density of a real plate without the weight, noise, or maintenance of a physical unit.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Liquidsonics Lustrous Plates on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://whiteludmila68.github.io/liquidsonics-lustrous-plates/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Liquidsonics Lustrous Plates

Liquidsonics Lustrous Plates is a VST3, VST2, and AAX reverb plugin from Liquidsonics that models plate reverbs using two coupled resonators rather than a single static impulse. Where most convolution reverbs replay a fixed recording of a plate, Lustrous Plates generates its response from a spectral model, so size, decay, and damping can be changed after the fact instead of baked in.

The plugin was designed for music mixing and film scoring work on Windows, where it typically sits on an insert or aux return inside a DAW such as Reaper, Cubase, Studio One, Ableton Live, or Pro Tools. It handles mono and stereo sources, loads as a standard plugin alongside your other effects, and stores its settings with the project session so mixes recall correctly.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x64 processor | Quad-core or better |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Not required | Not required |
| Storage | 200 MB free for plugin files | 500 MB free on a fast drive |
| Plugin host | VST3, VST2, or AAX capable DAW | 64-bit DAW with VST3 support |

## What It Does

* Generates plate reverb from two coupled resonators instead of a fixed impulse response.
* Adjusts plate size and decay in real time while audio is playing through the plugin.
* Shapes the spectral character of the plate to brighten or darken the tail.
* Widens or narrows the stereo image with a dedicated spread control.
* Models high and low frequency damping so the tail behaves differently across the spectrum.
* Saves and recalls presets that travel with your DAW session.
* Runs as VST3, VST2, or AAX inside a 64-bit Windows host.

## Why It's Useful

A real plate reverb is a large, heavy, and expensive piece of hardware, and it needs a quiet room and regular tuning to sound right. Lustrous Plates puts that sound on a track in seconds, and because the response is modelled rather than recorded, you can push the decay longer or shorten it for a tight drum room without swapping out the plugin. That matters when a mix has twelve reverbs in it and you need them to sit together.

The size and decay controls are the part that saves the most time. When a vocal sounds too washy, you shorten the decay and narrow the spread rather than reaching for a different plugin and rebuilding the send. When a snare needs more air, you nudge the size up and listen, all while the transport is running.

For film and game scoring, the stereo spread control helps place a reverb in the front or back of a scene without a separate widener. The plugin also keeps CPU use modest per instance, so you can run several plates across a session without the DAW stalling during a dense cue.

## Getting Started

1. Run the installer and let it place the VST3 and VST2 files in the default plugin folders, or choose a custom path if your DAW uses one.
2. Open your DAW and rescan plugins, then confirm Lustrous Plates appears under Liquidsonics in the plugin list.
3. Insert Lustrous Plates on an aux return track and route one vocal or snare to it.
4. Set Size to around the middle of its range and pull Decay back until the tail sits behind the dry signal.
5. Play the track and listen, then adjust the spectral tilt and stereo spread until the reverb fits the mix.

## Common Tasks

**Add a short room plate to a drum bus.** Insert Lustrous Plates on the drum bus, reduce Size and Decay to short values, and keep Spread narrow. The result is a tight plate that glues the kit without washing out the transients.

**Build a long vocal tail for a ballad.** Place the plugin on an aux return, raise Decay until the tail sustains, and set Spread wider so the reverb wraps around the vocal. Trim the send level until the dry vocal stays in front.

**Match a plate across several scenes in a score.** Load the same preset on each plate instance, then tweak Size and damping per cue. Because the controls are real time, you can automate them to follow scene changes.

**Save a house plate as a preset.** Dial in a plate you like, open the preset menu, and save it under a name like Main Plate. It will recall with the session and appear in the preset list next time.

## FAQ

### Does Lustrous Plates need an iLok dongle?

No. Licensing is handled through the Liquidsonics activation system, and an iLok account is used for authorization rather than a physical USB key.

### Can I run Lustrous Plates on a machine without a dedicated audio interface?

Yes. The plugin runs inside your DAW and uses whatever audio driver the DAW is set to, so an onboard sound card works for editing and mixing.

### Does Lustrous Plates work with mono tracks?

Yes. The plugin accepts mono and stereo input and produces a stereo plate response, so a mono vocal or snare still gets a wide tail.

### Can I automate the size and decay controls?

Yes. All main parameters are exposed to the host for automation, so size, decay, spread, and damping can change over the course of a song or cue.

## Notes

Liquidsonics and Lustrous Plates are trademarks of Liquidsonics. Windows is a trademark of Microsoft Corporation. All other product names belong to their respective owners.