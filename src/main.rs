// Release builds are GUI-only (no console window on Windows).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;

use kagero::app::KageroApp;
use kagero::config::Config;
use kagero::services::{links, logging};
use kagero::ui::icons::logo_rgba;

fn main() {
    // Before anything opens a file in the data folder.
    let moved = std::env::var_os("APPDATA").map(|a| Config::move_old_data(Path::new(&a)));
    let data_dir = Config::default_dir();
    // A click on a palette on the website: hand it to the Kagero that is already open.
    // This comes before the log, which would overwrite the one of the open window.
    let argument = std::env::args_os().nth(1);
    let link = argument
        .as_ref()
        .and_then(|a| a.to_str())
        .filter(|a| links::is_link(a))
        .map(str::to_owned);
    let receiving = data_dir.as_deref().and_then(links::claim);
    let mut not_handed_over = None;
    if let (Some(link), None, Some(dir)) = (&link, &receiving, &data_dir) {
        match links::hand_over(dir, link) {
            Ok(()) => return,
            Err(e) => not_handed_over = Some(e),
        }
    }

    logging::init(data_dir.as_deref());
    tracing::info!("Kagero {} starting", kagero::APP_VERSION);
    match moved {
        Some(Ok(Some(dir))) => tracing::info!("moved Kagero's data to {}", dir.display()),
        Some(Err(e)) => tracing::warn!("could not move Kagero's data from OnibiLab: {e}"),
        _ => {}
    }
    if let Some(e) = not_handed_over {
        tracing::warn!("could not hand the link over: {e}");
    }

    let (rgba, width, height) = logo_rgba(4);
    // The window starts centered; the app maximizes it on its first frame when the
    // user left it maximized. (Maximizing at creation is unreliable on Windows with
    // display scaling: the window is marked maximized but keeps its initial size.)
    // Kagero draws its own title bar, so the system frame is turned off.
    let options = eframe::NativeOptions {
        centered: true,
        viewport: egui::ViewportBuilder::default()
            .with_title("Kagero")
            .with_app_id("kagero")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([820.0, 540.0])
            .with_decorations(false)
            .with_resizable(true)
            .with_icon(egui::IconData {
                rgba,
                width,
                height,
            }),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "Kagero",
        options,
        Box::new(|cc| {
            let mut app = KageroApp::new(cc);
            if let Some(receiving) = receiving {
                let ctx = cc.egui_ctx.clone();
                app.receive_links(receiving.watch(move || ctx.request_repaint()));
            }
            if let Some(link) = &link {
                app.open_link(link);
            } else if let Some(path) = argument {
                // `kagero.exe path\to\file.kgr`, for example "Open with" in Explorer.
                app.open_on_start(std::path::PathBuf::from(path));
            }
            Ok(Box::new(app))
        }),
    ) {
        tracing::error!("Kagero could not start: {e}");
        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Kagero")
            .set_description(format!(
                "Kagero could not start.\n\n{e}\n\nYour graphics driver may not support OpenGL 2.0 or newer."
            ))
            .show();
        std::process::exit(1);
    }
}
