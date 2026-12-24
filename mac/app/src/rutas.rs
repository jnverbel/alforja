//! Dónde está cada cosa. La app viaja con sus datos: la carpeta `Alforja Datos` vive al lado
//! de `Alforja.app`, así que ambas pueden estar en un disco externo.

use std::ffi::CString;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// Carpeta de trabajo del panel. Es fija a propósito: el panel guarda rutas completas en su
/// base de datos, y con una ruta fija siguen sirviendo aunque el disco cambie de nombre o de
/// Mac. También evita que los sockets superen los 104 caracteres que admite macOS.
const CARPETA_DATOS: &str = "Alforja Datos";
/// Conserva el nombre de antes: la base de datos guarda rutas que empiezan así.
const TRABAJO: &str = "/private/tmp/project-nomad";

#[derive(Clone, Debug)]
pub struct Rutas {
    /// `Alforja.app/Contents/Resources`
    pub recursos: PathBuf,
    /// `Alforja Datos`
    pub datos: PathBuf,
    pub trabajo: PathBuf,
}

impl Rutas {
    pub fn descubrir() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        // Alforja.app/Contents/MacOS/Alforja
        let contenido = exe.parent().and_then(Path::parent).ok_or("ruta de la app inválida")?;
        let recursos = match std::env::var_os("ALFORJA_RECURSOS") {
            Some(r) => r.into(),
            None => contenido.join("Resources"),
        };
        let datos = match std::env::var_os("ALFORJA_DATOS") {
            Some(d) => PathBuf::from(d),
            None => carpeta_de_datos(contenido.parent().ok_or("ruta de la app inválida")?)?,
        };
        Ok(Self { recursos, datos, trabajo: TRABAJO.into() })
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
    pub fn socket_motor(&self) -> PathBuf {
        self.trabajo.join("motor.sock")
    }

    /// Crea las carpetas y arma la carpeta de trabajo del panel con enlaces hacia la app
    /// (solo lectura) y hacia los datos.
    pub fn preparar(&self, version: &str) -> Result<(), String> {
        fs::create_dir_all(&self.datos)
            .map_err(|e| format!("No se pudo crear «{}»: {e}", self.datos.display()))?;
        let formato = formato_de_disco(&self.datos).map_err(|e| e.to_string())?;
        if formato != "apfs" && formato != "hfs" {
            return Err(format!(
                "El disco está en formato {formato} y Alforja necesita APFS. \
                 Cópialo a un disco con formato APFS (Utilidad de Discos)."
            ));
        }
        for carpeta in ["zim", "maps/pmtiles", "kb_uploads", "logs", "ollama", "qdrant"] {
            crear(&self.contenido().join(carpeta))?;
        }
        for carpeta in [self.registros(), self.datos.join("base"), self.datos.join("casa")] {
            crear(&carpeta)?;
        }

        // Solo nuestro usuario puede usar la carpeta de trabajo: adentro está el socket que
        // enciende programas.
        if let Ok(m) = fs::symlink_metadata(&self.trabajo) {
            // SAFETY: geteuid no tiene condiciones previas.
            if !m.is_dir() || m.uid() != unsafe { libc::geteuid() } {
                return Err("Otro usuario de este Mac tiene Alforja abierta.".into());
            }
            fs::remove_dir_all(&self.trabajo).map_err(|e| e.to_string())?;
        }
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&self.trabajo)
            .map_err(|e| format!("No se pudo crear la carpeta de trabajo: {e}"))?;
        for nombre in ["docs", "README.md", "resources", "assets", "public", "collections"] {
            enlazar(&self.panel().join(nombre), &self.trabajo.join(nombre))?;
        }
        enlazar(&self.contenido(), &self.trabajo.join("storage"))?;
        fs::write(self.trabajo.join("version.json"), format!("{{\"version\":\"{version}\"}}"))
            .map_err(|e| e.to_string())
    }
}

/// Escribe a un lado, lo asienta en el disco y reemplaza: si cortan la corriente o sacan el
/// disco a la mitad, queda el archivo anterior completo.
pub fn escribir(archivo: &Path, contenido: &[u8]) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut nuevo = archivo.as_os_str().to_owned();
    nuevo.push(".nuevo");
    let mut f =
        fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&nuevo)?;
    f.write_all(contenido)?;
    f.sync_all()?;
    fs::rename(nuevo, archivo)
}

fn crear(ruta: &Path) -> Result<(), String> {
    fs::create_dir_all(ruta).map_err(|e| format!("No se pudo crear «{}»: {e}", ruta.display()))
}

fn enlazar(destino: &Path, enlace: &Path) -> Result<(), String> {
    symlink(destino, enlace).map_err(|e| format!("No se pudo enlazar «{}»: {e}", enlace.display()))
}

fn carpeta_de_datos(app: &Path) -> Result<PathBuf, String> {
    // Si la app se abre desde Descargas sin moverla, macOS la ejecuta desde una copia
    // temporal de solo lectura, y los datos no pueden ir al lado.
    if app.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err("Mueve Alforja al disco donde la vas a usar y ábrela desde ahí.".into());
    }
    let padre = app.parent().ok_or("ruta de la app inválida")?;
    Ok(padre.join(CARPETA_DATOS))
}

/// Nombre del sistema de archivos: `apfs`, `exfat`, `hfs`…
pub fn formato_de_disco(ruta: &Path) -> io::Result<String> {
    use std::os::unix::ffi::OsStrExt;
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_datos_van_al_lado_de_la_app() {
        let datos = carpeta_de_datos(Path::new("/Volumes/Mi Disco/Alforja.app")).unwrap();
        assert_eq!(datos, Path::new("/Volumes/Mi Disco/Alforja Datos"));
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
        let app = Path::new("/private/var/folders/x/AppTranslocation/ABC/d/Alforja.app");
        assert!(carpeta_de_datos(app).is_err());
    }

    #[test]
    fn reconoce_el_formato_del_disco() {
        assert_eq!(formato_de_disco(Path::new("/")).unwrap(), "apfs");
    }
}
