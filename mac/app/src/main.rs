//! Alforja para macOS. Guía: mac/README.md

mod api;
mod arranque;
mod motor;
mod proceso;
mod rutas;
mod ventana;

use arranque::Nomad;
use rutas::Rutas;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--guardia") => proceso::hacer_guardia(),
        Some("--sin-ventana") => sin_ventana(),
        _ => ventana::abrir(),
    }
}

/// Enciende todo sin ventana, para pruebas o para usarlo solo desde el navegador.
/// Se apaga con Control+C o con la señal de terminar.
#[tokio::main]
async fn sin_ventana() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminar = signal(SignalKind::terminate()).expect("señal de terminar");
    let encendido = async {
        Nomad::encender(Rutas::descubrir()?, |paso| println!("{paso}")).await
    };
    match encendido.await {
        Ok(mut nomad) => {
            println!("Listo: {}", arranque::direccion());
            tokio::select! {
                _ = terminar.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            println!("Cerrando");
            nomad.apagar().await;
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
