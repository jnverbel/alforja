# Alforja para Windows

La carpeta `Alforja` reúne el panel, la biblioteca, los mapas, el asistente de IA y sus bases de datos. No usa Docker, no se instala ni pide permisos de administrador, y funciona desde un disco externo. Es la misma app de la [versión para Mac](../mac/README.md), con el mismo código.

**Ejecutable:** `Alforja.exe`, dentro de `Alforja-Windows-….zip`, en la [última versión](https://github.com/jnverbel/alforja/releases/latest).

## Usarla

- Windows 10 u 11 de 64 bits, con procesador Intel o AMD.
- El disco debe tener formato **NTFS**. Muchos discos y memorias vienen en exFAT: se cambia al formatearlos, lo que borra su contenido.
- Se extrae el archivo `.zip` completo en el disco y se abre `Alforja.exe` desde ahí. Abrirlo sin extraer no funciona.
- La app no está firmada: la primera vez en cada PC, Windows muestra «Windows protegió su PC». Se abre con «Más información» y «Ejecutar de todas formas».
- En el PC solo quedan los datos de la ventana, como el idioma escogido, en `%LOCALAPPDATA%\com.nupa.alforja`.
- Al cerrar la ventana se apaga todo. Hay que cerrarla antes de retirar el disco.

| Dentro de `Alforja` | Contenido |
|---|---|
| `Alforja.exe` | La app |
| `Programa` | El panel y los programas incluidos |
| `Alforja Datos` | Todo lo descargado y guardado. Se crea al abrir la app por primera vez |

Un respaldo es una copia de `Alforja Datos`, con la app cerrada. Lo que hay dentro es lo mismo que en Mac, pero las carpetas no se intercambian entre los dos sistemas: cada una guarda las rutas del suyo.

### Actualizarla

Con la app cerrada se borran `Alforja.exe` y `Programa` y se copian los nuevos en su lugar. `Alforja Datos` no se toca.

## Construirla

En Windows, desde Git Bash. Requiere Rust, Node 22, Visual Studio con C++, MSYS2 en `C:\msys64` y unos 15 GB libres.

```bash
bash windows/modulos.sh /c/construccion
bash windows/construir.sh /c/construccion
```

La app queda en `C:\construccion\Alforja`. También se construye y se prueba en GitHub con la tarea «Alforja para Windows», que la deja como resultado de la corrida y no publica nada.

## Pruebas

```bash
cd app && cargo test
node windows/probar.mjs 'R:\Alforja' capturas primera
```

`probar.mjs` enciende la app con datos vacíos, usa cada aplicación, la cierra y revisa que no quede nada abierto. Con `segunda` comprueba que los datos sobreviven a un cambio de letra del disco y a un cierre forzado, y que la ventana funciona. Necesita Playwright y la app cerrada.

## Qué cambia frente a Mac

- **Lo propio del sistema** está en `../app/src/sistema/windows.rs`; el resto del código es común.
- **Carpeta de trabajo**: `C:\ProgramData\Alforja`, con uniones hacia la app y los datos. Es fija para que las rutas guardadas sirvan aunque el disco cambie de letra, y no lleva tildes porque algunos programas no abren rutas que las tengan. La pueden leer quien abrió la app y los administradores del PC, y se borra al cerrar.
- **Motor**: el panel le habla por `\\.\pipe\alforja-motor`.
- **Cierre**: a cada programa se le pide con Control+C, salvo a Valkey, que recibe la orden por su puerto. Si la app se cierra a la fuerza, Windows cierra todo lo que ella abrió.
- **Lector de libros** (`modulos.sh`): no se publica para Windows, así que se compila con la biblioteca oficial de openZIM.
- **Valkey** (`valkey.sh`): tampoco se publica para Windows y se compila con MSYS2.
- **IA**: usa tarjetas NVIDIA y las compatibles con Vulkan. Sin una de ellas funciona con el procesador, más despacio.

## Límites

- Fuera del disco del sistema (`C:`), cualquier cuenta del PC puede leer y cambiar `Alforja Datos` mientras el disco está conectado. Es a propósito: con los permisos de una sola cuenta, el disco no abriría en otro PC. En `C:` valen los permisos de la carpeta donde se deje.
- Conviene cerrar la app antes de apagar el PC: Windows da pocos segundos para guardar. Si se apaga con ella abierta, la base de datos se recupera sola al volver a abrir.
- La primera vez que se abre en un disco nuevo, los datos del equipo pueden tardar cerca de un minuto en aparecer. Después salen en pocos segundos.
- Los mismos de la [versión para Mac](../mac/README.md#límites).
- La ventana necesita Microsoft Edge WebView2, que Windows 11 ya trae. En un Windows 10 sin él, la app avisa.
