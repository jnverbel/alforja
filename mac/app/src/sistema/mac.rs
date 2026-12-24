use std::ffi::{CString, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use serde_json::{Value, json};

use crate::rutas::Rutas;

pub const EQUIPO: &str = "Mac";
/// Carpeta de trabajo; ver `rutas.rs`. Conserva el nombre de antes: la base de datos guarda
/// rutas que empiezan así.
pub const TRABAJO: &str = "/private/tmp/project-nomad";

// --- Procesos -------------------------------------------------------------------------------

/// Grupo propio: al apagar se alcanza también a los hijos (Ollama abre uno por modelo).
pub fn separar(c: &mut Command) {
    c.process_group(0);
}

pub fn adoptar(_pid: u32) -> io::Result<()> {
    Ok(())
}
pub fn soltar(_pid: u32) {}

pub fn pedir_cierre(pid: u32) {
    senal_al_grupo(pid, libc::SIGTERM);
}
pub fn forzar_cierre(pid: u32) {
    senal_al_grupo(pid, libc::SIGKILL);
}
/// La señal 0 no hace nada: solo pregunta si el grupo sigue vivo.
pub fn vive(pid: u32) -> bool {
    senal_al_grupo(pid, 0)
}

fn senal_al_grupo(pid: u32, senal: i32) -> bool {
    // Con 0 o 1 la señal alcanzaría a la propia app o a todo el sistema.
    if pid <= 1 {
        return false;
    }
    // SAFETY: killpg solo recibe números; el grupo lo creamos nosotros con process_group(0).
    unsafe { libc::killpg(pid as i32, senal) == 0 }
}

/// Espera la orden de cerrar cuando se usa sin ventana.
pub async fn orden_de_cierre() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminar = signal(SignalKind::terminate()).expect("señal de terminar");
    tokio::select! {
        _ = terminar.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

/// Memoria (bytes) y tiempo de procesador (nanosegundos) de un programa y sus hijos.
pub fn consumo(pid: u32) -> (u64, u64) {
    medir(&salida("/bin/ps", &["-axo", "pgid=,rss=,time="]), pid)
}

fn medir(ps: &str, grupo: u32) -> (u64, u64) {
    ps.lines()
        .filter_map(|l| {
            let mut campos = l.split_whitespace();
            (campos.next()?.parse::<u32>().ok()? == grupo).then_some(())?;
            let memoria = campos.next()?.parse::<u64>().ok()? * 1024;
            // [horas:]minutos:segundos.centésimas
            let segundos = campos
                .next()?
                .split(':')
                .try_fold(0.0, |total, parte| Some(total * 60.0 + parte.parse::<f64>().ok()?))?;
            Some((memoria, (segundos * 1e9) as u64))
        })
        .fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
}

/// Variables que el sistema necesita, sin nada del usuario.
pub fn entorno() -> Vec<(&'static str, String)> {
    vec![("PATH", "/usr/bin:/bin:/usr/sbin:/sbin".into()), ("LANG", "es_CO.UTF-8".into())]
}

// --- Equipo ---------------------------------------------------------------------------------

fn salida(programa: &str, args: &[&str]) -> String {
    Command::new(programa)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn memoria_total() -> u64 {
    salida("/usr/sbin/sysctl", &["-n", "hw.memsize"]).parse().unwrap_or(0)
}

/// Datos del equipo con los nombres que usa Docker.
pub fn equipo() -> Value {
    json!({
        "Name": salida("/usr/sbin/scutil", &["--get", "ComputerName"]),
        "OperatingSystem": format!("macOS {}", salida("/usr/bin/sw_vers", &["-productVersion"])),
        "OSType": "darwin",
        "KernelVersion": salida("/usr/sbin/sysctl", &["-n", "kern.osrelease"]),
        "Architecture": "aarch64",
    })
}

/// Solo hace falta en Windows.
pub fn indexar_consultas(_entorno: Vec<(String, String)>) {}

/// Abre una dirección o una carpeta con el programa que el usuario tenga elegido.
pub fn abrir(que: &OsStr) {
    let _ = Command::new("/usr/bin/open").arg(que).spawn();
}

/// La ventana de macOS sí muestra los fallos; ver la versión de Windows.
pub fn avisar_sin_ventana(mensaje: &str) {
    eprintln!("Error: {mensaje}");
}

// --- Disco ----------------------------------------------------------------------------------

/// Comprueba que el disco sirva para los datos.
pub fn revisar_disco(ruta: &Path) -> Result<(), String> {
    let formato = formato_de_disco(ruta).map_err(|e| e.to_string())?;
    if formato == "apfs" || formato == "hfs" {
        return Ok(());
    }
    Err(format!(
        "El disco está en formato {formato} y Alforja necesita APFS. \
         Cópialo a un disco con formato APFS (Utilidad de Discos)."
    ))
}

/// Nombre del sistema de archivos: `apfs`, `exfat`, `hfs`…
fn formato_de_disco(ruta: &Path) -> io::Result<String> {
    let ruta = CString::new(ruta.as_os_str().as_bytes())?;
    // SAFETY: `info` es una estructura simple que statfs llena, y la ruta termina en NUL.
    let info = unsafe {
        let mut info: libc::statfs = std::mem::zeroed();
        if libc::statfs(ruta.as_ptr(), &mut info) != 0 {
            return Err(io::Error::last_os_error());
        }
        info
    };
    let letras = info.f_fstypename.iter().take_while(|c| **c != 0).map(|c| *c as u8).collect();
    Ok(String::from_utf8(letras).unwrap_or_default())
}

pub fn enlazar(destino: &Path, enlace: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(destino, enlace)
}

/// Deja la carpeta vacía y solo para nuestro usuario.
pub fn carpeta_privada(ruta: &Path) -> Result<(), String> {
    if let Ok(m) = fs::symlink_metadata(ruta) {
        // SAFETY: geteuid no tiene condiciones previas.
        if !m.is_dir() || m.uid() != unsafe { libc::geteuid() } {
            return Err("Otro usuario de este Mac tiene Alforja abierta.".into());
        }
        fs::remove_dir_all(ruta).map_err(|e| e.to_string())?;
    }
    fs::DirBuilder::new()
        .mode(0o700)
        .create(ruta)
        .map_err(|e| format!("No se pudo crear la carpeta de trabajo: {e}"))
}

/// En macOS basta con el candado de los datos y los puertos.
pub struct Unica;
pub fn unica() -> Result<Unica, String> {
    Ok(Unica)
}

/// Archivo que solo puede leer nuestro usuario.
pub fn opciones_privadas() -> fs::OpenOptions {
    use std::os::unix::fs::OpenOptionsExt;
    let mut o = fs::OpenOptions::new();
    o.mode(0o600);
    o
}

/// Copia una carpeta completa. En APFS es inmediata y casi no ocupa.
pub fn copiar(origen: &Path, destino: &Path) -> io::Result<()> {
    let salida =
        Command::new("/bin/cp").arg("-Rc").args([origen, destino]).output()?;
    if salida.status.success() {
        return Ok(());
    }
    Err(io::Error::other(String::from_utf8_lossy(&salida.stderr).into_owned()))
}

/// Copia una carpeta dentro de otra sin pisar nada que ya esté.
pub fn completar(origen: &Path, dentro_de: &Path) {
    let _ = Command::new("/bin/cp").arg("-Rn").args([origen, dentro_de]).status();
}

pub fn mover(de: &Path, a: &Path) -> io::Result<()> {
    fs::rename(de, a)
}

/// Dónde está instalada la app: `Alforja.app/Contents/Resources`.
pub fn programa(exe: &Path) -> Option<PathBuf> {
    Some(exe.parent()?.parent()?.join("Resources"))
}

// --- Canal del motor ------------------------------------------------------------------------

/// Por dónde le habla el panel al motor. Solo entra nuestro usuario: la carpeta es privada.
pub fn canal_del_motor(rutas: &Rutas) -> String {
    rutas.trabajo.join("motor.sock").to_string_lossy().into_owned()
}

pub fn escuchar(rutas: &Rutas) -> io::Result<tokio::net::UnixListener> {
    tokio::net::UnixListener::bind(canal_del_motor(rutas))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nunca_manda_senales_a_todo_el_sistema() {
        assert!(!senal_al_grupo(0, 0));
        assert!(!senal_al_grupo(1, 0));
    }

    #[test]
    fn reconoce_el_formato_del_disco() {
        assert_eq!(formato_de_disco(Path::new("/")).unwrap(), "apfs");
    }

    #[test]
    fn medir_suma_solo_el_grupo() {
        let ps = "  42  1000   0:01.50\n  7  99  9:00.00\n  42  24  1:00:00.00\n basura\n";
        assert_eq!(medir(ps, 42), (1024 * 1024, 3_601_500_000_000));
    }
}
