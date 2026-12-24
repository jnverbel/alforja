<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · **Deutsch** · [日本語](README.ja.md)

Alforja ist eine App für Mac und Windows, die Wikipedia, Karten und einen KI-Assistenten auf ein Laufwerk bringt und ohne Internet funktioniert. Sie nutzt kein Docker, installiert nichts auf dem Computer und lässt sich komplett auf einem externen Laufwerk mitnehmen.

## Ein Fork von Project NOMAD

Alforja ist ein Fork von [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), entwickelt von Crosstalk Solutions, LLC. Die ursprüngliche Idee, die Oberfläche und der größte Teil des Codes stammen von ihnen, und ihnen gebührt die Anerkennung. Dies ist eine unabhängige Version: Crosstalk Solutions entwickelt, unterstützt und pflegt sie nicht. Für die Installation unter Linux ist das Originalprojekt die richtige Wahl.

## Was wir gemacht haben

- Native App für Mac und Windows ohne Docker: herunterladen, entpacken und öffnen.
- Sie läuft von einem externen Laufwerk, App und Daten liegen zusammen.
- Oberfläche auf Spanisch und Englisch. Die spanische Übersetzung baut auf der Arbeit von [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD) auf.
- Eine Schaltfläche, die auf einem externen Laufwerk alles herunterlädt: die vollständige spanische Wikipedia, ein leistungsfähigeres KI-Modell und eine detaillierte Karte von Kolumbien. Dafür werden etwa 45 GB freier Speicher benötigt.
- Neuer Name, neues Logo und neue Symbole.
- Entfernt haben wir die Videopakete von Creators, deren Lizenz keine Weitergabe erlaubt, und die Linux-Installation mit Docker.

## Verwenden

Für jedes System gibt es einen Download, beide in der [neuesten Version](https://github.com/jnverbel/alforja/releases/latest):

| System | Download | Öffnen mit | Voraussetzungen |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Apple-Chip, macOS 15 oder neuer und ein Laufwerk im APFS-Format |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | Windows 10 oder 11 (64 Bit) und ein Laufwerk im NTFS-Format |

1. Die Datei für das eigene System herunterladen und vollständig entpacken.
2. `Alforja.app` (Mac) oder den Ordner `Alforja` (Windows) auf das gewünschte Laufwerk verschieben.
3. Von dort öffnen. Daneben wird der Ordner „Alforja Datos“ mit allen Inhalten angelegt.

Die Mac-App ist von Apple signiert und geprüft. Die Windows-App ist nicht signiert: Beim ersten Start „Weitere Informationen“ und dann „Trotzdem ausführen“ wählen.

Die Oberfläche gibt es auf Spanisch und Englisch. Die ausführlichen Anleitungen sind auf Spanisch: [Mac](../../mac/README.md) und [Windows](../../windows/README.md).

## Lizenz

Veröffentlicht unter der [Apache-2.0-Lizenz](../../LICENSE), wie das Original. Die [Änderungen](../../CAMBIOS.md) stammen von Inversiones Nupa SAS. Die App enthält weitere Programme mit eigenen Lizenzen: [Mac](../../mac/LICENCIAS.md) und [Windows](../../windows/LICENCIAS.md).
