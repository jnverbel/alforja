//! Ventana de la app: pantalla de inicio, panel y menú.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(unix)]
use tauri::menu::AboutMetadata;
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::window::Color;
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::arranque::{Nomad, direccion};
use crate::rutas::Rutas;
use crate::sistema;

/// Pantalla de inicio, que va dentro de la app. Windows no admite direcciones `tauri://`.
const PORTADA: &str = if cfg!(windows) {
    "http://tauri.localhost/index.html"
} else {
    "tauri://localhost/index.html"
};

/// El mismo crema de la portada y del panel.
const FONDO: Color = Color(247, 238, 220, 255);

#[derive(Default)]
struct Sesion {
    nomad: tokio::sync::Mutex<Option<Nomad>>,
    /// Último aviso, para repetirlo si la pantalla de inicio cargó después.
    guion: Mutex<String>,
    cerrando: AtomicBool,
}

pub fn abrir() {
    tauri::Builder::default()
        .manage(Sesion::default())
        .setup(|app| {
            crear_menu(app.handle())?;
            crear_ventana(app.handle(), "principal", WebviewUrl::App("index.html".into()))?;
            tauri::async_runtime::spawn(encender(app.handle().clone()));
            Ok(())
        })
        .on_menu_event(|app, evento| match evento.id().as_ref() {
            "salir" => cerrar(app),
            "navegador" => abrir_fuera(&direccion()),
            "datos" => mostrar_datos(),
            "atras" => en_la_ventana_activa(app, "history.back()"),
            "adelante" => en_la_ventana_activa(app, "history.forward()"),
            "recargar" => en_la_ventana_activa(app, "location.reload()"),
            _ => {}
        })
        .on_window_event(|ventana, evento| {
            if let WindowEvent::CloseRequested { api, .. } = evento
                && ventana.label() == "principal"
            {
                api.prevent_close();
                cerrar(ventana.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| {
            // En Windows suele faltar WebView2, que Windows 11 ya trae.
            let ayuda = if cfg!(windows) { "\nInstala «Microsoft Edge WebView2» y vuelve a intentar." } else { "" };
            sistema::avisar_sin_ventana(&format!("No se pudo abrir la ventana: {e}{ayuda}"));
            std::process::exit(1)
        })
        .run(|app, evento| match evento {
            RunEvent::ExitRequested { api, code: None, .. } => {
                api.prevent_exit();
                cerrar(app);
            }
            // Apagado del equipo o «Salir» desde el Dock: el sistema no espera a la otra vía.
            RunEvent::Exit => tauri::async_runtime::block_on(async {
                if let Some(mut n) = app.state::<Sesion>().nomad.lock().await.take() {
                    n.apagar().await;
                }
            }),
            _ => {}
        });
}

fn crear_ventana(app: &AppHandle, nombre: &str, url: WebviewUrl) -> tauri::Result<()> {
    let (para_navegar, para_abrir) = (app.clone(), app.clone());
    WebviewWindowBuilder::new(app, nombre, url)
        .title("Alforja")
        // Sin esto, en Windows la ventana queda en blanco mientras carga la portada.
        .background_color(FONDO)
        .inner_size(1280.0, 860.0)
        .min_inner_size(400.0, 600.0)
        .on_navigation(move |url| navegar(&para_navegar, url))
        .on_new_window(move |url, _| {
            // Todo ocurre en la misma ventana, para que «Volver al inicio» siempre funcione. Lo
            // de internet se abre en el navegador.
            if es_local(&url) {
                if let Some(v) = para_abrir.get_webview_window("principal") {
                    let _ = v.navigate(url);
                }
            } else {
                abrir_fuera(url.as_str());
            }
            NewWindowResponse::Deny
        })
        .on_page_load(|ventana, carga| {
            if carga.event() == PageLoadEvent::Finished {
                let guion = ventana.state::<Sesion>().guion.lock().unwrap().clone();
                if !guion.is_empty() && !es_local(carga.url()) {
                    let _ = ventana.eval(guion);
                }
            }
        })
        .build()?;
    Ok(())
}

fn es_local(url: &Url) -> bool {
    url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
}

fn navegar(app: &AppHandle, url: &Url) -> bool {
    match url.scheme() {
        "tauri" | "about" | "blob" | "data" => true,
        // Botones de la pantalla de inicio.
        "alforja" => {
            match url.host_str() {
                Some("registros") => mostrar_datos(),
                Some("salir") => cerrar(app),
                _ => {}
            }
            false
        }
        _ if es_local(url) || url.host_str() == Some("tauri.localhost") => true,
        _ => {
            abrir_fuera(url.as_str());
            false
        }
    }
}

async fn encender(app: AppHandle) {
    let sesion = app.state::<Sesion>();
    // Se retiene durante todo el encendido: quien cierre espera a que termine, y así nunca
    // se corta una actualización de la base a la mitad.
    let mut encendido = sesion.nomad.lock().await;
    let resultado = async {
        let avisar = |paso: &str| {
            if !sesion.cerrando.load(Ordering::SeqCst) {
                decir(&app, "avisar", paso)
            }
        };
        Nomad::encender(Rutas::descubrir()?, avisar).await
    };
    match resultado.await {
        Ok(nomad) => {
            *encendido = Some(nomad);
            drop(encendido);
            if sesion.cerrando.load(Ordering::SeqCst) {
                return;
            }
            sesion.guion.lock().unwrap().clear();
            if let (Some(v), Ok(url)) = (app.get_webview_window("principal"), direccion().parse()) {
                let _ = v.navigate(url);
            }
            vigilar_disco(app.clone());
        }
        Err(e) => decir(&app, "fallar", &e),
    }
}

/// Si desconectan el disco no queda nada que guardar: se sale y el guardia apaga el resto.
fn vigilar_disco(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let Ok(rutas) = Rutas::descubrir() else { return };
        while rutas.datos.exists() {
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
        if !app.state::<Sesion>().cerrando.load(Ordering::SeqCst) {
            std::process::exit(1);
        }
    });
}

fn decir(app: &AppHandle, funcion: &str, mensaje: &str) {
    let guion = format!("window.{funcion}?.({})", serde_json::Value::from(mensaje));
    *app.state::<Sesion>().guion.lock().unwrap() = guion.clone();
    if let Some(v) = app.get_webview_window("principal") {
        let _ = v.eval(guion);
    }
}

fn cerrar(app: &AppHandle) {
    if app.state::<Sesion>().cerrando.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        *app.state::<Sesion>().guion.lock().unwrap() =
            "window.avisar?.(\"Guardando y cerrando\")".into();
        if let (Some(v), Ok(url)) =
            (app.get_webview_window("principal"), PORTADA.parse())
        {
            let _ = v.navigate(url);
        }
        if let Some(mut n) = app.state::<Sesion>().nomad.lock().await.take() {
            n.apagar().await;
        }
        app.exit(0);
    });
}

fn abrir_fuera(direccion: &str) {
    if direccion.starts_with("http://") || direccion.starts_with("https://") {
        sistema::abrir(direccion.as_ref());
    }
}

fn mostrar_datos() {
    if let Ok(r) = Rutas::descubrir() {
        sistema::abrir(r.datos.as_ref());
    }
}

fn en_la_ventana_activa(app: &AppHandle, guion: &str) {
    let ventanas = app.webview_windows();
    if let Some(v) = ventanas.values().find(|v| v.is_focused().unwrap_or(false)) {
        let _ = v.eval(guion);
    }
}

#[cfg(unix)]
fn crear_menu(app: &AppHandle) -> tauri::Result<()> {
    let opcion = |id: &str, texto: &str, atajo: &str| {
        let o = MenuItemBuilder::with_id(id, texto);
        if atajo.is_empty() { o.build(app) } else { o.accelerator(atajo).build(app) }
    };
    let nomad = SubmenuBuilder::new(app, "Alforja")
        .about_with_text("Acerca de Alforja", Some(AboutMetadata::default()))
        .separator()
        .item(&opcion("navegador", "Abrir en el navegador", "")?)
        .item(&opcion("datos", "Mostrar la carpeta de datos", "")?)
        .separator()
        .hide_with_text("Ocultar Alforja")
        .hide_others_with_text("Ocultar otras")
        .separator()
        .item(&opcion("salir", "Salir de Alforja", "Cmd+Q")?)
        .build()?;
    let edicion = SubmenuBuilder::new(app, "Edición")
        .undo_with_text("Deshacer")
        .redo_with_text("Rehacer")
        .separator()
        .cut_with_text("Cortar")
        .copy_with_text("Copiar")
        .paste_with_text("Pegar")
        .select_all_with_text("Seleccionar todo")
        .build()?;
    let visualizacion = SubmenuBuilder::new(app, "Visualización")
        .item(&opcion("atras", "Atrás", "Cmd+[")?)
        .item(&opcion("adelante", "Adelante", "Cmd+]")?)
        .item(&opcion("recargar", "Recargar", "Cmd+R")?)
        .separator()
        .fullscreen_with_text("Pantalla completa")
        .build()?;
    let ventana = SubmenuBuilder::new(app, "Ventana")
        .minimize_with_text("Minimizar")
        .close_window_with_text("Cerrar ventana")
        .build()?;
    let menu = MenuBuilder::new(app).items(&[&nomad, &edicion, &visualizacion, &ventana]).build()?;
    app.set_menu(menu)?;
    Ok(())
}

/// En Windows el menú va dentro de la ventana, así que lleva solo lo propio: copiar, pegar y
/// minimizar ya funcionan con el teclado y los botones de siempre.
#[cfg(windows)]
fn crear_menu(app: &AppHandle) -> tauri::Result<()> {
    let opcion = |id: &str, texto: &str, atajo: &str| {
        let o = MenuItemBuilder::with_id(id, texto);
        if atajo.is_empty() { o.build(app) } else { o.accelerator(atajo).build(app) }
    };
    let alforja = SubmenuBuilder::new(app, "Alforja")
        .item(&opcion("navegador", "Abrir en el navegador", "")?)
        .item(&opcion("datos", "Mostrar la carpeta de datos", "")?)
        .separator()
        .item(&opcion("salir", "Salir de Alforja", "Ctrl+Q")?)
        .build()?;
    let ver = SubmenuBuilder::new(app, "Ver")
        .item(&opcion("atras", "Atrás", "Alt+Left")?)
        .item(&opcion("adelante", "Adelante", "Alt+Right")?)
        .item(&opcion("recargar", "Recargar", "Ctrl+R")?)
        .build()?;
    app.set_menu(MenuBuilder::new(app).items(&[&alforja, &ver]).build()?)?;
    Ok(())
}
