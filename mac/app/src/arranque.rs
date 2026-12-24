//! Enciende Alforja en orden y la apaga en el orden contrario.

use std::fs::{self, File};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::motor::{Motor, PROGRAMAS, entorno_basico, id_nuevo};
use crate::proceso::{self, Guardia, Receta, Vigilado};
use crate::rutas::{Rutas, escribir};
use crate::{api, sistema};

pub const PUERTO_PANEL: u16 = 48080;
const PUERTO_MYSQL: u16 = 48306;
const PUERTO_COLAS: u16 = 48379;
const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn direccion() -> String {
    format!("http://127.0.0.1:{PUERTO_PANEL}")
}

/// Claves propias de cada instalación. Sin este archivo la base de datos no abre.
#[derive(Serialize, Deserialize)]
struct Claves {
    panel: String,
    base: String,
    base_root: String,
}

impl Claves {
    fn cargar(rutas: &Rutas) -> Result<Self, String> {
        let archivo = rutas.datos.join("claves.json");
        if archivo.exists() {
            let texto = fs::read_to_string(&archivo).map_err(|e| e.to_string())?;
            return serde_json::from_str(&texto)
                .map_err(|e| format!("El archivo claves.json está dañado: {e}"));
        }
        if rutas.base("mysql").exists() {
            return Err("Falta claves.json en «Alforja Datos». Sin ese archivo no se puede abrir \
                        la base de datos; recupéralo de un respaldo."
                .into());
        }
        let claves = Self { panel: id_nuevo(), base: id_nuevo(), base_root: id_nuevo() };
        let texto = serde_json::to_string_pretty(&claves).map_err(|e| e.to_string())?;
        escribir_privado(&archivo, &texto)?;
        Ok(claves)
    }
}

fn escribir_privado(archivo: &Path, texto: &str) -> Result<(), String> {
    escribir(archivo, texto.as_bytes())
        .map_err(|e| format!("No se pudo escribir «{}»: {e}", archivo.display()))
}

/// Impide abrir dos veces los mismos datos. Se libera al soltar el archivo.
fn candado(rutas: &Rutas) -> Result<File, String> {
    let f = File::create(rutas.datos.join(".candado"))
        .map_err(|e| format!("No se puede escribir en «{}»: {e}", rutas.datos.display()))?;
    if f.try_lock().is_err() {
        return Err("Alforja ya está abierta con estos datos.".into());
    }
    Ok(f)
}

/// Si la app se cerró a la fuerza, el guardia puede estar terminando de apagar.
async fn esperar_puertos_libres() -> Result<(), String> {
    let limite = Instant::now() + Duration::from_secs(35);
    loop {
        let ocupado = [PUERTO_PANEL, PUERTO_MYSQL, PUERTO_COLAS]
            .into_iter()
            .chain(PROGRAMAS.iter().map(|p| p.puerto))
            .find(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, *p)).is_err());
        match ocupado {
            None => return Ok(()),
            Some(p) if Instant::now() > limite => {
                return Err(format!("Otro programa está usando el puerto {p} de este {}.", sistema::EQUIPO));
            }
            _ => tokio::time::sleep(Duration::from_millis(300)).await,
        }
    }
}

pub struct Nomad {
    motor: Motor,
    /// En orden de encendido; se apagan al revés.
    base: Vec<Vigilado>,
    panel: Vec<Vigilado>,
    _candado: File,
    _unica: sistema::Unica,
}

impl Nomad {
    pub async fn encender(rutas: Rutas, avisar: impl Fn(&str)) -> Result<Self, String> {
        avisar("Preparando el disco");
        let unica = sistema::unica()?;
        if let Some(anterior) = rutas.datos_anteriores() {
            // Con la app anterior abierta, moverle la carpeta la dañaría.
            esperar_puertos_libres()
                .await
                .map_err(|e| format!("Si NOMAD está abierta, ciérrala y vuelve a intentar. {e}"))?;
            sistema::mover(&anterior, &rutas.datos)
                .map_err(|e| format!("No se pudo renombrar «{}»: {e}", anterior.display()))?;
        }
        sistema::crear_datos(&rutas.datos)
            .map_err(|e| format!("No se pudo escribir en «{}»: {e}", rutas.datos.display()))?;
        let candado = candado(&rutas)?;
        esperar_puertos_libres().await?;
        rutas.preparar(VERSION)?;
        let rutas = rutas.vista();
        let claves = Claves::cargar(&rutas)?;
        let guardia = Guardia::iniciar().map_err(|e| e.to_string())?;
        sembrar(&rutas)?;
        let motor = Motor::abrir(rutas.clone(), guardia.clone())?;
        let mut nomad = Self { motor, base: vec![], panel: vec![], _candado: candado, _unica: unica };
        match nomad.pasos(&rutas, &claves, &guardia, avisar).await {
            Ok(()) => Ok(nomad),
            Err(e) => {
                nomad.apagar().await;
                Err(e)
            }
        }
    }

    async fn pasos(
        &mut self,
        rutas: &Rutas,
        claves: &Claves,
        guardia: &Guardia,
        avisar: impl Fn(&str),
    ) -> Result<(), String> {
        let vigilar = |r: Receta| Vigilado::encender(r, guardia.clone());

        // Falta la base pero hay copia: se cortó mientras se restauraba.
        let restaurable =
            rutas.base("actualizando").exists() && rutas.base("mysql.respaldo").exists();
        if !rutas.base("mysql").exists() && !restaurable {
            avisar("Creando la base de datos");
            crear_base(rutas, guardia).await?;
        }
        let construccion = fs::read_to_string(rutas.panel().join("CONSTRUCCION"))
            .map_err(|_| "La app está incompleta. Descárgala de nuevo.".to_string())?;
        let actualizar =
            fs::read_to_string(rutas.base("esquema")).ok().as_deref() != Some(&construccion);
        if actualizar {
            respaldar_base(rutas).await?;
        }
        avisar("Abriendo la base de datos");
        let mysql = receta_mysql(rutas, claves)?;
        let registro = mysql.registro.clone();
        self.base.push(vigilar(receta_colas(rutas)).await.map_err(|e| e.to_string())?);
        self.base.push(vigilar(mysql).await.map_err(|e| e.to_string())?);
        esperar("la base de datos", &registro, || saluda(PUERTO_MYSQL, b"", b"caching_sha2_password")).await?;
        let colas = rutas.registros().join("colas.log");
        esperar("las tareas de fondo", &colas, || saluda(PUERTO_COLAS, b"PING\r\n", b"+PONG")).await?;

        api::servir(self.motor.clone()).map_err(|e| format!("No abrió el motor: {e}"))?;
        // Mientras se actualiza la base, van encendiendo la biblioteca y la IA.
        let motor = self.motor.clone();
        let aplicaciones = tokio::spawn(async move { motor.encender_pendientes().await });
        let construccion = actualizar.then_some(construccion);
        let resultado = self.panel(rutas, claves, guardia, construccion, avisar).await;
        let _ = aplicaciones.await;
        resultado
    }

    async fn panel(
        &mut self,
        rutas: &Rutas,
        claves: &Claves,
        guardia: &Guardia,
        // Los cambios de la base solo llegan con una versión nueva de la app.
        construccion: Option<String>,
        avisar: impl Fn(&str),
    ) -> Result<(), String> {
        if let Some(construccion) = construccion {
            avisar("Actualizando la base de datos");
            for (paso, args) in [
                ("migraciones", &["migration:run", "--force"][..]),
                ("catalogo", &["db:seed"][..]),
            ] {
                let mut orden = vec!["ace.js"];
                orden.extend(args);
                correr(receta_panel(rutas, claves, paso, &orden), guardia).await?;
            }
            escribir_privado(&rutas.base("esquema"), &construccion)?;
            let _ = fs::remove_file(rutas.base("actualizando"));
        }

        avisar("Abriendo el panel");
        let mut web = receta_panel(rutas, claves, "panel", &["bin/server.js"]);
        // El servidor del panel no termina por sí solo, y lo importante ya está en la base.
        web.gracia = Duration::from_secs(3);
        let tareas = receta_panel(rutas, claves, "tareas", &["ace.js", "queue:work", "--all"]);
        let registro = web.registro.clone();
        for r in [web, tareas] {
            let v = Vigilado::encender(r, guardia.clone()).await.map_err(|e| e.to_string())?;
            self.panel.push(v);
        }
        esperar("el panel", &registro, panel_responde).await
    }

    pub async fn apagar(&mut self) {
        // Primero quien escribe; las bases de datos, de últimas.
        let panel: Vec<_> = self.panel.drain(..).map(|v| tokio::spawn(v.detener())).collect();
        for t in panel {
            let _ = t.await;
        }
        self.motor.cerrar().await;
        while let Some(v) = self.base.pop() {
            v.detener().await;
        }
        let _ = fs::remove_dir_all(&self.motor.rutas.trabajo);
    }
}

/// La primera vez deja un artículo de muestra y el mapa del mundo, para que la biblioteca y
/// los mapas abran sin internet.
fn sembrar(rutas: &Rutas) -> Result<(), String> {
    let copiar = |carpeta: &str| {
        sistema::completar(&rutas.recursos.join("semilla").join(carpeta), &rutas.contenido());
    };
    if !rutas.datos.join("motor.json").exists() {
        copiar("zim");
    }
    if !rutas.contenido().join("maps/nomad-base-styles.json").exists() {
        copiar("maps");
    }
    Ok(())
}

fn texto(ruta: impl AsRef<Path>) -> String {
    ruta.as_ref().to_string_lossy().into_owned()
}

async fn crear_base(rutas: &Rutas, guardia: &Guardia) -> Result<(), String> {
    // Se crea a un lado y se renombra: si se interrumpe, no queda una base a medias.
    let nueva = rutas.base("mysql.nueva");
    if nueva.exists() {
        fs::remove_dir_all(&nueva).map_err(|e| e.to_string())?;
    }
    let _ = fs::remove_file(rutas.base("esquema"));
    let creacion = Receta {
        nombre: "creación de la base".into(),
        args: vec![
            "--no-defaults".into(),
            "--initialize-insecure".into(),
            format!("--basedir={}", texto(rutas.componente("mysql"))),
            format!("--datadir={}", texto(&nueva)),
        ]
        .into_iter()
        .chain(mysql_de_windows())
        .collect(),
        programa: rutas.ejecutable("mysql/bin/mysqld"),
        entorno: entorno_basico(rutas),
        carpeta: rutas.trabajo.clone(),
        registro: rutas.registros().join("base-creacion.log"),
        gracia: Duration::from_secs(5),
        despedida: None,
    };
    correr(creacion, guardia).await?;
    sistema::mover(&nueva, &rutas.base("mysql")).map_err(|e| e.to_string())
}

/// Copia la base antes de cambiarla. En APFS la copia es inmediata y casi no ocupa. Si la vez
/// anterior se cortó a la mitad, vuelve a esa copia: repetir un cambio a medias fallaría.
async fn respaldar_base(rutas: &Rutas) -> Result<(), String> {
    let (base, respaldo) = (rutas.base("mysql"), rutas.base("mysql.respaldo"));
    let marca = rutas.base("actualizando");
    let borrar = |r: &Path| match fs::remove_dir_all(r) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    if marca.exists() && respaldo.exists() {
        // Primero la copia completa a un lado; la base dañada solo se quita al final.
        let nueva = rutas.base("mysql.nueva");
        borrar(&nueva)?;
        clonar(&respaldo, &nueva).await?;
        borrar(&base)?;
        return sistema::mover(&nueva, &base).map_err(|e| e.to_string());
    }
    let nuevo = rutas.base("mysql.respaldo.nuevo");
    borrar(&nuevo)?;
    clonar(&base, &nuevo).await?;
    borrar(&respaldo)?;
    sistema::mover(&nuevo, &respaldo).map_err(|e| e.to_string())?;
    escribir_privado(&marca, "")
}

async fn clonar(origen: &Path, destino: &Path) -> Result<(), String> {
    let (origen, destino) = (origen.to_path_buf(), destino.to_path_buf());
    tokio::task::spawn_blocking(move || sistema::copiar(&origen, &destino))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("No se pudo copiar la base de datos.\n{e}"))
}

/// En Windows, MySQL escribe su registro en la carpeta de datos y abre un segundo proceso que
/// lo vigila. Ambas cosas ya las hace la app.
fn mysql_de_windows() -> Vec<String> {
    if cfg!(windows) { vec!["--console".into(), "--no-monitor".into()] } else { vec![] }
}

fn receta_mysql(rutas: &Rutas, claves: &Claves) -> Result<Receta, String> {
    // Las claves son hexadecimales (id_nuevo), así que no hay comillas que escapar. El archivo
    // se queda toda la sesión porque MySQL lo vuelve a leer si se reinicia, y va con los datos
    // porque macOS limpia /tmp cada tres días.
    let inicio = rutas.base("inicio.sql");
    let (base, root) = (&claves.base, &claves.base_root);
    let sql = format!(
        "ALTER USER 'root'@'localhost' IDENTIFIED BY '{root}';\n\
         CREATE DATABASE IF NOT EXISTS nomad;\n\
         CREATE USER IF NOT EXISTS 'nomad_user'@'%' IDENTIFIED BY '{base}';\n\
         GRANT ALL ON nomad.* TO 'nomad_user'@'%';\n"
    );
    escribir_privado(&inicio, &sql)?;
    Ok(Receta {
        nombre: "base de datos".into(),
        programa: rutas.ejecutable("mysql/bin/mysqld"),
        args: vec![
            "--no-defaults".into(),
            format!("--basedir={}", texto(rutas.componente("mysql"))),
            format!("--datadir={}", texto(rutas.base("mysql"))),
            format!("--init-file={}", texto(inicio)),
            #[cfg(unix)]
            format!("--socket={}", texto(rutas.trabajo.join("mysql.sock"))),
            format!("--port={PUERTO_MYSQL}"),
            "--bind-address=127.0.0.1".into(),
            "--mysqlx=OFF".into(),
            "--disable-log-bin".into(),
            "--performance-schema=OFF".into(),
        ]
        .into_iter()
        .chain(mysql_de_windows())
        .collect(),
        entorno: entorno_basico(rutas),
        carpeta: rutas.trabajo.clone(),
        registro: rutas.registros().join("base.log"),
        gracia: Duration::from_secs(60),
        despedida: None,
    })
}

fn receta_colas(rutas: &Rutas) -> Receta {
    let datos = rutas.base("colas");
    let _ = fs::create_dir_all(&datos);
    let args = format!(
        "--port {PUERTO_COLAS} --bind 127.0.0.1 --appendonly yes --maxmemory-policy noeviction --dir ."
    );
    Receta {
        nombre: "tareas de fondo".into(),
        programa: rutas.ejecutable("valkey/valkey-server"),
        args: args.split(' ').map(String::from).collect(),
        entorno: entorno_basico(rutas),
        carpeta: datos,
        registro: rutas.registros().join("colas.log"),
        gracia: Duration::from_secs(20),
        // En Windows, Valkey no atiende Control+C.
        despedida: cfg!(windows).then_some((PUERTO_COLAS, "SHUTDOWN\r\n")),
    }
}

fn receta_panel(rutas: &Rutas, claves: &Claves, nombre: &str, orden: &[&str]) -> Receta {
    let mut entorno = entorno_basico(rutas);
    entorno.extend(
        [
            ("NODE_ENV", "production".to_string()),
            ("NOMAD_NATIVE", "1".into()),
            ("PORT", PUERTO_PANEL.to_string()),
            ("HOST", "127.0.0.1".into()),
            ("URL", direccion()),
            ("LOG_LEVEL", "info".into()),
            ("APP_KEY", claves.panel.clone()),
            ("NOMAD_STORAGE_PATH", texto(rutas.trabajo.join("storage"))),
            ("DOCKER_SOCKET", sistema::canal_del_motor(rutas)),
            ("PMTILES_BINARY", texto(rutas.ejecutable("pmtiles/pmtiles"))),
            ("DB_HOST", "127.0.0.1".into()),
            ("DB_PORT", PUERTO_MYSQL.to_string()),
            ("DB_DATABASE", "nomad".into()),
            ("DB_USER", "nomad_user".into()),
            ("DB_PASSWORD", claves.base.clone()),
            ("DB_SSL", "false".into()),
            ("REDIS_HOST", "127.0.0.1".into()),
            ("REDIS_PORT", PUERTO_COLAS.to_string()),
        ]
        .map(|(k, v)| (k.to_string(), v)),
    );
    let mut args = vec![];
    if cfg!(windows) {
        // Para soltar los libros antes de borrarlos; ver `windows_files.ts`.
        args.push("--expose-gc".into());
    }
    args.push(texto(rutas.panel().join(orden[0])));
    args.extend(orden[1..].iter().map(|a| a.to_string()));
    Receta {
        nombre: nombre.into(),
        programa: rutas.ejecutable("node/node"),
        args,
        entorno,
        carpeta: rutas.trabajo.clone(),
        registro: rutas.registros().join(format!("{nombre}.log")),
        gracia: Duration::from_secs(15),
        despedida: None,
    }
}

/// Corre un paso de una sola vez y falla con el final de su registro.
async fn correr(r: Receta, guardia: &Guardia) -> Result<(), String> {
    let mut comando = r.comando();
    comando
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    let hijo = proceso::abrir(&mut comando)
        .map_err(|e| format!("No se pudo abrir {}: {e}", r.nombre))?;
    let pid = hijo.id().unwrap_or_default();
    guardia.anotar(pid, r.gracia);
    let salida = hijo.wait_with_output().await;
    guardia.olvidar(pid);
    let salida = salida.map_err(|e| format!("Se interrumpió {}: {e}", r.nombre))?;
    let todo = [salida.stdout, salida.stderr].concat();
    let _ = fs::write(&r.registro, &todo);
    if salida.status.success() {
        return Ok(());
    }
    Err(format!("Falló el paso «{}».\n{}", r.nombre, final_de(&String::from_utf8_lossy(&todo))))
}

fn final_de(texto: &str) -> String {
    let lineas: Vec<&str> = texto.lines().collect();
    lineas[lineas.len().saturating_sub(6)..].join("\n")
}

async fn esperar<F: Future<Output = bool>>(
    que: &str,
    registro: &Path,
    listo: impl Fn() -> F,
) -> Result<(), String> {
    // Un disco mecánico externo puede tardar bastante la primera vez.
    let limite = Instant::now() + Duration::from_secs(180);
    while Instant::now() < limite {
        if listo().await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    let detalle = fs::read_to_string(registro).unwrap_or_default();
    Err(format!("No respondió {que}.\n{}", final_de(&detalle)))
}

/// Las bases abren el puerto antes de estar listas, así que se espera su respuesta. MySQL
/// saluda primero, con el nombre de su método de ingreso; las tareas contestan a un PING.
async fn saluda(puerto: u16, pregunta: &[u8], respuesta: &[u8]) -> bool {
    let intento = async {
        let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).await?;
        c.write_all(pregunta).await?;
        let mut leido = [0u8; 256];
        let n = c.read(&mut leido).await?;
        std::io::Result::Ok(leido[..n].windows(respuesta.len()).any(|v| v == respuesta))
    };
    matches!(tokio::time::timeout(Duration::from_secs(2), intento).await, Ok(Ok(true)))
}

/// Pide una página real: `/api/health` contesta bien aunque las pantallas fallen.
async fn panel_responde() -> bool {
    let pedir = async {
        let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, PUERTO_PANEL)).await?;
        c.write_all(b"GET /home HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").await?;
        let mut inicio = [0u8; 12];
        c.read_exact(&mut inicio).await?;
        std::io::Result::Ok(inicio == *b"HTTP/1.1 200")
    };
    matches!(tokio::time::timeout(Duration::from_secs(5), pedir).await, Ok(Ok(true)))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[tokio::test]
    async fn una_actualizacion_cortada_vuelve_a_la_base_anterior() {
        let t = tempfile::tempdir().unwrap();
        let ruta = || t.path().to_path_buf();
        let r = Rutas { recursos: ruta(), datos: ruta(), trabajo: ruta() };
        let dato = r.base("mysql").join("dato");
        fs::create_dir_all(r.base("mysql")).unwrap();
        fs::write(&dato, "bueno").unwrap();
        respaldar_base(&r).await.unwrap();
        fs::write(&dato, "a medias").unwrap();
        // La marca sigue ahí: el cambio no terminó.
        respaldar_base(&r).await.unwrap();
        assert_eq!(fs::read_to_string(&dato).unwrap(), "bueno");
        // Terminó bien: la siguiente vez se respalda lo nuevo, no se vuelve atrás.
        fs::write(&dato, "nuevo").unwrap();
        fs::remove_file(r.base("actualizando")).unwrap();
        respaldar_base(&r).await.unwrap();
        assert_eq!(fs::read_to_string(&dato).unwrap(), "nuevo");
        assert_eq!(fs::read_to_string(r.base("mysql.respaldo").join("dato")).unwrap(), "nuevo");
    }

    #[test]
    fn la_version_es_la_del_proyecto() {
        let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/../../package.json");
        let paquete: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(raiz).unwrap()).unwrap();
        assert_eq!(paquete["version"], VERSION);
    }

    #[test]
    fn el_candado_no_deja_abrir_dos_veces() {
        let t = tempfile::tempdir().unwrap();
        let r = Rutas { recursos: t.path().into(), datos: t.path().into(), trabajo: t.path().into() };
        let primero = candado(&r).unwrap();
        assert!(candado(&r).is_err());
        drop(primero);
        assert!(candado(&r).is_ok());
    }

    #[test]
    fn sin_claves_no_se_pisa_una_base_existente() {
        let t = tempfile::tempdir().unwrap();
        let r = Rutas { recursos: t.path().into(), datos: t.path().into(), trabajo: t.path().into() };
        fs::create_dir_all(r.base("mysql")).unwrap();
        assert!(Claves::cargar(&r).is_err());
        fs::remove_dir(r.base("mysql")).unwrap();
        let a = Claves::cargar(&r).unwrap();
        assert_eq!(a.base, Claves::cargar(&r).unwrap().base);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let permisos = fs::metadata(t.path().join("claves.json")).unwrap().permissions();
            assert_eq!(permisos.mode() & 0o777, 0o600);
        }
    }
}
