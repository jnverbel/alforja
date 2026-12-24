//! Motor de aplicaciones. El panel cree que habla con Docker; en realidad cada «contenedor»
//! es un programa incluido en la app. Así el panel casi no cambia frente al
//! proyecto original.

use std::collections::BTreeMap;
use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::proceso::{Estado, Guardia, Receta, Vigilado};
use crate::rutas::{Rutas, escribir};
use crate::sistema;

/// Programas que trae la app. La versión debe ser la misma del catálogo del panel
/// (`service_seeder.ts`) y la de `componentes.tsv`; una prueba lo comprueba.
pub struct Programa {
    pub servicio: &'static str,
    pub imagen: &'static str,
    pub puerto: u16,
}

pub const PROGRAMAS: &[Programa] = &[
    Programa {
        servicio: "nomad_kiwix_server",
        imagen: "ghcr.io/kiwix/kiwix-serve:3.8.1",
        puerto: 48090,
    },
    Programa { servicio: "nomad_qdrant", imagen: "qdrant/qdrant:v1.16", puerto: 48333 },
    Programa { servicio: "nomad_ollama", imagen: "ollama/ollama:0.33.3", puerto: 48434 },
];

pub fn programa_de(imagen: &str) -> Option<&'static Programa> {
    PROGRAMAS.iter().find(|p| p.imagen == imagen)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Contenedor {
    pub id: String,
    pub nombre: String,
    pub creado: u64,
    /// Lo que pidió el panel, tal cual llegó.
    pub config: Value,
    /// Si debe estar encendido al abrir la app.
    pub encendido: bool,
}

impl Contenedor {
    pub fn imagen(&self) -> &str {
        self.config["Image"].as_str().unwrap_or_default()
    }
}

#[derive(Default)]
struct Interno {
    contenedores: BTreeMap<String, Contenedor>,
    vivos: BTreeMap<String, Vigilado>,
    ultimo: BTreeMap<String, Estado>,
    cerrando: bool,
}

#[derive(Debug, PartialEq)]
pub enum Falla {
    NoExiste(String),
    /// Docker responde 304 cuando ya estaba en el estado pedido.
    SinCambio,
    Conflicto(String),
    Interna(String),
}

type Resultado<T> = Result<T, Falla>;

#[derive(Clone)]
pub struct Motor {
    pub rutas: Rutas,
    guardia: Guardia,
    interno: Arc<Mutex<Interno>>,
}

impl Motor {
    /// Lee el estado guardado. La primera vez deja creadas las aplicaciones incluidas.
    pub fn abrir(rutas: Rutas, guardia: Guardia) -> Result<Self, String> {
        let archivo = rutas.datos.join("motor.json");
        // Si está dañado se vuelve al inicial: solo guarda qué aplicaciones hay, no contenido.
        let guardado = fs::read(&archivo)
            .ok()
            .and_then(|t| serde_json::from_slice::<BTreeMap<String, Contenedor>>(&t).ok());
        let contenedores = match guardado {
            Some(mut mapa) => {
                // Tras actualizar la app, cada aplicación pasa a la versión que viene incluida.
                for c in mapa.values_mut() {
                    if let Some(p) = PROGRAMAS.iter().find(|p| p.servicio == c.nombre) {
                        c.config["Image"] = p.imagen.into();
                    }
                }
                mapa
            }
            None => PROGRAMAS.iter().map(inicial).map(|c| (c.id.clone(), c)).collect(),
        };
        let interno = Interno { contenedores, ..Default::default() };
        guardar(&rutas, &interno).map_err(|e| format!("No se pudo guardar motor.json: {e}"))?;
        Ok(Self { rutas, guardia, interno: Arc::new(Mutex::new(interno)) })
    }

    /// Enciende lo que estaba encendido la última vez. Una aplicación que falle no impide
    /// abrir Alforja: queda apagada y el panel lo muestra.
    pub async fn encender_pendientes(&self) {
        let ids: Vec<String> = {
            let i = self.interno.lock().await;
            i.contenedores.values().filter(|c| c.encendido).map(|c| c.id.clone()).collect()
        };
        for id in ids {
            if let Err(f) = self.iniciar(&id).await {
                eprintln!("[motor] no se pudo encender {id}: {f:?}");
            }
        }
    }

    pub async fn cerrar(&self) {
        let vivos = {
            let mut i = self.interno.lock().await;
            i.cerrando = true;
            std::mem::take(&mut i.vivos)
        };
        let tareas: Vec<_> = vivos.into_values().map(|v| tokio::spawn(v.detener())).collect();
        for t in tareas {
            let _ = t.await;
        }
    }

    pub async fn listar(&self) -> Vec<(Contenedor, Estado)> {
        let i = self.interno.lock().await;
        i.contenedores.values().map(|c| (c.clone(), estado(&i, &c.id))).collect()
    }

    pub async fn ver(&self, referencia: &str) -> Resultado<(Contenedor, Estado)> {
        let i = self.interno.lock().await;
        let c = buscar(&i, referencia)?;
        Ok((c.clone(), estado(&i, &c.id)))
    }

    pub async fn crear(&self, nombre: &str, config: Value) -> Resultado<String> {
        let imagen = config["Image"].as_str().unwrap_or_default();
        if programa_de(imagen).is_none() {
            return Err(Falla::NoExiste(format!("No such image: {imagen}")));
        }
        let mut i = self.interno.lock().await;
        if i.contenedores.values().any(|c| c.nombre == nombre) {
            return Err(Falla::Conflicto(format!("El nombre {nombre} ya está en uso")));
        }
        let c = Contenedor {
            id: id_nuevo(),
            nombre: nombre.into(),
            creado: ahora(),
            config,
            encendido: false,
        };
        let id = c.id.clone();
        i.contenedores.insert(id.clone(), c);
        self.persistir(&i)?;
        Ok(id)
    }

    pub async fn iniciar(&self, referencia: &str) -> Resultado<()> {
        let mut i = self.interno.lock().await;
        if i.cerrando {
            return Err(Falla::Conflicto("Alforja se está cerrando".into()));
        }
        let c = buscar(&i, referencia)?.clone();
        if i.vivos.contains_key(&c.id) {
            return Err(Falla::SinCambio);
        }
        let p = programa_de(c.imagen())
            .ok_or_else(|| Falla::NoExiste(format!("No such image: {}", c.imagen())))?;
        if TcpListener::bind((Ipv4Addr::LOCALHOST, p.puerto)).is_err() {
            // El panel reconoce este texto de Docker y lo explica en la pantalla.
            return Err(Falla::Interna(format!(
                "Bind for 127.0.0.1:{} failed: port is already allocated",
                p.puerto
            )));
        }
        let receta = self.receta(p, &c).map_err(Falla::Interna)?;
        let vivo = Vigilado::encender(receta, self.guardia.clone())
            .await
            .map_err(|e| Falla::Interna(e.to_string()))?;
        i.vivos.insert(c.id.clone(), vivo);
        self.anotar_encendido(&mut i, &c.id, true)
    }

    pub async fn detener(&self, referencia: &str) -> Resultado<()> {
        let mut i = self.interno.lock().await;
        let id = buscar(&i, referencia)?.id.clone();
        let Some(vivo) = i.vivos.remove(&id) else { return Err(Falla::SinCambio) };
        let mut ultimo = vivo.estado();
        ultimo.pid = None;
        vivo.detener().await;
        i.ultimo.insert(id.clone(), ultimo);
        self.anotar_encendido(&mut i, &id, false)
    }

    pub async fn renombrar(&self, referencia: &str, nombre: &str) -> Resultado<()> {
        let mut i = self.interno.lock().await;
        let id = buscar(&i, referencia)?.id.clone();
        if i.contenedores.values().any(|c| c.nombre == nombre && c.id != id) {
            return Err(Falla::Conflicto(format!("El nombre {nombre} ya está en uso")));
        }
        if let Some(c) = i.contenedores.get_mut(&id) {
            c.nombre = nombre.into();
        }
        self.persistir(&i)
    }

    pub async fn borrar(&self, referencia: &str, forzar: bool) -> Resultado<()> {
        let encendido = {
            let i = self.interno.lock().await;
            i.vivos.contains_key(&buscar(&i, referencia)?.id)
        };
        if encendido {
            if !forzar {
                return Err(Falla::Conflicto("La aplicación está encendida".into()));
            }
            self.detener(referencia).await?;
        }
        let mut i = self.interno.lock().await;
        let id = buscar(&i, referencia)?.id.clone();
        i.contenedores.remove(&id);
        i.ultimo.remove(&id);
        self.persistir(&i)
    }

    pub fn registro(&self, c: &Contenedor) -> PathBuf {
        let nombre = programa_de(c.imagen()).map_or(c.id.as_str(), |p| p.servicio);
        self.rutas.registros().join(format!("{nombre}.log"))
    }

    fn anotar_encendido(&self, i: &mut Interno, id: &str, valor: bool) -> Resultado<()> {
        if let Some(c) = i.contenedores.get_mut(id) {
            c.encendido = valor;
        }
        self.persistir(i)
    }

    fn persistir(&self, i: &Interno) -> Resultado<()> {
        guardar(&self.rutas, i).map_err(|e| Falla::Interna(format!("No se pudo guardar: {e}")))
    }

    /// Crea el catálogo de la biblioteca con los libros que haya en la carpeta. Las rutas
    /// quedan relativas al catálogo, así que el disco puede cambiar de nombre.
    fn catalogar(&self, biblioteca: &std::path::Path) -> Result<(), String> {
        let carpeta = self.rutas.contenido().join("zim");
        fs::write(biblioteca, "<?xml version=\"1.0\"?>\n<library version=\"20110515\"/>\n")
            .map_err(|e| e.to_string())?;
        for libro in fs::read_dir(&carpeta).map_err(|e| e.to_string())?.flatten() {
            if libro.path().extension().is_some_and(|x| x == "zim") {
                // Un libro dañado no debe impedir que abran los demás.
                let mut c = std::process::Command::new(self.rutas.ejecutable("kiwix/kiwix-manage"));
                c.args([biblioteca.as_os_str(), "add".as_ref(), libro.path().as_os_str()]);
                sistema::separar(&mut c);
                let _ = c.output();
            }
        }
        Ok(())
    }

    fn receta(&self, p: &Programa, c: &Contenedor) -> Result<Receta, String> {
        let contenido = self.rutas.contenido();
        let texto = |r: PathBuf| r.to_string_lossy().into_owned();
        let mut entorno = entorno_basico(&self.rutas);
        // Los ajustes del panel (por ejemplo, el tamaño de contexto de la IA) llegan aquí.
        for par in c.config["Env"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some((k, v)) = par.split_once('=')
                && ["OLLAMA_", "QDRANT__"].iter().any(|pre| k.starts_with(pre))
            {
                entorno.push((k.into(), v.into()));
            }
        }
        let mut fijo = |k: &str, v: String| entorno.push((k.into(), v));
        let (programa, args, carpeta) = match p.servicio {
            "nomad_kiwix_server" => {
                // Por partes: en Windows, Kiwix busca los libros en otra carpeta si la ruta trae `/`.
                let biblioteca = contenido.join("zim").join("kiwix-library.xml");
                if !biblioteca.exists() {
                    self.catalogar(&biblioteca)?;
                }
                let args = vec![
                    "--library".into(),
                    texto(biblioteca),
                    "--monitorLibrary".into(),
                    "--address=127.0.0.1".into(),
                    format!("--customIndex={}", texto(self.rutas.componente("kiwix/portada.html"))),
                    format!("--port={}", p.puerto),
                ];
                ("kiwix/kiwix-serve", args, contenido.join("zim"))
            }
            "nomad_qdrant" => {
                let base = contenido.join("qdrant");
                fijo("QDRANT__STORAGE__STORAGE_PATH", texto(base.clone()));
                fijo("QDRANT__STORAGE__SNAPSHOTS_PATH", texto(base.join("snapshots")));
                fijo("QDRANT__SERVICE__HOST", "127.0.0.1".into());
                fijo("QDRANT__SERVICE__HTTP_PORT", p.puerto.to_string());
                fijo("QDRANT__SERVICE__GRPC_PORT", (p.puerto + 1).to_string());
                fijo("QDRANT__TELEMETRY_DISABLED", "true".into());
                ("qdrant/qdrant", vec![], base)
            }
            "nomad_ollama" => {
                let base = contenido.join("ollama");
                reparar_descargas(&base.join("models/blobs"));
                fijo("OLLAMA_HOST", format!("127.0.0.1:{}", p.puerto));
                fijo("OLLAMA_MODELS", texto(base.join("models")));
                ("ollama/ollama", vec!["serve".into()], base)
            }
            otro => return Err(format!("{otro} no está disponible en {}", sistema::EQUIPO)),
        };
        Ok(Receta {
            nombre: p.servicio.into(),
            programa: self.rutas.ejecutable(programa),
            args,
            entorno,
            carpeta,
            registro: self.registro(c),
            gracia: Duration::from_secs(15),
            despedida: None,
        })
    }
}

/// Ollama anota el avance de cada trozo de un modelo en `<archivo>-partial-<n>`. Si la app se
/// cierra en ese instante, el anotador queda vacío y toda descarga posterior falla con «EOF».
/// Aquí se rehace a partir de otro trozo, con su avance en cero; si no hay de dónde, se borra lo
/// parcial y el modelo empieza de nuevo. Ollama comprueba la huella del archivo al terminar.
fn reparar_descargas(carpeta: &Path) {
    let mut modelos: BTreeMap<PathBuf, Vec<(u64, PathBuf)>> = BTreeMap::new();
    for ruta in fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()) {
        let nombre = ruta.to_string_lossy().into_owned();
        if let Some((archivo, n)) = nombre.rsplit_once('-')
            && archivo.ends_with("-partial")
            && let Ok(n) = n.parse()
        {
            modelos.entry(archivo.into()).or_default().push((n, ruta));
        }
    }
    for (archivo, trozos) in modelos {
        let leer = |ruta: &Path| -> Option<Value> {
            serde_json::from_slice(&fs::read(ruta).ok()?).ok()
        };
        let (sanos, rotos): (Vec<_>, Vec<_>) =
            trozos.iter().partition(|(_, ruta)| leer(ruta).is_some());
        if rotos.is_empty() {
            continue;
        }
        // Todos los trozos miden lo mismo, salvo el último.
        let medida = sanos.iter().find_map(|(n, ruta)| {
            let trozo = leer(ruta)?;
            if *n == 0 { trozo["Size"].as_u64() } else { Some(trozo["Offset"].as_u64()? / n) }
        });
        let total = fs::metadata(&archivo).map(|m| m.len()).unwrap_or(0);
        let rehecho = medida.is_some_and(|medida| {
            rotos.iter().all(|(n, ruta)| {
                let inicio = n * medida;
                inicio < total
                    && fs::write(
                        ruta,
                        json!({
                            "N": n, "Offset": inicio,
                            "Size": medida.min(total - inicio), "Completed": 0,
                        })
                        .to_string(),
                    )
                    .is_ok()
            })
        });
        if !rehecho {
            for ruta in trozos.iter().map(|(_, ruta)| ruta).chain([&archivo]) {
                let _ = fs::remove_file(ruta);
            }
        }
    }
}

/// Entorno mínimo: nada del usuario se filtra a los programas, y lo que guarden en su
/// «carpeta de inicio» queda en el disco externo y no en el equipo.
pub fn entorno_basico(rutas: &Rutas) -> Vec<(String, String)> {
    let casa = rutas.datos.join("casa").to_string_lossy().into_owned();
    let temporal = rutas.trabajo.to_string_lossy().into_owned();
    // Ver `windows_queries.ts` en el panel.
    let indice = format!("{casa}\\indice-powershell");
    let propias: &[(&str, &String)] = if cfg!(windows) {
        &[
            ("USERPROFILE", &casa),
            ("HOME", &casa),
            ("APPDATA", &casa),
            ("LOCALAPPDATA", &casa),
            ("TEMP", &temporal),
            ("TMP", &temporal),
            ("PSModuleAnalysisCachePath", &indice),
        ]
    } else {
        &[("HOME", &casa), ("TMPDIR", &temporal)]
    };
    let del_sistema = sistema::entorno().into_iter().map(|(k, v)| (k.to_string(), v));
    del_sistema.chain(propias.iter().map(|(k, v)| (k.to_string(), v.to_string()))).collect()
}

fn inicial(p: &Programa) -> Contenedor {
    let entorno: &[&str] = match p.servicio {
        // Los mismos valores que pone el panel al instalar el Asistente de IA.
        "nomad_ollama" => &[
            "OLLAMA_NO_CLOUD=1",
            "OLLAMA_FLASH_ATTENTION=1",
            "OLLAMA_KV_CACHE_TYPE=q8_0",
            "OLLAMA_CONTEXT_LENGTH=8192",
        ],
        _ => &[],
    };
    Contenedor {
        id: id_nuevo(),
        nombre: p.servicio.into(),
        creado: ahora(),
        config: json!({
            "Image": p.imagen,
            "Env": entorno,
            "HostConfig": { "RestartPolicy": { "Name": "unless-stopped" } },
        }),
        encendido: true,
    }
}

fn buscar<'a>(i: &'a Interno, referencia: &str) -> Resultado<&'a Contenedor> {
    let nombre = referencia.trim_start_matches('/');
    i.contenedores
        .get(nombre)
        .or_else(|| i.contenedores.values().find(|c| c.nombre == nombre))
        .ok_or_else(|| Falla::NoExiste(format!("No such container: {referencia}")))
}

fn estado(i: &Interno, id: &str) -> Estado {
    match i.vivos.get(id) {
        Some(v) => v.estado(),
        None => i.ultimo.get(id).cloned().unwrap_or_default(),
    }
}

fn guardar(rutas: &Rutas, i: &Interno) -> std::io::Result<()> {
    escribir(&rutas.datos.join("motor.json"), &serde_json::to_vec_pretty(&i.contenedores)?)
}

pub fn ahora() -> u64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs())
}

/// 32 bytes al azar en hexadecimal, como los identificadores de Docker.
pub fn id_nuevo() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("el sistema da números al azar");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_versiones_coinciden_con_el_catalogo_del_panel() {
        let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let catalogo =
            fs::read_to_string(format!("{raiz}/admin/database/seeders/service_seeder.ts")).unwrap();
        let nativo =
            fs::read_to_string(format!("{raiz}/admin/app/utils/native_runtime.ts")).unwrap();
        let listas = ["mac", "windows"]
            .map(|s| (s, fs::read_to_string(format!("{raiz}/{s}/componentes.tsv")).unwrap()));
        for p in PROGRAMAS {
            assert!(catalogo.contains(&format!("'{}'", p.imagen)), "{} no está", p.imagen);
            assert!(nativo.contains(&format!("'{}'", p.servicio)), "{} no está", p.servicio);
            assert!(nativo.contains(&format!("'{}'", p.puerto)), "{} no está", p.puerto);
            let version = p.imagen.rsplit(':').next().unwrap().trim_start_matches('v');
            for (sistema, lista) in &listas {
                assert!(lista.contains(version), "{sistema}/componentes.tsv no trae {}", p.imagen);
            }
        }
    }

    #[test]
    fn el_contexto_de_la_ia_es_el_del_panel() {
        let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let ts = fs::read_to_string(format!("{raiz}/admin/constants/ollama.ts")).unwrap();
        assert!(ts.contains("DEFAULT_OLLAMA_CONTEXT_LENGTH = 8192"));
    }

    #[test]
    fn una_descarga_de_modelo_cortada_se_repara() {
        let carpeta = std::env::temp_dir().join(format!("nomad-prueba-{}", id_nuevo()));
        fs::create_dir_all(&carpeta).unwrap();
        let en = |nombre: &str| carpeta.join(nombre);
        let trozo = |n: u64, inicio: u64, medida: u64| {
            json!({"N": n, "Offset": inicio, "Size": medida, "Completed": 7}).to_string()
        };
        // Se rehacen el del medio y el último; el sano conserva su avance.
        fs::write(en("a-partial"), [0; 250]).unwrap();
        fs::write(en("a-partial-0"), trozo(0, 0, 100)).unwrap();
        fs::write(en("a-partial-1"), "").unwrap();
        fs::write(en("a-partial-2"), "{\"N\":2").unwrap();
        // La medida también sale de un trozo que no es el primero.
        fs::write(en("b-partial"), [0; 250]).unwrap();
        fs::write(en("b-partial-0"), "").unwrap();
        fs::write(en("b-partial-2"), trozo(2, 200, 50)).unwrap();
        // Sin ningún trozo sano se empieza de nuevo; lo terminado no se toca.
        fs::write(en("c-partial"), [0; 50]).unwrap();
        fs::write(en("c-partial-0"), "").unwrap();
        fs::write(en("listo"), "modelo").unwrap();

        reparar_descargas(&carpeta);

        let leer = |n: &str| -> Value { serde_json::from_slice(&fs::read(en(n)).unwrap()).unwrap() };
        assert_eq!(leer("a-partial-0")["Completed"], 7);
        assert_eq!(leer("a-partial-1"), json!({"N": 1, "Offset": 100, "Size": 100, "Completed": 0}));
        assert_eq!(leer("a-partial-2"), json!({"N": 2, "Offset": 200, "Size": 50, "Completed": 0}));
        assert_eq!(leer("b-partial-0"), json!({"N": 0, "Offset": 0, "Size": 100, "Completed": 0}));
        assert!(!en("c-partial").exists() && !en("c-partial-0").exists());
        assert!(en("listo").exists());
        fs::remove_dir_all(&carpeta).unwrap();
    }

    #[test]
    fn los_identificadores_no_se_repiten() {
        let (a, b) = (id_nuevo(), id_nuevo());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
    }
}
