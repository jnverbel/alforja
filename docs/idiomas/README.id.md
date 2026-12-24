<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · **Bahasa Indonesia** · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja adalah aplikasi untuk Mac dan Windows yang menyatukan Wikipedia, peta, dan asisten kecerdasan buatan dalam satu drive, serta bekerja tanpa internet. Aplikasi ini tidak memakai Docker, tidak memasang apa pun di komputer, dan bisa dibawa seutuhnya di drive eksternal.

## Fork dari Project NOMAD

Alforja adalah fork dari [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), yang dibuat oleh Crosstalk Solutions, LLC. Gagasan asli, panel, dan sebagian besar kodenya adalah karya mereka, dan penghargaannya untuk mereka. Ini adalah versi independen: Crosstalk Solutions tidak membuat, mendukung, atau memeliharanya. Untuk pemasangan di Linux, gunakan proyek aslinya.

## Apa yang kami lakukan

- Aplikasi native untuk Mac dan Windows tanpa Docker: unduh, ekstrak, lalu buka.
- Berjalan dari drive eksternal, dengan aplikasi dan datanya di satu tempat.
- Panel dalam bahasa Spanyol dan Inggris. Terjemahan bahasa Spanyol berlandaskan karya [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- Satu tombol yang mengunduh semuanya di drive eksternal: Wikipedia bahasa Spanyol lengkap, model AI yang lebih mumpuni, dan peta detail Kolombia. Perlu sekitar 45 GB ruang kosong.
- Nama, logo, dan ikon baru.
- Kami menghapus paket video kreator, karena lisensinya tidak mengizinkan distribusi ulang, dan pemasangan di Linux dengan Docker.

## Cara menggunakan

Ada satu unduhan untuk tiap sistem, keduanya di [rilis terbaru](https://github.com/jnverbel/alforja/releases/latest):

| Sistem | Unduhan | Buka dengan | Persyaratan |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Chip Apple, macOS 15 atau yang lebih baru, dan drive berformat APFS |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | Windows 10 atau 11 64-bit dan drive berformat NTFS |

1. Unduh berkas untuk sistem Anda dan ekstrak seluruhnya.
2. Pindahkan `Alforja.app` (Mac) atau folder `Alforja` (Windows) ke drive tempat Anda akan memakainya.
3. Buka dari sana. Aplikasi membuat folder “Alforja Datos” di sebelahnya, berisi semua konten.

Aplikasi Mac ditandatangani dan diverifikasi oleh Apple. Aplikasi Windows tidak ditandatangani: saat pertama kali, pilih “Info selengkapnya” (More info), lalu “Tetap jalankan” (Run anyway).

Panel tersedia dalam bahasa Spanyol dan Inggris. Panduan lengkap berbahasa Spanyol: [Mac](../../mac/README.md) dan [Windows](../../windows/README.md).

## Lisensi

Diterbitkan dengan [lisensi Apache 2.0](../../LICENSE), sama seperti aslinya. [Perubahan](../../CAMBIOS.md) dibuat oleh Inversiones Nupa SAS. Aplikasi ini menyertakan program lain dengan lisensinya masing-masing: [Mac](../../mac/LICENCIAS.md) dan [Windows](../../windows/LICENCIAS.md).
