use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::{env, fs, io, mem, ptr};

use serde_json::{Value, json};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{CreateDirectoryW, GetVolumeInformationW, GetVolumePathNameW};
use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CTRL_C_EVENT, FreeConsole, GenerateConsoleCtrlEvent, GetStdHandle,
    STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler, SetStdHandle,
};
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateMutexW, GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW, SW_SHOWNORMAL};

use crate::rutas::Rutas;

pub const EQUIPO: &str = "PC";
/// Carpeta de trabajo; ver `rutas.rs`. Está en la misma ruta en todos los PC y sin tildes: MySQL
/// y otros programas no abren rutas con letras que falten en el idioma de Windows.
pub const TRABAJO: &str = r"C:\ProgramData\Alforja";

fn ancho(texto: impl AsRef<OsStr>) -> Vec<u16> {
    texto.as_ref().encode_wide().chain([0]).collect()
}

// --- Procesos -------------------------------------------------------------------------------

/// Cada programa vive en un «trabajo» de Windows, que alcanza también a sus hijos. Si la app
/// desaparece, el sistema cierra el trabajo y con él todo lo que tenía adentro.
/// Sirve igual para cualquier otro HANDLE que haya que cerrar.
struct Trabajo(HANDLE);
// SAFETY: un HANDLE es un número válido en todo el proceso; Windows admite usarlo desde cualquier hilo.
unsafe impl Send for Trabajo {}
impl Drop for Trabajo {
    fn drop(&mut self) {
        // SAFETY: lo creamos nosotros y solo se cierra aquí.
        unsafe { CloseHandle(self.0) };
    }
}

static TRABAJOS: LazyLock<Mutex<HashMap<u32, Trabajo>>> = LazyLock::new(Default::default);

/// Consola propia y sin ventana: así se le puede mandar Control+C solo a ese programa.
pub fn separar(c: &mut Command) {
    c.creation_flags(CREATE_NO_WINDOW);
}

pub fn adoptar(pid: u32) -> io::Result<()> {
    // SAFETY: las estructuras miden lo que se indica y los HANDLE se comprueban antes de usarse.
    unsafe {
        let trabajo = CreateJobObjectW(ptr::null(), ptr::null());
        if trabajo.is_null() {
            return Err(io::Error::last_os_error());
        }
        let trabajo = Trabajo(trabajo);
        let mut limites: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = mem::zeroed();
        limites.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let listo = SetInformationJobObject(
            trabajo.0,
            JobObjectExtendedLimitInformation,
            (&raw const limites).cast(),
            mem::size_of_val(&limites) as u32,
        );
        if listo == 0 {
            return Err(io::Error::last_os_error());
        }
        let proceso = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
        if proceso.is_null() {
            return Err(io::Error::last_os_error());
        }
        let asignado = AssignProcessToJobObject(trabajo.0, proceso);
        let error = io::Error::last_os_error();
        CloseHandle(proceso);
        if asignado == 0 {
            return Err(error);
        }
        TRABAJOS.lock().unwrap().insert(pid, trabajo);
        Ok(())
    }
}

pub fn soltar(pid: u32) {
    TRABAJOS.lock().unwrap().remove(&pid);
}

/// Windows no tiene una orden de cierre para programas sin ventana; la más parecida es
/// Control+C. Solo puede mandarla quien esté en la misma consola, así que va un ayudante.
pub fn pedir_cierre(pid: u32) {
    if let Ok(yo) = env::current_exe() {
        let _ = Command::new(yo).args(["--cerrar", &pid.to_string()]).spawn();
    }
}

/// Cuerpo del ayudante `--cerrar`.
pub fn mandar_control_c(pid: u32) {
    // SAFETY: son llamadas con números; el ayudante ignora la señal que él mismo manda.
    unsafe {
        FreeConsole();
        if AttachConsole(pid) != 0 {
            SetConsoleCtrlHandler(None, 1);
            GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0);
        }
    }
}

/// La app no abre consola propia; para `--sin-ventana` se usa la de quien la llamó.
pub fn usar_la_consola() {
    // Unirse a la consola cambia las salidas; si ya iban a un archivo, se dejan como estaban.
    // SAFETY: los HANDLE son los del propio proceso; si no hay consola, no hace nada.
    unsafe {
        let antes = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].map(|s| (s, GetStdHandle(s)));
        AttachConsole(ATTACH_PARENT_PROCESS);
        for (salida, valor) in antes {
            if !valor.is_null() && valor != INVALID_HANDLE_VALUE {
                SetStdHandle(salida, valor);
            }
        }
    }
}

/// Quien abrió la app pudo dejar Control+C desactivado, y los programas lo heredarían.
pub fn aceptar_control_c() {
    // SAFETY: sin función, solo cambia ese ajuste del proceso.
    unsafe { SetConsoleCtrlHandler(None, 0) };
}

pub fn forzar_cierre(pid: u32) {
    if let Some(t) = TRABAJOS.lock().unwrap().get(&pid) {
        // SAFETY: el HANDLE sigue abierto mientras esté en la lista.
        unsafe { TerminateJobObject(t.0, 1) };
    }
}

#[cfg(test)]
fn vive(pid: u32) -> bool {
    contabilidad(pid).is_some_and(|c| c.ActiveProcesses > 0)
}

fn contabilidad(pid: u32) -> Option<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION> {
    let trabajos = TRABAJOS.lock().unwrap();
    let t = trabajos.get(&pid)?;
    // SAFETY: la estructura mide lo que se indica.
    unsafe {
        let mut c: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = mem::zeroed();
        let bien = QueryInformationJobObject(
            t.0,
            JobObjectBasicAccountingInformation,
            (&raw mut c).cast(),
            mem::size_of_val(&c) as u32,
            ptr::null_mut(),
        );
        (bien != 0).then_some(c)
    }
}

pub async fn orden_de_cierre() {
    let _ = tokio::signal::ctrl_c().await;
}

/// Memoria (bytes) y tiempo de procesador (nanosegundos) de un programa y sus hijos.
pub fn consumo(pid: u32) -> (u64, u64) {
    let Some(c) = contabilidad(pid) else { return (0, 0) };
    // Windows cuenta en unidades de 100 nanosegundos.
    let tiempo = (c.TotalUserTime + c.TotalKernelTime) as u64 * 100;
    let memoria = miembros(pid).into_iter().map(memoria_de).sum();
    (memoria, tiempo)
}

fn miembros(pid: u32) -> Vec<u32> {
    #[repr(C)]
    struct Lista {
        asignados: u32,
        cuantos: u32,
        ids: [usize; 256],
    }
    let trabajos = TRABAJOS.lock().unwrap();
    let Some(t) = trabajos.get(&pid) else { return vec![] };
    // SAFETY: `Lista` repite la forma de JOBOBJECT_BASIC_PROCESS_ID_LIST con espacio para 256.
    unsafe {
        let mut l: Lista = mem::zeroed();
        QueryInformationJobObject(
            t.0,
            JobObjectBasicProcessIdList,
            (&raw mut l).cast(),
            mem::size_of::<Lista>() as u32,
            ptr::null_mut(),
        );
        l.ids[..(l.cuantos as usize).min(256)].iter().map(|p| *p as u32).collect()
    }
}

fn memoria_de(pid: u32) -> u64 {
    // SAFETY: el HANDLE se comprueba y se cierra; la estructura mide lo que se indica.
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return 0;
        }
        let mut m: PROCESS_MEMORY_COUNTERS = mem::zeroed();
        K32GetProcessMemoryInfo(p, &mut m, mem::size_of_val(&m) as u32);
        CloseHandle(p);
        m.WorkingSetSize as u64
    }
}

pub fn entorno() -> Vec<(&'static str, String)> {
    let sistema = env::var("SystemRoot").unwrap_or(r"C:\Windows".into());
    let mut e = vec![("PATH", format!(r"{sistema}\System32;{sistema}")), ("LANG", "es_CO.UTF-8".into())];
    // Sin estas, Node, Go y los controladores de la tarjeta gráfica fallan de formas raras.
    for clave in [
        "SystemRoot", "SystemDrive", "windir", "ComSpec", "PATHEXT", "ProgramData", "ProgramFiles",
        "NUMBER_OF_PROCESSORS", "PROCESSOR_ARCHITECTURE", "OS",
    ] {
        if let Ok(v) = env::var(clave) {
            e.push((clave, v));
        }
    }
    e
}

// --- Equipo ---------------------------------------------------------------------------------

pub fn memoria_total() -> u64 {
    // SAFETY: la estructura lleva su tamaño, como pide Windows.
    unsafe {
        let mut m: MEMORYSTATUSEX = mem::zeroed();
        m.dwLength = mem::size_of_val(&m) as u32;
        GlobalMemoryStatusEx(&mut m);
        m.ullTotalPhys
    }
}

pub fn equipo() -> Value {
    // «Microsoft Windows [Versión 10.0.26100.1]»: la palabra cambia con el idioma.
    let ver = Command::new("cmd").args(["/c", "ver"]).creation_flags(CREATE_NO_WINDOW).output();
    let ver = ver.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let version = ver.split([' ', ']']).find(|p| p.starts_with("10.")).unwrap_or("10.0").to_string();
    // Windows 11 sigue diciendo 10.0; se distingue por el número de compilación.
    let compilacion = version.split('.').nth(2).and_then(|c| c.parse::<u32>().ok()).unwrap_or(0);
    json!({
        "Name": env::var("COMPUTERNAME").unwrap_or_default(),
        "OperatingSystem": if compilacion >= 22000 { "Windows 11" } else { "Windows 10" },
        "OSType": "windows",
        "KernelVersion": version,
        "Architecture": "x86_64",
    })
}

pub fn abrir(que: &OsStr) {
    let (verbo, que) = (ancho("open"), ancho(que));
    // SAFETY: los textos terminan en NUL y viven hasta el final de la llamada.
    unsafe {
        ShellExecuteW(ptr::null_mut(), verbo.as_ptr(), que.as_ptr(), ptr::null(), ptr::null(), SW_SHOWNORMAL)
    };
}

/// Para lo que falla antes de tener ventana: sin esto la app simplemente no abriría.
pub fn avisar_sin_ventana(mensaje: &str) {
    let (titulo, texto) = (ancho("Alforja"), ancho(mensaje));
    // SAFETY: los textos terminan en NUL y viven hasta el final de la llamada.
    unsafe { MessageBoxW(ptr::null_mut(), texto.as_ptr(), titulo.as_ptr(), MB_ICONERROR) };
}

// --- Disco ----------------------------------------------------------------------------------

pub fn revisar_disco(ruta: &Path) -> Result<(), String> {
    let formato = formato_de_disco(ruta).map_err(|e| e.to_string())?;
    if formato == "NTFS" || formato == "ReFS" {
        return Ok(());
    }
    Err(format!(
        "El disco está en formato {formato} y Alforja necesita NTFS. \
         Copia la carpeta a un disco con formato NTFS (se elige al formatear el disco)."
    ))
}

fn formato_de_disco(ruta: &Path) -> io::Result<String> {
    let ruta = ancho(ruta);
    let (mut raiz, mut nombre) = ([0u16; 512], [0u16; 64]);
    // SAFETY: los búferes miden lo que se indica y la ruta termina en NUL.
    unsafe {
        if GetVolumePathNameW(ruta.as_ptr(), raiz.as_mut_ptr(), raiz.len() as u32) == 0
            || GetVolumeInformationW(
                raiz.as_ptr(),
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                nombre.as_mut_ptr(),
                nombre.len() as u32,
            ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    let fin = nombre.iter().position(|c| *c == 0).unwrap_or(nombre.len());
    Ok(String::from_utf16_lossy(&nombre[..fin]))
}

/// Crea la carpeta de datos. En un disco externo la abre a cualquier cuenta: si no, lo que
/// guarda una puede quedar de solo lectura para las demás, y el disco no serviría en otro PC.
pub fn crear_datos(ruta: &Path) -> io::Result<()> {
    if ruta.exists() {
        return Ok(());
    }
    fs::create_dir_all(ruta)?;
    let interno = env::var("SystemDrive").unwrap_or("C:".into()).to_uppercase();
    if !ruta.to_string_lossy().to_uppercase().starts_with(&interno) {
        // S-1-5-11 son los usuarios con sesión iniciada, en cualquier idioma de Windows.
        let _ = Command::new("icacls")
            .arg(ruta)
            .args(["/grant", "*S-1-5-11:(OI)(CI)M"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    Ok(())
}

/// Las uniones de carpetas no piden permisos de administrador, a diferencia de los enlaces
/// simbólicos. Un archivo suelto se copia.
pub fn enlazar(destino: &Path, enlace: &Path) -> io::Result<()> {
    if destino.is_file() {
        return fs::copy(destino, enlace).map(|_| ());
    }
    junction::create(destino, enlace)
}

/// Identificador de la cuenta que abrió la app, como `S-1-5-21-…`.
fn mi_cuenta() -> io::Result<String> {
    // Alineado como lo pide TOKEN_USER; una cuenta ocupa menos de 100 bytes.
    let mut datos = [0u64; 32];
    // SAFETY: el búfer mide lo que se indica y vive hasta el final; Windows reserva el texto,
    // que termina en NUL y se libera aquí.
    unsafe {
        let mut permiso = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut permiso) == 0 {
            return Err(io::Error::last_os_error());
        }
        let permiso = Trabajo(permiso);
        let mut medida = 0;
        let mut texto = ptr::null_mut();
        if GetTokenInformation(
            permiso.0,
            TokenUser,
            datos.as_mut_ptr().cast(),
            mem::size_of_val(&datos) as u32,
            &mut medida,
        ) == 0
            || ConvertSidToStringSidW((*datos.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut texto)
                == 0
        {
            return Err(io::Error::last_os_error());
        }
        let largo = (0..).take_while(|i| *texto.add(*i) != 0).count();
        let cuenta = String::from_utf16_lossy(std::slice::from_raw_parts(texto, largo));
        LocalFree(texto.cast());
        Ok(cuenta)
    }
}

pub fn carpeta_privada(ruta: &Path) -> Result<(), String> {
    if fs::symlink_metadata(ruta).is_ok() {
        // Borra las uniones, no lo que hay al otro lado; una prueba lo comprueba.
        fs::remove_dir_all(ruta).map_err(|e| {
            format!(
                "No se pudo preparar «{}». Si otra cuenta de este PC tiene Alforja abierta, \
                 ciérrala. Si no, borra esa carpeta con una cuenta de administrador; ahí no hay \
                 datos tuyos.\n{e}",
                ruta.display()
            )
        })?;
    }
    // Nace ya cerrada: solo entran esta cuenta, el sistema y los administradores.
    let cuenta = mi_cuenta().map_err(|e| format!("No se pudo leer la cuenta de Windows: {e}"))?;
    let permisos = ancho(format!("D:P(A;OICI;FA;;;{cuenta})(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)"));
    let carpeta = ancho(ruta);
    // SAFETY: los textos terminan en NUL; el descriptor lo reserva Windows y se libera aquí.
    let creada = unsafe {
        let mut descriptor = ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            permisos.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            ptr::null_mut(),
        ) == 0
        {
            Err(io::Error::last_os_error())
        } else {
            let atributos = SECURITY_ATTRIBUTES {
                nLength: mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: 0,
            };
            let bien = CreateDirectoryW(carpeta.as_ptr(), &atributos);
            let error = io::Error::last_os_error();
            LocalFree(descriptor);
            if bien == 0 { Err(error) } else { Ok(()) }
        }
    };
    creada.map_err(|e| format!("No se pudo crear la carpeta de trabajo: {e}"))
}

/// Una sola Alforja por PC: la carpeta de trabajo y los puertos son los mismos para todas.
pub struct Unica(#[allow(dead_code)] Trabajo);

pub fn unica() -> Result<Unica, String> {
    let nombre = ancho(r"Global\Alforja");
    // SAFETY: el nombre termina en NUL y el HANDLE queda en manos de `Trabajo`, que lo cierra.
    unsafe {
        let m = CreateMutexW(ptr::null(), 0, nombre.as_ptr());
        let error = GetLastError();
        let m = (!m.is_null()).then(|| Trabajo(m));
        match (m, error) {
            // Con otra cuenta, Windows niega el acceso en vez de decir que ya existe.
            (_, ERROR_ALREADY_EXISTS | ERROR_ACCESS_DENIED) => {
                Err("Alforja ya está abierta en este PC.".into())
            }
            (Some(m), _) => Ok(Unica(m)),
            (None, e) => Err(io::Error::from_raw_os_error(e as i32).to_string()),
        }
    }
}

/// En Windows valen los permisos de la carpeta. No se cierran a un usuario porque los datos
/// viajan en el disco, y en otro PC ese usuario no existe.
pub fn opciones_privadas() -> fs::OpenOptions {
    fs::OpenOptions::new()
}

pub fn copiar(origen: &Path, destino: &Path) -> io::Result<()> {
    fs::create_dir_all(destino)?;
    for e in fs::read_dir(origen)? {
        let e = e?;
        let a = destino.join(e.file_name());
        if e.file_type()?.is_dir() {
            copiar(&e.path(), &a)?;
        } else if !a.exists() {
            fs::copy(e.path(), &a)?;
            // La copia respalda la base: tiene que estar en el disco antes de darla por hecha.
            fs::OpenOptions::new().write(true).open(a)?.sync_all()?;
        }
    }
    Ok(())
}

pub fn completar(origen: &Path, dentro_de: &Path) {
    if let Some(nombre) = origen.file_name() {
        let _ = copiar(origen, &dentro_de.join(nombre));
    }
}

/// Renombra una carpeta. El antivirus puede tener abierto un momento lo que se acaba de crear.
pub fn mover(de: &Path, a: &Path) -> io::Result<()> {
    for _ in 0..40 {
        match fs::rename(de, a) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                std::thread::sleep(std::time::Duration::from_millis(250))
            }
            otro => return otro,
        }
    }
    fs::rename(de, a)
}

// --- Canal del motor ------------------------------------------------------------------------

pub fn canal_del_motor(_: &Rutas) -> String {
    r"\\.\pipe\alforja-motor".into()
}

pub fn escuchar(rutas: &Rutas) -> io::Result<Oyente> {
    let nombre = canal_del_motor(rutas);
    // «Primero» falla si otro programa ya se hizo pasar por el motor.
    let libre = ServerOptions::new().first_pipe_instance(true).create(&nombre)?;
    Ok(Oyente { nombre, libre })
}

/// Una tubería con nombre atiende a un cliente por instancia: al ocuparse una se abre otra.
pub struct Oyente {
    nombre: String,
    libre: NamedPipeServer,
}

impl axum::serve::Listener for Oyente {
    type Io = NamedPipeServer;
    type Addr = ();

    async fn accept(&mut self) -> (Self::Io, ()) {
        loop {
            let conectado = self.libre.connect().await;
            if let Ok(nueva) = ServerOptions::new().create(&self.nombre) {
                let usada = mem::replace(&mut self.libre, nueva);
                if conectado.is_ok() {
                    return (usada, ());
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    }

    fn local_addr(&self) -> io::Result<()> {
        Ok(())
    }
}

/// Dónde está instalada la app: junto a `Alforja.exe` va la carpeta `Programa`.
pub fn programa(exe: &Path) -> Option<PathBuf> {
    Some(exe.parent()?.join("Programa"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reconoce_el_formato_del_disco() {
        assert_eq!(formato_de_disco(Path::new(r"C:\Windows")).unwrap(), "NTFS");
    }

    #[test]
    fn lee_la_cuenta() {
        assert!(mi_cuenta().unwrap().starts_with("S-1-5-"));
    }

    #[test]
    fn borrar_la_carpeta_de_trabajo_no_borra_los_datos() {
        let t = tempfile::tempdir().unwrap();
        let (datos, trabajo) = (t.path().join("Datos Ñandú"), t.path().join("trabajo"));
        fs::create_dir(&datos).unwrap();
        fs::write(datos.join("libro.zim"), "importante").unwrap();
        carpeta_privada(&trabajo).unwrap();
        enlazar(&datos, &trabajo.join("storage")).unwrap();
        assert!(trabajo.join("storage/libro.zim").exists());
        carpeta_privada(&trabajo).unwrap();
        assert!(!trabajo.join("storage").exists());
        assert_eq!(fs::read_to_string(datos.join("libro.zim")).unwrap(), "importante");
    }

    #[test]
    fn el_trabajo_alcanza_a_los_hijos_y_mide_su_consumo() {
        let mut c = Command::new("cmd");
        c.args(["/c", "ping -n 60 127.0.0.1 > nul"]);
        separar(&mut c);
        let mut hijo = c.spawn().unwrap();
        let pid = hijo.id();
        adoptar(pid).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert!(vive(pid));
        assert!(miembros(pid).len() >= 2, "falta el hijo");
        assert!(consumo(pid).0 > 0);
        forzar_cierre(pid);
        hijo.wait().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!vive(pid));
        soltar(pid);
    }
}
