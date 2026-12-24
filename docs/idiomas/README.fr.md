<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · **Français** · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja est une application pour Mac et Windows qui réunit Wikipédia, des cartes et un assistant d’intelligence artificielle sur un disque, et fonctionne sans internet. Elle n’utilise pas Docker, n’installe rien sur l’ordinateur et peut s’emporter tout entière sur un disque externe.

## Un fork de Project NOMAD

Alforja est un fork de [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), créé par Crosstalk Solutions, LLC. L’idée d’origine, le panneau et la plus grande partie du code sont leur œuvre, et le mérite leur revient. Il s’agit d’une version indépendante : Crosstalk Solutions ne la réalise pas, ne la soutient pas et ne la maintient pas. Pour une installation sous Linux, utilisez le projet d’origine.

## Ce que nous avons fait

- Application native pour Mac et Windows, sans Docker : on télécharge, on extrait et on ouvre.
- Elle fonctionne depuis un disque externe, avec l’application et ses données au même endroit.
- Panneau en espagnol et en anglais. La traduction espagnole s’appuie sur le travail de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- Un bouton qui télécharge tout sur un disque externe : Wikipédia complète en espagnol, un modèle d’IA plus performant et une carte détaillée de la Colombie. Il faut environ 45 Go libres.
- Nouveau nom, nouveau logo et nouvelles icônes.
- Nous avons retiré les packs de vidéos de créateurs, dont la licence n’autorise pas la redistribution, ainsi que l’installation sous Linux avec Docker.

## L’utiliser

Il y a un téléchargement par système, tous deux dans la [dernière version](https://github.com/jnverbel/alforja/releases/latest) :

| Système | Téléchargement | À ouvrir | Prérequis |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Puce Apple, macOS 15 ou ultérieur et disque au format APFS |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | Windows 10 ou 11 64 bits et disque au format NTFS |

1. Téléchargez le fichier de votre système et extrayez-le entièrement.
2. Déplacez `Alforja.app` (Mac) ou le dossier `Alforja` (Windows) sur le disque où vous l’utiliserez.
3. Ouvrez-la depuis cet emplacement. Elle crée à côté le dossier « Alforja Datos », avec tout le contenu.

L’application Mac est signée et vérifiée par Apple. Celle pour Windows n’est pas signée : la première fois, choisissez « Informations complémentaires », puis « Exécuter quand même ».

Le panneau est disponible en espagnol et en anglais. Les guides détaillés sont en espagnol : [Mac](../../mac/README.md) et [Windows](../../windows/README.md).

## Licence

Publié sous [licence Apache 2.0](../../LICENSE), la même que l’original. Les [modifications](../../CAMBIOS.md) sont d’Inversiones Nupa SAS. L’application contient d’autres programmes avec leurs propres licences : [Mac](../../mac/LICENCIAS.md) et [Windows](../../windows/LICENCIAS.md).
