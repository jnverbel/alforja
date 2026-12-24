<img src="admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

Alforja es una app para Mac que lleva Wikipedia, mapas y un asistente de inteligencia artificial en un disco, y funciona sin internet. Está en español e inglés, no usa Docker ni instala nada en el Mac, y se puede llevar entera en un disco externo.

## Usarla

Requiere un Mac con chip Apple y macOS 15 o posterior, y un disco en formato APFS.

1. Descargar el archivo `Alforja-….zip` de la [última versión](https://github.com/jnverbel/alforja/releases/latest) y abrirlo.
2. Mover `Alforja.app` al disco donde se va a usar.
3. Abrirla desde ahí. Al lado crea la carpeta «Alforja Datos», con todo el contenido.

La app está firmada y verificada por Apple. La [guía](mac/README.md) explica qué guarda, cómo hacer un respaldo y cuáles son sus límites.

## Stack

- App: Rust con Tauri 2.
- Panel: TypeScript con AdonisJS 6, React 19 e Inertia, sobre Node 22.
- Programas incluidos: Kiwix (biblioteca), Ollama (IA), Qdrant (documentos), MySQL y Valkey. Las versiones están en [`mac/componentes.tsv`](mac/componentes.tsv) y [`windows/componentes.tsv`](windows/componentes.tsv).

## Construir

Requiere Rust, Node 22, las herramientas de Xcode y unos 5 GB libres.

```bash
cd admin && npm ci && cd ..
bash mac/construir.sh .salidas/construccion
```

La versión para Windows, todavía en pruebas, tiene su propia [guía](windows/README.md).

## Pruebas

```bash
cd admin && npm run test:unit
cd mac/app && cargo test
```

## Navegadores

El panel se ve dentro de la app, con el motor de Safari de macOS 15 o, en Windows, el de Edge.

## Estructura

| Carpeta | Contenido |
|---|---|
| `mac` | La app, común a los dos sistemas, y su construcción para Mac |
| `windows` | Construcción y prueba para Windows |
| `admin` | El panel |
| `collections` | Catálogos de contenido para descargar |
| `install` | Instalación en Linux del proyecto original y archivos de muestra que usa la app |
| `docs/original` | Documentos del proyecto original |

## Origen y licencia

Alforja es una versión independiente de [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), creado por Crosstalk Solutions, LLC. No la hace, respalda ni mantiene Crosstalk Solutions. Para instalar en Linux conviene usar el proyecto original.

La traducción al español parte del trabajo de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).

Se publica con la [licencia Apache 2.0](LICENSE). Los [cambios frente al original](CAMBIOS.md) son de Inversiones Nupa SAS. La app incluye otros programas con sus propias licencias, en [Mac](mac/LICENCIAS.md) y en [Windows](windows/LICENCIAS.md). Algunos nombres internos del código conservan «nomad» para poder recibir las mejoras del original.

## Más documentación

- [Guía de la app para Mac](mac/README.md) y [para Windows](windows/README.md)
- [README del proyecto original](docs/original/README.md) y sus [preguntas frecuentes](docs/original/FAQ.md), en inglés
- [Cómo contribuir](CONTRIBUTING.md) y [seguridad](SECURITY.md), del proyecto original
