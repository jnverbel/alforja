<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · **日本語**

Alforja は、ウィキペディア、地図、AI アシスタントを 1 台のドライブに収め、インターネットなしで使える Mac と Windows 向けのアプリです。Docker は使わず、コンピューターに何もインストールしません。外付けドライブに丸ごと入れて持ち運べます。

## Project NOMAD のフォーク

Alforja は、Crosstalk Solutions, LLC が作成した [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad) のフォークです。元のアイデア、管理画面、コードの大部分は同社によるもので、その功績は同社にあります。これは独立したバージョンであり、Crosstalk Solutions が制作、推奨、保守するものではありません。Linux にインストールする場合は、元のプロジェクトをご利用ください。

## 私たちが行ったこと

- Docker 不要の Mac・Windows 向けネイティブアプリ。ダウンロードして展開し、開くだけです。
- 外付けドライブから動作し、アプリとデータをまとめて保存します。
- 管理画面はスペイン語と英語に対応。スペイン語訳は [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD) の成果を基にしています。
- 外付けドライブでは、ボタン 1 つですべてをダウンロードできます。スペイン語版ウィキペディア全体、より高性能な AI モデル、コロンビアの詳細地図が含まれ、約 45 GB の空き容量が必要です。
- 名前、ロゴ、アイコンを新しくしました。
- 再配布が許可されていないクリエイターの動画パックと、Docker を使う Linux 向けインストールを削除しました。

## 使い方

システムごとにダウンロードがあり、どちらも[最新リリース](https://github.com/jnverbel/alforja/releases/latest)にあります。

| システム | ダウンロード | 開くもの | 必要なもの |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Apple チップ、macOS 15 以降、APFS 形式のドライブ |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | 64 ビット版 Windows 10 または 11、NTFS 形式のドライブ |

1. お使いのシステム用のファイルをダウンロードし、完全に展開します。
2. `Alforja.app`（Mac）または `Alforja` フォルダー（Windows）を、使用するドライブに移動します。
3. そこから開きます。隣に「Alforja Datos」フォルダーが作られ、すべてのコンテンツが保存されます。

Mac 版は Apple による署名と検証を受けています。Windows 版は署名されていません。初回は「詳細情報」を選び、次に「実行」を選んでください。

管理画面はスペイン語と英語で利用できます。詳しいガイドはスペイン語です：[Mac](../../mac/README.md)、[Windows](../../windows/README.md)。

## ライセンス

元のプロジェクトと同じ [Apache 2.0 ライセンス](../../LICENSE)で公開しています。[変更点](../../CAMBIOS.md)は Inversiones Nupa SAS によるものです。アプリには独自のライセンスを持つ他のプログラムが含まれます：[Mac](../../mac/LICENCIAS.md)、[Windows](../../windows/LICENCIAS.md)。
