//! Procesos vigilados: se reinician si se caen y se apagan todos con la app, incluso si la
//! app se cierra a la fuerza.

use std::net::Ipv4Addr;
use std::fs::{self, File};
#[cfg(unix)]
use std::io::BufRead;
use std::io::Write;
use std::path::PathBuf;
use std::process::{ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use crate::sistema;

#[derive(Clone, Debug)]
pub struct Receta {
    pub nombre: String,
    pub programa: PathBuf,
    pub args: Vec<String>,
    pub entorno: Vec<(String, String)>,
    pub carpeta: PathBuf,
    pub registro: PathBuf,
    /// Cuánto se espera un cierre ordenado antes de forzarlo.
    pub gracia: Duration,
    /// Para lo que no atiende la orden del sistema: puerto y mensaje con que se le pide cerrar.
    pub despedida: Option<(u16, &'static str)>,
}

impl Receta {
    pub fn comando(&self) -> Command {
        let mut c = std::process::Command::new(&self.programa);
        c.args(&self.args)
            .env_clear()
            .envs(self.entorno.iter().map(|(k, v)| (k, v)))
            .current_dir(&self.carpeta)
            .stdin(Stdio::null());
        sistema::separar(&mut c);
        Command::from(c)
    }

    fn lanzar(&self) -> std::io::Result<Child> {
        // El registro empieza de cero en cada arranque; se conserva el anterior.
        let _ = fs::rename(&self.registro, self.registro.with_extension("anterior.log"));
        let salida = File::create(&self.registro)?;
        let errores = salida.try_clone()?;
        abrir(self.comando().stdout(salida).stderr(errores))
    }
}

/// Enciende un programa y lo deja bajo control, con sus hijos.
pub fn abrir(comando: &mut Command) -> std::io::Result<Child> {
    let mut hijo = comando.spawn()?;
    if let Err(e) = sistema::adoptar(hijo.id().unwrap_or_default())
        && hijo.try_wait()?.is_none()
    {
        // Sin control sobre él, podría quedar encendido al cerrar la app.
        let _ = hijo.start_kill();
        return Err(e);
    }
    Ok(hijo)
}

#[derive(Clone, Debug, Default)]
pub struct Estado {
    pub pid: Option<u32>,
    pub desde: Option<SystemTime>,
    pub codigo: i32,
    pub reinicios: u32,
}

pub struct Vigilado {
    parar: watch::Sender<bool>,
    tarea: JoinHandle<()>,
    estado: Arc<Mutex<Estado>>,
}

impl Vigilado {
    /// Enciende el programa y lo mantiene encendido hasta `detener`.
    pub async fn encender(receta: Receta, guardia: Guardia) -> std::io::Result<Self> {
        let (parar, senal) = watch::channel(false);
        let estado = Arc::new(Mutex::new(Estado::default()));
        let (listo, primero) = oneshot::channel();
        let tarea = tokio::spawn(mantener(receta, guardia, estado.clone(), senal, listo));
        primero.await.unwrap_or_else(|_| Err(std::io::Error::other("no arrancó")))?;
        Ok(Self { parar, tarea, estado })
    }

    pub fn estado(&self) -> Estado {
        self.estado.lock().unwrap().clone()
    }

    pub async fn detener(self) {
        let _ = self.parar.send(true);
        let _ = self.tarea.await;
    }
}

async fn mantener(
    receta: Receta,
    guardia: Guardia,
    estado: Arc<Mutex<Estado>>,
    mut senal: watch::Receiver<bool>,
    listo: oneshot::Sender<std::io::Result<()>>,
) {
    let mut listo = Some(listo);
    let mut espera = Duration::from_secs(1);
    loop {
        let inicio = Instant::now();
        match receta.lanzar() {
            Ok(mut hijo) => {
                let pid = hijo.id().unwrap_or_default();
                guardia.anotar(pid, receta.gracia);
                {
                    let mut e = estado.lock().unwrap();
                    e.pid = Some(pid);
                    e.desde = Some(SystemTime::now());
                }
                if let Some(l) = listo.take() {
                    let _ = l.send(Ok(()));
                }
                let salida = tokio::select! {
                    s = hijo.wait() => s,
                    _ = senal.changed() => apagar(&mut hijo, pid, &receta).await,
                };
                // Si el principal murió solo, sus hijos no deben quedar sueltos.
                sistema::forzar_cierre(pid);
                guardia.olvidar(pid);
                let mut e = estado.lock().unwrap();
                e.pid = None;
                e.codigo = salida.ok().and_then(|s| s.code()).unwrap_or(-1);
            }
            Err(error) => {
                if let Some(l) = listo.take() {
                    let _ = l.send(Err(error));
                    return;
                }
            }
        }
        if *senal.borrow() {
            return;
        }
        if inicio.elapsed() > Duration::from_secs(60) {
            espera = Duration::from_secs(1);
        }
        eprintln!("[{}] se cerró solo; se reinicia en {espera:?}", receta.nombre);
        tokio::select! {
            _ = tokio::time::sleep(espera) => {}
            _ = senal.changed() => return,
        }
        espera = (espera * 2).min(Duration::from_secs(30));
        estado.lock().unwrap().reinicios += 1;
    }
}

async fn apagar(
    hijo: &mut Child,
    pid: u32,
    receta: &Receta,
) -> std::io::Result<std::process::ExitStatus> {
    let avisado = match receta.despedida {
        Some((puerto, mensaje)) => despedir(puerto, mensaje).await.is_ok(),
        None => false,
    };
    if !avisado {
        sistema::pedir_cierre(pid);
    }
    match tokio::time::timeout(receta.gracia, hijo.wait()).await {
        Ok(s) => s,
        Err(_) => {
            sistema::forzar_cierre(pid);
            hijo.wait().await
        }
    }
}

async fn despedir(puerto: u16, mensaje: &str) -> std::io::Result<()> {
    let conexion = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto));
    let mut c = tokio::time::timeout(Duration::from_secs(2), conexion).await??;
    c.write_all(mensaje.as_bytes()).await?;
    // Se espera a que cuelgue: cerrar antes podría descartar el mensaje.
    let _ = tokio::time::timeout(Duration::from_secs(5), c.read(&mut [0; 64])).await;
    Ok(())
}

/// Proceso aparte que recuerda qué está encendido. Si la app desaparece sin despedirse, se
/// cierra la tubería que los une y el guardia apaga lo que haya quedado. En Windows no hace
/// falta: de eso se encarga el sistema (ver `sistema/windows.rs`).
#[derive(Clone)]
pub struct Guardia(Option<Arc<Mutex<ChildStdin>>>);

impl Guardia {
    pub fn iniciar() -> std::io::Result<Self> {
        if cfg!(windows) {
            return Ok(Self(None));
        }
        let mut c = std::process::Command::new(std::env::current_exe()?);
        c.arg("--guardia").stdin(Stdio::piped()).stdout(Stdio::null());
        sistema::separar(&mut c);
        let mut hijo = c.spawn()?;
        let entrada = hijo.stdin.take().expect("la entrada se pidió como tubería");
        Ok(Self(Some(Arc::new(Mutex::new(entrada)))))
    }
    pub fn anotar(&self, pid: u32, gracia: Duration) {
        self.decir(&format!("+{pid} {}", gracia.as_secs()));
    }
    pub fn olvidar(&self, pid: u32) {
        self.decir(&format!("-{pid}"));
        sistema::soltar(pid);
    }
    fn decir(&self, linea: &str) {
        if let Some(g) = &self.0 {
            let _ = writeln!(g.lock().unwrap(), "{linea}");
        }
    }
}

/// Cuerpo del proceso `--guardia`.
#[cfg(unix)]
pub fn hacer_guardia() {
    let mut pendientes = leer_pendientes(std::io::stdin().lock());
    let inicio = Instant::now();
    for (pid, _) in &pendientes {
        sistema::pedir_cierre(*pid);
    }
    while !pendientes.is_empty() {
        std::thread::sleep(Duration::from_millis(100));
        pendientes.retain(|(pid, gracia)| {
            if inicio.elapsed() >= *gracia {
                sistema::forzar_cierre(*pid);
                return false;
            }
            sistema::vive(*pid)
        });
    }
}

#[cfg(unix)]
/// Cada línea es `+pid segundos` al encender y `-pid` al apagar.
fn leer_pendientes(entrada: impl BufRead) -> Vec<(u32, Duration)> {
    let mut vivos: Vec<(u32, Duration)> = Vec::new();
    for linea in entrada.lines().map_while(Result::ok) {
        let Some((signo, resto)) = linea.split_at_checked(1) else { continue };
        let mut campos = resto.split(' ').map(str::parse::<u32>);
        let Some(Ok(pid)) = campos.next() else { continue };
        vivos.retain(|(p, _)| *p != pid);
        if signo == "+" {
            let gracia = campos.next().and_then(Result::ok).unwrap_or(10);
            vivos.push((pid, Duration::from_secs(gracia.into())));
        }
    }
    vivos
}

#[cfg(all(test, unix))]
mod pruebas {
    use super::*;

    #[test]
    fn el_guardia_solo_recuerda_lo_que_sigue_encendido() {
        let lineas = "+10 5\n+20 5\n-10\nbasura\n\n+30 60\n+20 3\n";
        let seg = Duration::from_secs;
        assert_eq!(leer_pendientes(lineas.as_bytes()), vec![(30, seg(60)), (20, seg(3))]);
    }

    fn receta(carpeta: &std::path::Path, guion: &str) -> Receta {
        Receta {
            nombre: "prueba".into(),
            programa: "/bin/sh".into(),
            args: vec!["-c".into(), guion.into()],
            entorno: vec![],
            carpeta: carpeta.into(),
            registro: carpeta.join("prueba.log"),
            gracia: Duration::from_millis(300),
            despedida: None,
        }
    }

    fn guardia_de_prueba() -> Guardia {
        let mut gato = std::process::Command::new("/bin/cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Guardia(Some(Arc::new(Mutex::new(gato.stdin.take().unwrap()))))
    }

    async fn hasta(que: &str, listo: impl Fn() -> bool) {
        let limite = Instant::now() + Duration::from_secs(20);
        while !listo() {
            assert!(Instant::now() < limite, "se agotó el tiempo: {que}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test]
    async fn apaga_tambien_a_los_hijos_y_a_los_que_ignoran_la_orden() {
        let t = tempfile::tempdir().unwrap();
        let guion = "trap '' TERM; sleep 60 & echo $! > hijo; wait; sleep 60";
        let v = Vigilado::encender(receta(t.path(), guion), guardia_de_prueba()).await.unwrap();
        let pid = v.estado().pid.unwrap();
        while fs::read_to_string(t.path().join("hijo")).unwrap_or_default().trim().is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        v.detener().await;
        hasta("que no quede nada vivo", || !sistema::vive(pid)).await;
    }

    #[tokio::test]
    async fn reinicia_lo_que_se_cae() {
        let t = tempfile::tempdir().unwrap();
        let v = Vigilado::encender(receta(t.path(), "echo x >> veces; exit 3"), guardia_de_prueba())
            .await
            .unwrap();
        let veces = || fs::read_to_string(t.path().join("veces")).unwrap_or_default().lines().count();
        hasta("que se reinicie", || veces() >= 2 && v.estado().codigo == 3).await;
        v.detener().await;
    }

    #[tokio::test]
    async fn avisa_si_el_programa_no_existe() {
        let t = tempfile::tempdir().unwrap();
        let mut r = receta(t.path(), "");
        r.programa = t.path().join("no-existe");
        assert!(Vigilado::encender(r, guardia_de_prueba()).await.is_err());
    }
}
