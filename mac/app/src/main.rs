//! Alforja para macOS y Windows. Guías: mac/README.md y windows/README.md

// En Windows, sin esto se abriría una consola negra detrás de la ventana.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod api;
mod arranque;
mod motor;
mod proceso;
mod rutas;
mod sistema;
mod ventana;

use arranque::Nomad;
use rutas::Rutas;

fn main() {
    #[cfg(windows)]
    sistema::aceptar_control_c();
    match std::env::args().nth(1).as_deref() {
        #[cfg(unix)]
        Some("--guardia") => proceso::hacer_guardia(),
        #[cfg(windows)]
        Some("--cerrar") => {
            if let Some(pid) = std::env::args().nth(2).and_then(|p| p.parse().ok()) {
                sistema::mandar_control_c(pid);
            }
        }
        Some("--sin-ventana") => sin_ventana(),
        _ => ventana::abrir(),
    }
}

/// Enciende todo sin ventana, para pruebas o para usarlo solo desde el navegador.
/// Se apaga con Control+C o con la señal de terminar.
#[tokio::main]
async fn sin_ventana() {
    #[cfg(windows)]
    sistema::usar_la_consola();
    let encendido = async {
        Nomad::encender(Rutas::descubrir()?, |paso| println!("{paso}")).await
    };
    match encendido.await {
        Ok(mut nomad) => {
            println!("Listo: {}", arranque::direccion());
            sistema::orden_de_cierre().await;
            println!("Cerrando");
            nomad.apagar().await;
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
