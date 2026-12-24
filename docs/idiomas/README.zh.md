<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · **简体中文** · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja 是一款适用于 Mac 和 Windows 的应用，把维基百科、地图和人工智能助手装进一块硬盘，无需联网即可使用。它不使用 Docker，也不在电脑上安装任何东西，可以整个放在移动硬盘里随身携带。

## Project NOMAD 的分支

Alforja 是 [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad) 的分支（fork），原项目由 Crosstalk Solutions, LLC 创建。最初的构想、控制面板和大部分代码都出自他们，功劳属于他们。本项目是独立版本，并非由 Crosstalk Solutions 制作、认可或维护。如需在 Linux 上安装，请使用原项目。

## 我们做了什么

- 适用于 Mac 和 Windows 的原生应用，无需 Docker：下载、解压、打开即可。
- 可直接从移动硬盘运行，应用和数据放在一起。
- 控制面板支持西班牙语和英语。西班牙语翻译以 [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD) 的工作为基础。
- 在移动硬盘上，一个按钮即可下载全部内容：完整的西班牙语维基百科、更强的 AI 模型和哥伦比亚详细地图。大约需要 45 GB 可用空间。
- 新的名称、标志和图标。
- 移除了创作者视频包（其许可不允许再分发）以及使用 Docker 的 Linux 安装方式。

## 使用方法

每个系统各有一个下载文件，都在[最新版本](https://github.com/jnverbel/alforja/releases/latest)中：

| 系统 | 下载 | 打开 | 要求 |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Apple 芯片、macOS 15 或更高版本、APFS 格式的硬盘 |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | 64 位 Windows 10 或 11、NTFS 格式的硬盘 |

1. 下载对应系统的文件并完整解压。
2. 将 `Alforja.app`（Mac）或 `Alforja` 文件夹（Windows）移到要使用的硬盘上。
3. 从那里打开。应用会在旁边创建“Alforja Datos”文件夹，存放所有内容。

Mac 应用已由 Apple 签名和验证。Windows 应用没有签名：首次打开时，请选择“更多信息”，再选择“仍要运行”。

控制面板提供西班牙语和英语。详细指南为西班牙语：[Mac](../../mac/README.md) 和 [Windows](../../windows/README.md)。

## 许可

与原项目相同，采用 [Apache 2.0 许可证](../../LICENSE)发布。[改动部分](../../CAMBIOS.md)归 Inversiones Nupa SAS 所有。应用包含其他程序，各有自己的许可：[Mac](../../mac/LICENCIAS.md) 和 [Windows](../../windows/LICENCIAS.md)。
