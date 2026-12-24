//! Lo que cambia entre macOS y Windows: procesos, enlaces, discos y el canal del motor. Los dos
//! archivos ofrecen las mismas funciones; el resto de la app no sabe en qué sistema está.

#[cfg(unix)]
mod mac;
#[cfg(unix)]
pub use mac::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
