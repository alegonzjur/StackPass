//! Prueba de la interfaz con Slint, descartada el 22/12/2026 en favor de egui.
//! Se conserva para comparar. Se ejecuta con `cargo run -p stackpass-slint`.

// Sin consola en la versión publicada.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

/// Contraseña de las pantallas de prueba. No protege nada: los datos son falsos.
const DEMO_PASSWORD: &str = "prueba";

/// Copia un texto al portapapeles.
///
/// Solo para las pantallas de prueba: el borrado automático y la exclusión del
/// historial de Windows llegan en la fase 3.
fn copy_to_clipboard(text: &str) -> Result<(), arboard::Error> {
    arboard::Clipboard::new()?.set_text(text)
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;

    let weak = window.as_weak();
    window.on_unlock(move |password| {
        if let Some(window) = weak.upgrade() {
            let correct = password == DEMO_PASSWORD;
            window.set_unlock_failed(!correct);
            window.set_unlocked(correct);
        }
    });

    let weak = window.as_weak();
    window.on_lock(move || {
        if let Some(window) = weak.upgrade() {
            window.set_unlocked(false);
        }
    });

    window.on_copy_password(|password| copy_to_clipboard(&password).is_ok());

    window.run()
}
