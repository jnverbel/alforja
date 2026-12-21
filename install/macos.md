# Project NOMAD en Mac

Instalación para Macs con Apple Silicon o Intel. El panel se construye desde este repositorio, en español o inglés según el idioma del navegador; se cambia con el selector «Idioma» del panel.

## Requisitos

- Unos 25 GB libres para empezar. El contenido que se descargue después es lo que más ocupa.
- Un motor de Docker. Cualquiera de estos sirve:
  - **Colima**, gratuito y de código abierto: `brew install colima docker docker-compose docker-buildx`
  - **OrbStack**, gratuito solo para uso personal: `brew install orbstack`
  - **Docker Desktop**, gratuito para uso personal y empresas pequeñas.

Con Colima se arranca así, y Homebrew indica al instalar cómo activar los complementos `compose` y `buildx`:

```bash
colima start --cpu 4 --memory 6 --disk 100
```

## Instalar

Desde la raíz del repositorio:

```bash
bash install/nomad_macos.sh instalar
```

Al terminar, el panel queda en <http://localhost:8080>. Para usar otro puerto o carpeta se definen `NOMAD_PORT` o `NOMAD_HOME` antes del comando, la primera vez. La carpeta debe estar dentro de la carpeta de usuario para que Docker pueda verla.

## Uso diario

| Comando | Qué hace |
|---|---|
| `bash install/nomad_macos.sh iniciar` | Enciende NOMAD y las aplicaciones que estaban activas |
| `bash install/nomad_macos.sh detener` | Apaga todo sin borrar nada |
| `bash install/nomad_macos.sh estado` | Muestra qué está encendido |
| `bash install/nomad_macos.sh registros` | Muestra los mensajes del panel |
| `bash install/nomad_macos.sh actualizar` | Reconstruye el panel después de traer cambios con `git pull` |

## Asistente de IA

Docker no puede usar la tarjeta gráfica del Mac. Para que la IA responda rápido, Ollama se instala directamente en macOS y no desde el panel:

1. Instalar Ollama desde <https://ollama.com/download> y abrirlo.
2. En el panel, en los ajustes del Asistente de IA, escribir como dirección remota `http://host.docker.internal:11434`.

Un modelo ocupa en memoria casi lo mismo que pesa su descarga. En un Mac de 16 GB conviene usar modelos de hasta unos 5 GB.

El modelo que busca dentro de los documentos (`nomic-embed-text`) está pensado para inglés, así que las búsquedas en documentos en español son menos precisas.

## Contenido en español

En el explorador de contenido, el filtro de idioma muestra los libros en español de la biblioteca de Kiwix, Wikipedia incluida. Las colecciones recomendadas siguen en inglés. En el administrador de mapas se puede descargar cada país por separado.

## Dónde quedan los datos

- `~/ProjectNOMAD/storage`: contenido, modelos y notas.
- `~/ProjectNOMAD/nomad.env`: claves de la base de datos. Sin este archivo la base no abre, así que va en los respaldos.
- Volúmenes de Docker `project-nomad_mysql-data` y `project-nomad_redis-data`: ajustes y chats. `docker compose down -v` los borra.

## Diferencias con Linux

- El panel no se actualiza solo: se usa el comando `actualizar`. El actualizador oficial instalaría la versión original, sin español.
- Los datos de procesador, memoria y disco son los de la máquina virtual de Docker, no los del Mac.
- El panel solo abre desde el mismo Mac, porque NOMAD no pide contraseña. Las aplicaciones que se instalen desde el panel sí pueden quedar visibles en la red local.
- La aplicación «Biblioteca traducida» solo se publica para procesadores Intel y AMD, y puede no funcionar en Apple Silicon.

## Créditos

La traducción parte del trabajo de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD). La configuración para Mac parte de la propuesta [#1475](https://github.com/Crosstalk-Solutions/project-nomad/pull/1475).
