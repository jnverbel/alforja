<img src="admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

**Español** · [English](docs/idiomas/README.en.md) · [简体中文](docs/idiomas/README.zh.md) · [हिन्दी](docs/idiomas/README.hi.md) · [العربية](docs/idiomas/README.ar.md) · [Français](docs/idiomas/README.fr.md) · [বাংলা](docs/idiomas/README.bn.md) · [Português](docs/idiomas/README.pt.md) · [Русский](docs/idiomas/README.ru.md) · [Bahasa Indonesia](docs/idiomas/README.id.md) · [Deutsch](docs/idiomas/README.de.md) · [日本語](docs/idiomas/README.ja.md)

Alforja es una app para Mac y Windows que lleva Wikipedia, mapas y un asistente de inteligencia artificial en un disco, y funciona sin internet. No usa Docker ni instala nada en el computador, y se puede llevar entera en un disco externo.

## Un fork de Project NOMAD

Alforja es un fork de [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad), creado por Crosstalk Solutions, LLC. La idea original, el panel y la mayor parte del código son suyos, y el crédito es de ellos. Esta es una versión independiente: Crosstalk Solutions no la hace, respalda ni mantiene. Para instalar en Linux conviene usar el proyecto original.

## Lo que hicimos

- App nativa para Mac y Windows, sin Docker: se descarga, se extrae y se abre.
- Funciona desde un disco externo, con la app y sus datos juntos.
- Panel en español e inglés. La traducción al español parte del trabajo de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- Un botón que descarga todo en un disco externo: Wikipedia completa en español, un modelo de IA más capaz y un mapa detallado de Colombia. Necesita unos 45 GB libres.
- Nombre, logo e íconos nuevos.
- Se quitaron los paquetes de videos de creadores, cuya licencia no permite repartirlos, y la instalación en Linux con Docker.

El detalle está en [cambios frente al original](CAMBIOS.md).

## Usarla

Hay una descarga por sistema, y las dos están en la [última versión](https://github.com/jnverbel/alforja/releases/latest):

| Sistema | Descarga | Se abre con | Requiere | Guía |
|---|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Chip Apple, macOS 15 o posterior y disco en formato APFS | [mac](mac/README.md) |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | Windows 10 u 11 de 64 bits y disco en formato NTFS | [windows](windows/README.md) |

1. Descargar el archivo del sistema que corresponda y extraerlo completo.
2. Pasar `Alforja.app` (Mac) o la carpeta `Alforja` (Windows) al disco donde se va a usar.
3. Abrirla desde ahí. Al lado crea la carpeta «Alforja Datos», con todo el contenido.

La app de Mac está firmada y verificada por Apple. La de Windows no lleva firma: la primera vez se abre con «Más información» y «Ejecutar de todas formas». Cada guía explica qué se guarda, cómo hacer un respaldo y cuáles son los límites.

## Stack

- App: Rust con Tauri 2.
- Panel: TypeScript con AdonisJS 6, React 19 e Inertia, sobre Node 22.
- Programas incluidos: Kiwix (biblioteca), Ollama (IA), Qdrant (documentos), MySQL y Valkey. Las versiones están en [`mac/componentes.tsv`](mac/componentes.tsv) y [`windows/componentes.tsv`](windows/componentes.tsv).

## Construir

Cada sistema se construye en su propio equipo: [en Mac](mac/README.md#construirla) con `mac/construir.sh` y [en Windows](windows/README.md#construirla) con `windows/construir.sh`.

## Pruebas

```bash
cd admin && npm run test:unit
cd app && cargo test
```

La prueba de uso completa para Windows se explica en su [guía](windows/README.md#pruebas).

## Navegadores

El panel se ve dentro de la app, con el motor de Safari de macOS 15 o, en Windows, el de Edge.

## Estructura

| Carpeta | Contenido |
|---|---|
| `mac` | Guía, construcción, firma y licencias de la app para Mac |
| `windows` | Guía, construcción, prueba y licencias de la app para Windows |
| `app` | Código de la app, común a los dos sistemas |
| `admin` | El panel, común a los dos sistemas |
| `collections` | Catálogos de contenido para descargar |
| `install` | Libro de muestra y biblioteca vacía que se incluyen en la app |
| `docs/idiomas` | Este README en otros idiomas |
| `docs/original` | Documentos del proyecto original |

## Licencia

Se publica con la [licencia Apache 2.0](LICENSE). Los [cambios frente al original](CAMBIOS.md) son de Inversiones Nupa SAS. La app incluye otros programas con sus propias licencias, en [Mac](mac/LICENCIAS.md) y en [Windows](windows/LICENCIAS.md). Algunos nombres internos del código conservan «nomad» para poder recibir las mejoras del original.

## Más documentación

- [Guía de la app para Mac](mac/README.md) y [para Windows](windows/README.md)
- [README del proyecto original](docs/original/README.md) y sus [preguntas frecuentes](docs/original/FAQ.md), en inglés
- [Cómo contribuir](CONTRIBUTING.md) y [seguridad](SECURITY.md), del proyecto original
