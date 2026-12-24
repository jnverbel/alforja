//! La parte del API de Docker que usa el panel, sobre un socket local.
//! Referencia: https://docs.docker.com/reference/api/engine/

use std::collections::HashMap;
use std::process::Command;
use std::time::{Duration, SystemTime};

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use serde_json::{Value, json};
use tokio::net::UnixListener;

use crate::motor::{Contenedor, Falla, Motor, PROGRAMAS, programa_de};
use crate::proceso::Estado;

type Parametros = Query<HashMap<String, String>>;

impl IntoResponse for Falla {
    fn into_response(self) -> Response {
        let (codigo, mensaje) = match self {
            Falla::SinCambio => return StatusCode::NOT_MODIFIED.into_response(),
            Falla::NoExiste(m) => (StatusCode::NOT_FOUND, m),
            Falla::Conflicto(m) => (StatusCode::CONFLICT, m),
            Falla::Interna(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        (codigo, Json(json!({ "message": mensaje }))).into_response()
    }
}

pub fn servir(motor: Motor) -> std::io::Result<()> {
    let oyente = UnixListener::bind(motor.rutas.socket_motor())?;
    let rutas = axum::Router::new()
        .route("/_ping", get(|| async { "OK" }))
        .route("/info", get(info))
        .route("/version", get(|| async { Json(json!({ "Version": "Alforja", "ApiVersion": "1.47" })) }))
        .route("/containers/json", get(listar))
        .route("/containers/create", post(crear))
        .route("/containers/{id}/json", get(ver))
        .route("/containers/{id}/start", post(iniciar))
        .route("/containers/{id}/stop", post(detener))
        .route("/containers/{id}/restart", post(reiniciar))
        .route("/containers/{id}/rename", post(renombrar))
        .route("/containers/{id}/update", post(|| async { Json(json!({ "Warnings": [] })) }))
        .route("/containers/{id}/logs", get(registro))
        .route("/containers/{id}/stats", get(consumo))
        .route("/containers/{id}", delete(borrar))
        .route("/images/json", get(imagenes))
        .route("/images/create", post(traer))
        .route("/volumes", get(|| async { Json(json!({ "Volumes": [], "Warnings": [] })) }))
        .fallback(|| async {
            let m = "Esta función necesita Docker y no está en la versión para Mac";
            (StatusCode::NOT_FOUND, Json(json!({ "message": m })))
        })
        .with_state(motor);
    tokio::spawn(async move { axum::serve(oyente, rutas).await });
    Ok(())
}

fn sistema(programa: &str, args: &[&str]) -> String {
    Command::new(programa)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

async fn info(State(m): State<Motor>) -> Json<Value> {
    let lista = m.listar().await;
    let dato = |clave| sistema("/usr/sbin/sysctl", &["-n", clave]);
    Json(json!({
        "Name": sistema("/usr/sbin/scutil", &["--get", "ComputerName"]),
        "OperatingSystem": format!("macOS {}", sistema("/usr/bin/sw_vers", &["-productVersion"])),
        "OSType": "darwin",
        "KernelVersion": dato("kern.osrelease"),
        "Architecture": "aarch64",
        "NCPU": dato("hw.ncpu").parse::<u64>().unwrap_or(1),
        "MemTotal": dato("hw.memsize").parse::<u64>().unwrap_or(0),
        "Runtimes": {},
        "LoggingDriver": "json-file",
        "ServerVersion": "Alforja",
        "DockerRootDir": m.rutas.datos,
        "Containers": lista.len(),
        "ContainersRunning": lista.iter().filter(|(_, e)| e.pid.is_some()).count(),
    }))
}

fn nombre_de_estado(c: &Contenedor, e: &Estado) -> &'static str {
    match (e.pid, c.encendido) {
        (Some(_), _) => "running",
        (None, true) => "restarting",
        (None, false) => "exited",
    }
}

fn puertos(c: &Contenedor) -> Vec<Value> {
    programa_de(c.imagen())
        .map(|p| {
            json!({ "IP": "127.0.0.1", "PrivatePort": p.puerto, "PublicPort": p.puerto, "Type": "tcp" })
        })
        .into_iter()
        .collect()
}

async fn listar(State(m): State<Motor>, Query(q): Parametros) -> Json<Value> {
    let todos = matches!(q.get("all").map(String::as_str), Some("1" | "true"));
    let lista: Vec<Value> = m
        .listar()
        .await
        .iter()
        .filter(|(_, e)| todos || e.pid.is_some())
        .map(|(c, e)| {
            let estado = nombre_de_estado(c, e);
            json!({
                "Id": c.id,
                "Names": [format!("/{}", c.nombre)],
                "Image": c.imagen(),
                "ImageID": c.imagen(),
                "Created": c.creado,
                "State": estado,
                "Status": estado,
                "Ports": puertos(c),
                "Labels": c.config.get("Labels").cloned().unwrap_or(json!({})),
                "Mounts": [],
            })
        })
        .collect();
    Json(lista.into())
}

/// Fecha en el formato de Docker, sin traer una librería de fechas.
fn fecha(t: Option<SystemTime>) -> String {
    let s = t.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let (dias, resto) = ((s / 86400) as i64, s % 86400);
    // Días a fecha civil: https://howardhinnant.github.io/date_algorithms.html#civil_from_days
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, mes) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let a = yoe + era * 400 + i64::from(mes <= 2);
    format!("{a:04}-{mes:02}-{d:02}T{:02}:{:02}:{:02}Z", resto / 3600, resto / 60 % 60, resto % 60)
}

async fn ver(State(m): State<Motor>, Path(id): Path<String>) -> Result<Json<Value>, Falla> {
    let (c, e) = m.ver(&id).await?;
    let montajes: Vec<Value> = c.config["HostConfig"]["Binds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b.as_str()?.split_once(':'))
        .map(|(origen, destino)| json!({ "Type": "bind", "Source": origen, "Destination": destino }))
        .collect();
    Ok(Json(json!({
        "Id": c.id,
        "Name": format!("/{}", c.nombre),
        "Created": fecha(Some(SystemTime::UNIX_EPOCH + Duration::from_secs(c.creado))),
        "Image": c.imagen(),
        "RestartCount": e.reinicios,
        "State": {
            "Status": nombre_de_estado(&c, &e),
            "Running": e.pid.is_some(),
            "Restarting": e.pid.is_none() && c.encendido,
            "ExitCode": e.codigo,
            "Pid": e.pid.unwrap_or(0),
            "StartedAt": fecha(e.desde),
        },
        "Config": {
            "Image": c.imagen(),
            "Env": c.config.get("Env").cloned().unwrap_or(json!([])),
            "Cmd": c.config.get("Cmd"),
            "Labels": c.config.get("Labels").cloned().unwrap_or(json!({})),
            "ExposedPorts": c.config.get("ExposedPorts"),
            "Tty": false,
        },
        "HostConfig": c.config.get("HostConfig").cloned().unwrap_or(json!({})),
        "Mounts": montajes,
        "NetworkSettings": { "Networks": {}, "Ports": {} },
    })))
}

async fn crear(
    State(m): State<Motor>,
    Query(q): Parametros,
    Json(config): Json<Value>,
) -> Result<Response, Falla> {
    let nombre = q.get("name").cloned().unwrap_or_else(crate::motor::id_nuevo);
    let id = m.crear(&nombre, config).await?;
    Ok((StatusCode::CREATED, Json(json!({ "Id": id, "Warnings": [] }))).into_response())
}

async fn iniciar(State(m): State<Motor>, Path(id): Path<String>) -> Result<StatusCode, Falla> {
    m.iniciar(&id).await.map(|()| StatusCode::NO_CONTENT)
}

async fn detener(State(m): State<Motor>, Path(id): Path<String>) -> Result<StatusCode, Falla> {
    m.detener(&id).await.map(|()| StatusCode::NO_CONTENT)
}

async fn reiniciar(State(m): State<Motor>, Path(id): Path<String>) -> Result<StatusCode, Falla> {
    match m.detener(&id).await {
        Ok(()) | Err(Falla::SinCambio) => m.iniciar(&id).await.map(|()| StatusCode::NO_CONTENT),
        Err(f) => Err(f),
    }
}

async fn renombrar(
    State(m): State<Motor>,
    Path(id): Path<String>,
    Query(q): Parametros,
) -> Result<StatusCode, Falla> {
    let nombre = q.get("name").ok_or(Falla::Conflicto("Falta el nombre".into()))?;
    m.renombrar(&id, nombre).await.map(|()| StatusCode::NO_CONTENT)
}

async fn borrar(
    State(m): State<Motor>,
    Path(id): Path<String>,
    Query(q): Parametros,
) -> Result<StatusCode, Falla> {
    let forzar = matches!(q.get("force").map(String::as_str), Some("1" | "true"));
    m.borrar(&id, forzar).await.map(|()| StatusCode::NO_CONTENT)
}

/// Últimas líneas en el formato por tramas de Docker: tipo, tres ceros, tamaño y texto.
fn tramas(texto: &str, lineas: usize) -> Vec<u8> {
    let todas: Vec<&str> = texto.lines().collect();
    let mut salida = Vec::new();
    for l in &todas[todas.len().saturating_sub(lineas)..] {
        salida.extend([1, 0, 0, 0]);
        salida.extend((l.len() as u32 + 1).to_be_bytes());
        salida.extend(l.as_bytes());
        salida.push(b'\n');
    }
    salida
}

async fn registro(
    State(m): State<Motor>,
    Path(id): Path<String>,
    Query(q): Parametros,
) -> Result<Bytes, Falla> {
    let (c, _) = m.ver(&id).await?;
    let crudo = tokio::fs::read(m.registro(&c)).await.unwrap_or_default();
    let lineas = q.get("tail").and_then(|t| t.parse().ok()).unwrap_or(usize::MAX);
    Ok(tramas(&String::from_utf8_lossy(&crudo), lineas).into())
}

/// Memoria (bytes) y tiempo de procesador (nanosegundos) del grupo completo de un programa.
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

async fn consumo(State(m): State<Motor>, Path(id): Path<String>) -> Result<Json<Value>, Falla> {
    let (_, e) = m.ver(&id).await?;
    let grupo = e.pid.ok_or(Falla::Conflicto("La aplicación está apagada".into()))?;
    let tomar = || medir(&sistema("/bin/ps", &["-axo", "pgid=,rss=,time="]), grupo);
    let nucleos = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let inicio = std::time::Instant::now();
    let (_, antes) = tomar();
    tokio::time::sleep(Duration::from_millis(500)).await;
    let (memoria, despues) = tomar();
    let sistema_total = inicio.elapsed().as_nanos() as u64 * nucleos;
    let limite = sistema("/usr/sbin/sysctl", &["-n", "hw.memsize"]).parse::<u64>().unwrap_or(0);
    Ok(Json(json!({
        "precpu_stats": { "cpu_usage": { "total_usage": antes }, "system_cpu_usage": 0 },
        "cpu_stats": {
            "cpu_usage": { "total_usage": despues },
            "system_cpu_usage": sistema_total,
            "online_cpus": nucleos,
        },
        "memory_stats": { "usage": memoria, "limit": limite, "stats": {} },
    })))
}

async fn imagenes() -> Json<Value> {
    let lista: Vec<Value> =
        PROGRAMAS.iter().map(|p| json!({ "Id": p.imagen, "RepoTags": [p.imagen] })).collect();
    Json(lista.into())
}

async fn traer(Query(q): Parametros) -> Result<String, Falla> {
    let base = q.get("fromImage").cloned().unwrap_or_default();
    let imagen = match q.get("tag") {
        Some(t) => format!("{base}:{t}"),
        None => base,
    };
    match programa_de(&imagen) {
        Some(_) => Ok(json!({ "status": "Incluida en Alforja" }).to_string() + "\n"),
        None => Err(Falla::NoExiste(format!("{imagen} no está disponible en la versión para Mac"))),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tramas_respeta_tildes_y_el_limite_de_lineas() {
        let t = tramas("uno\ndos\naño\n", 2);
        assert_eq!(&t[..12], b"\x01\0\0\0\0\0\0\x04dos\n");
        assert_eq!(&t[12..20], b"\x01\0\0\0\0\0\0\x05");
        assert_eq!(&t[20..], "año\n".as_bytes());
        assert!(tramas("", 5).is_empty());
    }

    #[test]
    fn fecha_en_formato_de_docker() {
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(1_798_043_168);
        assert_eq!(fecha(Some(t)), "2026-12-23T16:26:08Z");
        assert_eq!(fecha(None), "1970-01-01T00:00:00Z");
        let bisiesto = SystemTime::UNIX_EPOCH + Duration::from_secs(1_709_164_800);
        assert_eq!(fecha(Some(bisiesto)), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn medir_suma_solo_el_grupo() {
        let ps = "  42  1000   0:01.50\n  7  99  9:00.00\n  42  24  1:00:00.00\n basura\n";
        assert_eq!(medir(ps, 42), (1024 * 1024, 3_601_500_000_000));
    }
}
