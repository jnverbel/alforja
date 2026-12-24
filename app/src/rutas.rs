//! Dónde está cada cosa. La app viaja con sus datos: la carpeta `Alforja Datos` vive al lado
//! de `Alforja.app`, así que ambas pueden estar en un disco externo.

use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::sistema;

const CARPETA_DATOS: &str = "Alforja Datos";

/// `trabajo` es la carpeta de trabajo del panel. Es fija a propósito: el panel guarda rutas completas en su
/// base de datos, y con una ruta fija siguen sirviendo aunque el disco cambie de nombre o de
/// equipo. También evita que los sockets superen los 104 caracteres que admite macOS.
#[derive(Clone, Debug)]
pub struct Rutas {
    /// Panel y programas incluidos: `Alforja.app/Contents/Resources` o, en Windows, `Programa`.
    pub recursos: PathBuf,
    /// `Alforja Datos`
    pub datos: PathBuf,
    pub trabajo: PathBuf,
}

impl Rutas {
    pub fn descubrir() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let recursos = match std::env::var_os("ALFORJA_RECURSOS") {
            Some(r) => r.into(),
            None => sistema::programa(&exe).ok_or("ruta de la app inválida")?,
        };
        let datos = match std::env::var_os("ALFORJA_DATOS") {
            Some(d) => PathBuf::from(d),
            None => carpeta_de_datos(&exe, &recursos)?,
        };
        Ok(Self { recursos, datos, trabajo: sistema::TRABAJO.into() })
    }

    /// La app se llamaba NOMAD. Devuelve la carpeta de datos de entonces, si es la única que hay.
    /// Con `ALFORJA_DATOS` apuntando a otra carpeta (una prueba) no se tocan.
    pub fn datos_anteriores(&self) -> Option<PathBuf> {
        if self.datos.file_name()? != CARPETA_DATOS {
            return None;
        }
        let anterior = self.datos.with_file_name("NOMAD Datos");
        (anterior.is_dir() && !self.datos.exists()).then_some(anterior)
    }

    pub fn componente(&self, relativa: &str) -> PathBuf {
        self.recursos.join("componentes").join(relativa)
    }
    pub fn ejecutable(&self, relativa: &str) -> PathBuf {
        self.componente(&format!("{relativa}{}", std::env::consts::EXE_SUFFIX))
    }
    pub fn panel(&self) -> PathBuf {
        self.recursos.join("panel")
    }
    pub fn contenido(&self) -> PathBuf {
        self.datos.join("storage")
    }
    pub fn registros(&self) -> PathBuf {
        self.datos.join("registros")
    }
    pub fn base(&self, nombre: &str) -> PathBuf {
        self.datos.join("base").join(nombre)
    }
    /// Las mismas carpetas vistas desde la de trabajo, después de `preparar`. En Windows los
    /// programas reciben estas rutas, que nunca tienen tildes ni cambian de letra de disco.
    #[cfg(windows)]
    pub fn vista(&self) -> Self {
        let trabajo = self.trabajo.clone();
        Self { recursos: trabajo.join("programa"), datos: trabajo.join("datos"), trabajo }
    }
    #[cfg(unix)]
    pub fn vista(&self) -> Self {
        self.clone()
    }

    /// Crea las carpetas y arma la carpeta de trabajo del panel con enlaces hacia la app
    /// (solo lectura) y hacia los datos.
    pub fn preparar(&self, version: &str) -> Result<(), String> {
        fs::create_dir_all(&self.datos)
            .map_err(|e| format!("No se pudo crear «{}»: {e}", self.datos.display()))?;
        sistema::revisar_disco(&self.datos)?;
        for carpeta in ["zim", "maps/pmtiles", "kb_uploads", "logs", "ollama", "qdrant"] {
            crear(&self.contenido().join(carpeta))?;
        }
        for carpeta in [self.registros(), self.datos.join("base"), self.datos.join("casa")] {
            crear(&carpeta)?;
        }

        // Solo nuestro usuario puede usar la carpeta de trabajo: adentro está el socket que
        // enciende programas.
        sistema::carpeta_privada(&self.trabajo)?;
        for nombre in ["docs", "README.md", "resources", "assets", "public", "collections"] {
            enlazar(&self.panel().join(nombre), &self.trabajo.join(nombre))?;
        }
        enlazar(&self.contenido(), &self.trabajo.join("storage"))?;
        let vista = self.vista();
        if vista.datos != self.datos {
            enlazar(&self.recursos, &vista.recursos)?;
            enlazar(&self.datos, &vista.datos)?;
        }
        fs::write(self.trabajo.join("version.json"), format!("{{\"version\":\"{version}\"}}"))
            .map_err(|e| e.to_string())
    }
}

/// Escribe a un lado, lo asienta en el disco y reemplaza: si cortan la corriente o sacan el
/// disco a la mitad, queda el archivo anterior completo.
pub fn escribir(archivo: &Path, contenido: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut nuevo = archivo.as_os_str().to_owned();
    nuevo.push(".nuevo");
    let mut f =
        sistema::opciones_privadas().write(true).create(true).truncate(true).open(&nuevo)?;
    f.write_all(contenido)?;
    f.sync_all()?;
    fs::rename(nuevo, archivo)
}

fn crear(ruta: &Path) -> Result<(), String> {
    fs::create_dir_all(ruta).map_err(|e| format!("No se pudo crear «{}»: {e}", ruta.display()))
}

fn enlazar(destino: &Path, enlace: &Path) -> Result<(), String> {
    sistema::enlazar(destino, enlace)
        .map_err(|e| format!("No se pudo enlazar «{}»: {e}", enlace.display()))
}

fn carpeta_de_datos(exe: &Path, recursos: &Path) -> Result<PathBuf, String> {
    // Si la app se abre desde Descargas sin moverla, macOS la ejecuta desde una copia
    // temporal de solo lectura, y los datos no pueden ir al lado.
    if exe.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err("Mueve Alforja al disco donde la vas a usar y ábrela desde ahí.".into());
    }
    // Al abrirla desde dentro del .zip, Windows saca solo el ejecutable a una carpeta temporal.
    if cfg!(windows) && !recursos.exists() {
        return Err("Extrae primero la carpeta completa del archivo .zip y ábrela desde ahí.".into());
    }
    // Mac: Alforja.app/Contents/MacOS/Alforja. Windows: Alforja.exe.
    let app = if cfg!(windows) { Some(exe) } else { exe.ancestors().nth(3) };
    let padre = app.and_then(Path::parent).ok_or("ruta de la app inválida")?;
    Ok(padre.join(CARPETA_DATOS))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn los_datos_van_al_lado_de_la_app() {
        let exe = Path::new("/Volumes/Mi Disco/Alforja.app/Contents/MacOS/Alforja");
        let datos = carpeta_de_datos(exe, Path::new("/")).unwrap();
        assert_eq!(datos, Path::new("/Volumes/Mi Disco/Alforja Datos"));
    }

    #[cfg(windows)]
    #[test]
    fn los_datos_van_al_lado_de_la_app() {
        let exe = Path::new(r"E:\Alforja\Alforja.exe");
        let datos = carpeta_de_datos(exe, Path::new(r"C:\")).unwrap();
        assert_eq!(datos, Path::new(r"E:\Alforja\Alforja Datos"));
        // Abierta desde el .zip falta la carpeta Programa.
        assert!(carpeta_de_datos(exe, Path::new(r"C:\no-existe")).is_err());
    }

    #[test]
    fn reconoce_los_datos_de_cuando_se_llamaba_nomad() {
        let disco = std::env::temp_dir().join(format!("alforja-prueba-{}", std::process::id()));
        let datos = disco.join("Alforja Datos");
        let rutas = Rutas { recursos: disco.clone(), datos: datos.clone(), trabajo: disco.clone() };
        fs::create_dir_all(&disco).unwrap();
        assert_eq!(rutas.datos_anteriores(), None);
        fs::create_dir(disco.join("NOMAD Datos")).unwrap();
        assert_eq!(rutas.datos_anteriores(), Some(disco.join("NOMAD Datos")));
        let prueba = Rutas { recursos: disco.clone(), datos: disco.join("Prueba"), trabajo: disco.clone() };
        assert_eq!(prueba.datos_anteriores(), None);
        // Si ya hay datos con el nombre nuevo, los viejos no se tocan.
        fs::create_dir(&datos).unwrap();
        assert_eq!(rutas.datos_anteriores(), None);
        fs::remove_dir_all(&disco).unwrap();
    }

    #[test]
    fn rechaza_la_copia_temporal_de_macos() {
        let exe = Path::new("/private/var/folders/x/AppTranslocation/ABC/d/Alforja.app/Contents/MacOS/Alforja");
        assert!(carpeta_de_datos(exe, Path::new("/")).is_err());
    }
}
