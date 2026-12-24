# Cambios frente a Project NOMAD

Alforja parte de la versión 1.35.3 de [Project NOMAD](https://github.com/Crosstalk-Solutions/project-nomad), de Crosstalk Solutions, LLC, con licencia Apache 2.0. Este archivo cumple la sección 4(b) de esa licencia, que pide avisar qué archivos se modificaron.

Cambios: Copyright 2026 Inversiones Nupa SAS, publicados con la misma [licencia](LICENSE). La traducción al español parte del trabajo de [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD), que conserva sus derechos sobre él.

## Qué cambió

- Nombre, logo e íconos.
- App nativa para Mac y Windows, sin Docker, en las carpetas `app`, `mac` y `windows`.
- Panel en español e inglés.
- Descarga de todo el contenido con un botón, en un disco externo.
- Se quitaron los paquetes de videos de creadores: su licencia no permite repartirlos en otras versiones.
- Se quitó la instalación en Linux con Docker: los guiones de `install`, el `Dockerfile` y las tareas que publicaban esas versiones. Los comentarios del código que aún los nombran se refieren al [proyecto original](https://github.com/Crosstalk-Solutions/project-nomad).
- README en doce idiomas, en la raíz y en `docs/idiomas`.
- El README y las preguntas frecuentes del original pasaron a `docs/original`.

## Archivos modificados

Cada archivo modificado que admite comentarios lo dice en su primera línea. Estos no los admiten o tienen su propio aviso:

- `README.md`
- `admin/inertia/tsconfig.json`
- `admin/package-lock.json`
- `admin/package.json`
- `admin/public/favicon-16x16.png`
- `admin/public/favicon-180x180.png`
- `admin/public/favicon-192x192.png`
- `admin/public/favicon-32x32.png`
- `admin/public/favicon-512x512.png`
- `docs/original/FAQ.md`
- `docs/original/README.md`
- `package.json`

La lista completa, con cada cambio, sale de `git diff f0786a0`.
