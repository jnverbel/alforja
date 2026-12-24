# Licencias de lo que incluye Alforja

El texto completo de cada licencia viene dentro de la app, en `Programa\licencias`. Los programas se incluyen sin modificar, salvo donde se indica.

| Programa | Licencia | Código fuente de la versión incluida |
|---|---|---|
| Panel, de Project NOMAD | Apache 2.0 | Modificado: [cambios](../CAMBIOS.md) |
| Kiwix 3.8.1 (con libkiwix 14.1.1 y libzim 9.4.0) | GPL 3.0 | [kiwix-tools](https://github.com/kiwix/kiwix-tools/tree/3.8.1), [libkiwix](https://github.com/kiwix/libkiwix/tree/14.1.1), [libzim](https://github.com/openzim/libzim/tree/9.4.0) |
| libzim 9.8.2, en el lector del panel | GPL 2.0 o posterior | [libzim](https://github.com/openzim/libzim/tree/9.8.2), [node-libzim](https://github.com/openzim/node-libzim/tree/v4.7.0) con `windows/libzim.gyp` |
| MySQL 8.4.10 | GPL 2.0 | [mysql-server](https://github.com/mysql/mysql-server/tree/mysql-8.4.10) |
| Valkey 9.2.2 | BSD de 3 cláusulas | [valkey](https://github.com/valkey-io/valkey/tree/9.2.2) |
| MSYS2 (`msys-2.0.dll`, junto a Valkey) | LGPL 3.0 o posterior, con excepción de enlace | [msys2-runtime](https://github.com/msys2/msys2-runtime); la versión exacta está en `licencias\valkey.txt` |
| Node 22.23.5 | MIT y otras | [node](https://github.com/nodejs/node/tree/v22.23.5) |
| Ollama 0.33.3 | MIT | [ollama](https://github.com/ollama/ollama/tree/v0.33.3) |
| Qdrant 1.16.3 | Apache 2.0 | [qdrant](https://github.com/qdrant/qdrant/tree/v1.16.3) |
| PMTiles 1.30.2 | BSD de 3 cláusulas | [go-pmtiles](https://github.com/protomaps/go-pmtiles/tree/v1.30.2) |

La portada de la biblioteca es la de Kiwix con un encabezado y un estilo propios, que están en `mac/biblioteca.html`.

## Contenido

- **Mapas**: datos de OpenStreetMap y sus colaboradores, con licencia ODbL, preparados por Protomaps.
- **Wikipedia**: textos con licencia Creative Commons Atribución-CompartirIgual. Las imágenes tienen cada una la suya.

## Microsoft

`vcruntime140.dll`, `vcruntime140_1.dll` y `msvcp140.dll` son la biblioteca de Visual C++, de Microsoft, incluida como permiten sus condiciones de redistribución.
