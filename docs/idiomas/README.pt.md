<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · **Português** · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja é um aplicativo para Mac e Windows que leva a Wikipédia, mapas e um assistente de inteligência artificial em um disco e funciona sem internet. Não usa Docker nem instala nada no computador, e pode ser levado inteiro em um disco externo.

## Um fork do Project NOMAD

Alforja é um fork do [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), criado pela Crosstalk Solutions, LLC. A ideia original, o painel e a maior parte do código são deles, e o crédito é deles. Esta é uma versão independente: a Crosstalk Solutions não a produz, não a endossa nem a mantém. Para instalar no Linux, use o projeto original.

## O que fizemos

- Aplicativo nativo para Mac e Windows, sem Docker: é só baixar, extrair e abrir.
- Funciona a partir de um disco externo, com o aplicativo e os dados juntos.
- Painel em espanhol e inglês. A tradução para o espanhol parte do trabalho de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- Um botão que baixa tudo em um disco externo: a Wikipédia completa em espanhol, um modelo de IA mais capaz e um mapa detalhado da Colômbia. Precisa de cerca de 45 GB livres.
- Novo nome, logotipo e ícones.
- Removemos os pacotes de vídeos de criadores, cuja licença não permite a redistribuição, e a instalação no Linux com Docker.

## Como usar

Há um download por sistema, ambos na [versão mais recente](https://github.com/jnverbel/alforja/releases/latest):

| Sistema | Download | Abrir com | Requisitos |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Chip Apple, macOS 15 ou posterior e disco no formato APFS |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | Windows 10 ou 11 de 64 bits e disco no formato NTFS |

1. Baixe o arquivo do seu sistema e extraia-o por completo.
2. Mova `Alforja.app` (Mac) ou a pasta `Alforja` (Windows) para o disco onde vai usá-lo.
3. Abra-o a partir dali. Ele cria ao lado a pasta “Alforja Datos”, com todo o conteúdo.

O aplicativo para Mac é assinado e verificado pela Apple. O de Windows não é assinado: na primeira vez, escolha “Mais informações” e depois “Executar assim mesmo”.

O painel está disponível em espanhol e inglês. Os guias detalhados estão em espanhol: [Mac](../../mac/README.md) e [Windows](../../windows/README.md).

## Licença

Publicado sob a [licença Apache 2.0](../../LICENSE), a mesma do original. As [alterações](../../CAMBIOS.md) são da Inversiones Nupa SAS. O aplicativo inclui outros programas com suas próprias licenças: [Mac](../../mac/LICENCIAS.md) e [Windows](../../windows/LICENCIAS.md).
