# Alforja para Mac

`Alforja.app` reúne el panel, la biblioteca, los mapas, el asistente de IA y sus bases de datos en una sola app para Macs con chip Apple. No usa Docker ni instala nada en el Mac, y funciona desde un disco externo.

**Ejecutable:** `Alforja.app`, dentro de `Alforja-….zip`, en la [última versión](https://github.com/jnverbel/alforja/releases/latest).

## Usarla

- El disco debe tener formato **APFS** (se cambia con Utilidad de Discos, que lo borra). Un SSD se nota mucho frente a un disco mecánico.
- macOS 15 o posterior, con chip Apple.
- La app se copia al disco y se abre desde ahí. Al lado crea la carpeta **`Alforja Datos`**.
- Al cerrar la ventana se apaga todo. Hay que cerrarla antes de expulsar el disco.

Internet solo hace falta para descargar o actualizar contenido. Lo descargado se usa sin conexión.

### Qué hay en `Alforja Datos`

| Carpeta o archivo | Contenido |
|---|---|
| `storage/zim` | Biblioteca: Wikipedia y demás libros |
| `storage/maps` | Mapas |
| `storage/ollama` | Modelos de IA |
| `storage/qdrant`, `storage/kb_uploads` | Documentos de la base de conocimiento |
| `base` | Ajustes, chats y tareas pendientes |
| `claves.json` | Claves de la base de datos: sin este archivo no abre |
| `registros` | Mensajes de cada programa, para buscar fallas |

Un respaldo es una copia de la carpeta completa, con la app cerrada.

## Construirla

Requiere Rust, Node 22, las herramientas de Xcode y unos 5 GB libres.

```bash
cd admin && npm ci && cd ..
bash mac/construir.sh .salidas/construccion
```

La app queda en `.salidas/construccion/Alforja.app`. Un segundo argumento la deja en otra carpeta, por ejemplo la del disco externo; la carpeta `Alforja Datos` que haya allí no se toca.

Por defecto lleva una firma local, que solo sirve en el Mac donde se construyó. Para repartirla se firma con un certificado «Developer ID Application» y se envía a la revisión automática de Apple:

```bash
FIRMA="Developer ID Application: Inversiones Nupa SAS (55XM4DF5F6)" bash mac/construir.sh .salidas/construccion
ditto -c -k --keepParent .salidas/construccion/Alforja.app .salidas/envio.zip
xcrun notarytool submit .salidas/envio.zip --key <clave.p8> --key-id <id> --issuer <emisor> --wait
xcrun stapler staple .salidas/construccion/Alforja.app
```

El último paso guarda la aprobación dentro de la app, para que abra también sin internet.

## Pruebas

```bash
cd app && cargo test
```

Para usarla sin ventana, desde el navegador o en una prueba:

```bash
Alforja.app/Contents/MacOS/Alforja --sin-ventana
```

`ALFORJA_DATOS` cambia la carpeta de datos y `ALFORJA_RECURSOS` la de los programas incluidos.

## Cómo funciona

- **App** (`../app`): la app, en Rust con Tauri, común con [Windows](../windows/README.md). Lo propio de cada sistema está en `../app/src/sistema`. Enciende cada programa en orden, lo reinicia si se cae y lo apaga al salir. Un proceso guardián apaga todo si la app se cierra a la fuerza.
- **Motor** (`../app/src/motor.rs` y `api.rs`): responde al panel como si fuera Docker, pero enciende los programas incluidos. Por eso el panel casi no cambia frente al original.
- **Panel** (`../admin`): el mismo del proyecto. Lo propio de la app está en `admin/app/utils/native_runtime.ts` y solo se activa con `NOMAD_NATIVE=1`.
- **`componentes.tsv`**: programas incluidos, con versión y huella. Al cambiar una versión se cambia también en `motor.rs` y en `service_seeder.ts`; una prueba avisa si no coinciden.
- **Puertos**: 48080 (panel), 48090 (biblioteca), 48306, 48333, 48334, 48379 y 48434. Solo aceptan conexiones del mismo Mac.
- **Carpeta de trabajo**: `/private/tmp/project-nomad`, con enlaces hacia la app y los datos. Es fija para que las rutas guardadas sigan sirviendo aunque el disco cambie de nombre. Se borra al cerrar.

## Contenido completo

Cuando los datos de Alforja están en un disco externo, el inicio muestra **Descargar todo**: Wikipedia completa en español con imágenes, un modelo de IA más capaz y el mapa detallado de Colombia. La lista y los tamaños están en `admin/constants/full_content.ts`.

- Antes de empezar revisa que haya conexión y espacio. Conviene tener 100 GB libres: al actualizar Wikipedia, la versión nueva se baja completa antes de borrar la anterior.
- Si se cierra Alforja a mitad, continúa al volver a abrirla. Wikipedia y el modelo siguen desde donde iban; el mapa empieza de nuevo.
- **Buscar versiones nuevas** revisa Wikipedia. El mapa se ofrece de nuevo a los 180 días.
- La Wikipedia completa queda para leer y buscar, pero no se prepara sola para la IA, porque tomaría mucho tiempo. Se puede pedir desde la base de conocimiento.

## Límites

- Solo están la biblioteca, los mapas y el asistente de IA. Las demás aplicaciones del catálogo original existen solo para Docker.
- Los PDF escaneados no se pueden leer en la base de conocimiento, y las imágenes necesitan internet. Los PDF con texto sí funcionan.
- La prueba de rendimiento del panel necesita Docker.
- La app no se actualiza sola: se reemplaza `Alforja.app` por la nueva, con la app cerrada.
