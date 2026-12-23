//! Procesos vigilados: se reinician si se caen y se apagan todos con la app, incluso si la
//! app se cierra a la fuerza.

use std::fs::{self, File};
use std::io::{BufRead, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use tokio::process::{Child, Command};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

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
}

impl Receta {
    pub fn comando(&self) -> Command {
        let mut c = std::process::Command::new(&self.programa);
        c.args(&self.args)
            .env_clear()
            .envs(self.entorno.iter().map(|(k, v)| (k, v)))
            .current_dir(&self.carpeta)
            .stdin(Stdio::null())
            // Grupo propio: al apagar se alcanza también a los hijos (Ollama abre uno por modelo).
            .process_group(0);
        Command::from(c)
    }

    fn lanzar(&self) -> std::io::Result<Child> {
        // El registro empieza de cero en cada arranque; se conserva el anterior.
        let _ = fs::rename(&self.registro, self.registro.with_extension("anterior.log"));
        let salida = File::create(&self.registro)?;
        let errores = salida.try_clone()?;
        self.comando().stdout(salida).stderr(errores).spawn()
    }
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
                    _ = senal.changed() => apagar(&mut hijo, pid, receta.gracia).await,
                };
                // Si el principal murió solo, sus hijos no deben quedar sueltos.
                senal_al_grupo(pid, libc::SIGKILL);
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
    gracia: Duration,
) -> std::io::Result<std::process::ExitStatus> {
    senal_al_grupo(pid, libc::SIGTERM);
    match tokio::time::timeout(gracia, hijo.wait()).await {
        Ok(s) => s,
        Err(_) => {
            senal_al_grupo(pid, libc::SIGKILL);
            hijo.wait().await
        }
    }
}

fn senal_al_grupo(pid: u32, senal: i32) -> bool {
    // Con 0 o 1 la señal alcanzaría a la propia app o a todo el sistema.
    if pid <= 1 {
        return false;
    }
    // SAFETY: killpg solo recibe números; el grupo lo creamos nosotros con process_group(0).
    unsafe { libc::killpg(pid as i32, senal) == 0 }
}

/// Proceso aparte que recuerda qué está encendido. Si la app desaparece sin despedirse, se
/// cierra la tubería que los une y el guardia apaga lo que haya quedado.
#[derive(Clone)]
pub struct Guardia(Arc<Mutex<ChildStdin>>);

impl Guardia {
    pub fn iniciar() -> std::io::Result<Self> {
        let mut hijo = std::process::Command::new(std::env::current_exe()?)
            .arg("--guardia")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .process_group(0)
            .spawn()?;
        let entrada = hijo.stdin.take().expect("la entrada se pidió como tubería");
        Ok(Self(Arc::new(Mutex::new(entrada))))
    }
    pub fn anotar(&self, pid: u32, gracia: Duration) {
        let _ = writeln!(self.0.lock().unwrap(), "+{pid} {}", gracia.as_secs());
    }
    pub fn olvidar(&self, pid: u32) {
        let _ = writeln!(self.0.lock().unwrap(), "-{pid}");
    }
}

/// Cuerpo del proceso `--guardia`.
pub fn hacer_guardia() {
    let mut pendientes = leer_pendientes(std::io::stdin().lock());
    let inicio = Instant::now();
    for (pid, _) in &pendientes {
        senal_al_grupo(*pid, libc::SIGTERM);
    }
    while !pendientes.is_empty() {
        std::thread::sleep(Duration::from_millis(100));
        pendientes.retain(|(pid, gracia)| {
            if inicio.elapsed() >= *gracia {
                senal_al_grupo(*pid, libc::SIGKILL);
                return false;
            }
            // La señal 0 no hace nada: solo pregunta si el grupo sigue vivo.
            senal_al_grupo(*pid, 0)
        });
    }
}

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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_guardia_solo_recuerda_lo_que_sigue_encendido() {
        let lineas = "+10 5\n+20 5\n-10\nbasura\n\n+30 60\n+20 3\n";
        let seg = Duration::from_secs;
        assert_eq!(leer_pendientes(lineas.as_bytes()), vec![(30, seg(60)), (20, seg(3))]);
    }

    #[test]
    fn nunca_manda_senales_a_todo_el_sistema() {
        assert!(!senal_al_grupo(0, 0));
        assert!(!senal_al_grupo(1, 0));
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
        }
    }

    fn guardia_de_prueba() -> Guardia {
        let mut gato = std::process::Command::new("/bin/cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Guardia(Arc::new(Mutex::new(gato.stdin.take().unwrap())))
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
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(!senal_al_grupo(pid, 0), "quedó algo vivo");
    }

    #[tokio::test]
    async fn reinicia_lo_que_se_cae() {
        let t = tempfile::tempdir().unwrap();
        let v = Vigilado::encender(receta(t.path(), "echo x >> veces; exit 3"), guardia_de_prueba())
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(1600)).await;
        let veces = fs::read_to_string(t.path().join("veces")).unwrap().lines().count();
        assert!(veces >= 2, "corrió {veces} veces");
        assert_eq!(v.estado().codigo, 3);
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
