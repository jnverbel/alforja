<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · **English** · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja is an app for Mac and Windows that puts Wikipedia, maps and an artificial intelligence assistant on a drive, and works without internet. It does not use Docker or install anything on the computer, and it can be carried whole on an external drive.

## A fork of Project NOMAD

Alforja is a fork of [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), created by Crosstalk Solutions, LLC. The original idea, the panel and most of the code are theirs, and they deserve the credit. This is an independent version: Crosstalk Solutions does not make, endorse or maintain it. To install on Linux, use the original project.

## What we did

- Native app for Mac and Windows, without Docker: a download that you extract and open.
- It runs from an external drive, with the app and its data together.
- Panel in Spanish and English. The Spanish translation builds on the work of [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- One button that downloads everything on an external drive: the full Spanish Wikipedia, a more capable AI model and a detailed map of Colombia. It needs about 45 GB free.
- New name, logo and icons.
- We removed the creators' video packs, whose license does not allow redistribution, and the Linux installation with Docker.

## Use it

There is one download per system, both in the [latest release](https://github.com/jnverbel/alforja/releases/latest):

| System | Download | Open with | Requires |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Apple chip, macOS 15 or later and an APFS drive |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | 64-bit Windows 10 or 11 and an NTFS drive |

1. Download the file for your system and extract it completely.
2. Move `Alforja.app` (Mac) or the `Alforja` folder (Windows) to the drive where you will use it.
3. Open it from there. It creates the “Alforja Datos” folder next to it, with all the content.

The Mac app is signed and verified by Apple. The Windows app is not signed: the first time, choose “More info” and then “Run anyway”.

The panel is available in Spanish and English. The detailed guides are in Spanish: [Mac](../../mac/README.md) and [Windows](../../windows/README.md).

## License

Published under the [Apache 2.0 license](../../LICENSE), the same as the original. The [changes](../../CAMBIOS.md) are by Inversiones Nupa SAS. The app includes other programs with their own licenses, listed for [Mac](../../mac/LICENCIAS.md) and [Windows](../../windows/LICENCIAS.md).
