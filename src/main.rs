#![windows_subsystem = "windows"]
use std::fs::{self, File};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use eframe::egui;

// Cambia estas dos palabras por tu usuario y tu repositorio de GitHub.
// La app lee las Releases públicas. No hace falta ninguna clave.
const GITHUB_USUARIO: &str = "Jeremydavced";
const GITHUB_REPOSITORIO: &str = "l-conexion";
const NOMBRE_INSTALADOR: &str = "LConexion-Setup.exe";

// Lo que el hilo de internet le manda a la ventana.
enum Aviso {
    Disponible(Actualizacion),
    Listo(PathBuf),
    Fallo,
}

// La dirección del instalador de la versión nueva.
#[derive(Clone)]
struct Actualizacion {
    url: String,
}

struct Laila {
    avisos: Receiver<Aviso>,
    enviar: Sender<Aviso>,
    oferta: Option<Actualizacion>,
    descargando: bool,
    descartado: bool,
}

impl eframe::App for Laila {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.leer_avisos(ui.ctx());

        ui.label("Laila");
        ui.label("Esta línea es de prueba.");
        ui.label("Y esta también, para ver si crece.");
        self.mostrar_aviso(ui);

        let contenido = ui.min_rect().height() + 16.0;
        let monitor = ui.ctx().input(|i| i.viewport().monitor_size);
        if let Some(monitor) = monitor {
            let max_alto = monitor.y * 0.5;
            let alto = contenido.clamp(116.0, max_alto);
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(92.0, alto)));
            let y = monitor.y - alto - 48.0;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(86.0, y)));
        }
    }
}

impl Laila {
    // Mira si el hilo ya contestó. Si todavía no, no espera: la ventana sigue.
    fn leer_avisos(&mut self, ctx: &egui::Context) {
        while let Ok(aviso) = self.avisos.try_recv() {
            match aviso {
                Aviso::Disponible(actualizacion) => {
                    if !self.descartado {
                        self.oferta = Some(actualizacion);
                    }
                }
                Aviso::Listo(ruta) => {
                    self.descargando = false;
                    if self.descartado {
                        let _ = fs::remove_file(ruta);
                    } else if lanzar_instalador(&ruta) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Aviso::Fallo => {
                    self.descargando = false;
                }
            }
        }
    }

    // El aviso solo aparece si GitHub tiene una versión más nueva.
    fn mostrar_aviso(&mut self, ui: &mut egui::Ui) {
        if self.descartado {
            return;
        }
        let Some(actualizacion) = self.oferta.clone() else {
            return;
        };

        ui.separator();
        if self.descargando {
            ui.label("Descargando...");
        } else {
            ui.label("Hay una actualización");
        }

        let ancho = ui.available_width();
        if !self.descargando
            && ui
                .add_sized([ancho, 22.0], egui::Button::new("Actualizar"))
                .clicked()
        {
            self.descargando = true;
            let enviar = self.enviar.clone();
            let ctx = ui.ctx().clone();
            thread::spawn(move || {
                let aviso = match descargar_instalador(&actualizacion.url) {
                    Some(ruta) => Aviso::Listo(ruta),
                    None => Aviso::Fallo,
                };
                let _ = enviar.send(aviso);
                ctx.request_repaint();
            });
        }

        if ui
            .add_sized([ancho, 22.0], egui::Button::new("Después"))
            .clicked()
        {
            self.descartado = true;
            self.oferta = None;
            self.descargando = false;
        }
    }
}

// Pregunta a GitHub cuál es la última Release y si trae el instalador.
// Si no hay internet, el repo no existe o algo falla, devuelve None.
fn buscar_actualizacion() -> Option<Actualizacion> {
    let lista = self_update::backends::github::ReleaseList::configure()
        .repo_owner(GITHUB_USUARIO)
        .repo_name(GITHUB_REPOSITORIO)
        .timeout(Duration::from_secs(20))
        .build()
        .ok()?
        .fetch()
        .ok()?;

    let ultima = lista.latest()?;
    let es_nueva = self_update::version::bump_is_greater(
        self_update::cargo_crate_version!(),
        ultima.version(),
    )
    .ok()?;
    if !es_nueva {
        return None;
    }

    let instalador = ultima
        .assets()
        .iter()
        .find(|archivo| archivo.name() == NOMBRE_INSTALADOR)?;

    Some(Actualizacion {
        url: instalador.download_url().to_string(),
    })
}

// Baja LConexion-Setup.exe a la carpeta temporal. No lo ejecuta.
fn descargar_instalador(url: &str) -> Option<PathBuf> {
    let ruta = std::env::temp_dir().join(NOMBRE_INSTALADOR);
    let archivo = File::create(&ruta).ok()?;
    let descarga = self_update::Download::from_url(url)
        .show_download_progress(false)
        .timeout(Duration::from_secs(180))
        .request_header(
            self_update::http::header::ACCEPT,
            "application/octet-stream",
        )
        .download_to(archivo);

    if descarga.is_err() {
        let _ = fs::remove_file(&ruta);
        return None;
    }
    Some(ruta)
}

// Abre el instalador en otro proceso y espera 2 segundos.
// Así esta app alcanza a cerrarse y Windows puede reemplazar pestana.exe.
fn lanzar_instalador(ruta: &Path) -> bool {
    const SIN_VENTANA: u32 = 0x08000000;
    let comando = format!(
        "ping 127.0.0.1 -n 3 >nul & start \"\" \"{}\"",
        ruta.display()
    );
    Command::new("cmd")
        .args(["/C", &comando])
        .creation_flags(SIN_VENTANA)
        .spawn()
        .is_ok()
}

fn main() -> eframe::Result {
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([92.0, 116.0])
            .with_decorations(false)
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Laila",
        opciones,
        Box::new(|cc| {
            let (enviar, avisos) = mpsc::channel();
            let enviar_revision = enviar.clone();
            let ctx = cc.egui_ctx.clone();
            thread::spawn(move || {
                if let Some(actualizacion) = buscar_actualizacion() {
                    let _ = enviar_revision.send(Aviso::Disponible(actualizacion));
                }
                ctx.request_repaint();
            });
            Ok(Box::new(Laila {
                avisos,
                enviar,
                oferta: None,
                descargando: false,
                descartado: false,
            }))
        }),
    )
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn una_version_mayor_cuenta_como_actualizacion() {
        let hay_nueva = self_update::version::bump_is_greater("0.1.0", "0.2.0").unwrap();
        let misma = self_update::version::bump_is_greater("0.1.0", "0.1.0").unwrap();
        let mas_vieja = self_update::version::bump_is_greater("0.2.0", "0.1.0").unwrap();
        assert!(hay_nueva);
        assert!(!misma);
        assert!(!mas_vieja);
    }
}
