//! StackPass: aplicación de escritorio con egui.
//!
//! Por ahora solo contiene las pantallas de prueba de la fase 0, con datos
//! falsos. Se rehacen en la fase 2.

// Sin consola en la versión publicada.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align, Color32, CornerRadius, Event, FontData, FontDefinitions, FontFamily, FontId, Id,
    Key, Layout, Modifiers, Rect, RichText, Role, Sense, Stroke, StrokeKind, TextEdit, TextStyle,
    UiBuilder, Vec2, WidgetInfo, accesskit, emath::easing, pos2, vec2,
};

/// Contraseña de las pantallas de prueba. No protege nada: los datos son falsos.
const DEMO_PASSWORD: &str = "prueba";

const LIST_WIDTH: f32 = 320.0;
const ROW_HEIGHT: f32 = 52.0;
/// Duración del deslizamiento del listado y del fundido de la ficha.
const OPEN_TIME: f32 = 0.25;
/// Tiempo que se muestra el aviso de «copiada».
const STATUS_SECONDS: f64 = 4.0;

struct DemoEntry {
    title: &'static str,
    username: &'static str,
    password: &'static str,
    url: &'static str,
    category: &'static str,
    description: &'static str,
}

const ENTRIES: [DemoEntry; 4] = [
    DemoEntry {
        title: "Banco",
        username: "usuario.demo",
        password: "falsa-banco-1234",
        url: "https://banco.example",
        category: "Finanzas",
        description: "Cuenta compartida. La tarjeta caduca en marzo.",
    },
    DemoEntry {
        title: "Biblioteca",
        username: "lector42",
        password: "falsa-biblio-5678",
        url: "https://biblioteca.example",
        category: "Ocio",
        description: "",
    },
    DemoEntry {
        title: "Correo",
        username: "demo@correo.example",
        password: "falsa-correo-9012",
        url: "https://correo.example",
        category: "Personal",
        description: "Correo de recuperación: otro@correo.example",
    },
    DemoEntry {
        title: "Tienda",
        username: "demo@correo.example",
        password: "falsa-tienda-3456",
        url: "https://tienda.example",
        category: "Compras",
        description: "",
    },
];

/// Copia un texto al portapapeles.
///
/// Solo para las pantallas de prueba: el borrado automático y la exclusión del
/// historial de Windows llegan en la fase 3.
fn copy_to_clipboard(text: &str) -> Result<(), arboard::Error> {
    arboard::Clipboard::new()?.set_text(text)
}

/// Estado de la pantalla de lista. Se crea de nuevo al desbloquear.
#[derive(Default)]
struct EntriesState {
    current: usize,
    detail_open: bool,
    revealed: bool,
    search: String,
    status: String,
    /// Momento en que el aviso empieza a desvanecerse.
    status_until: f64,
    /// La selección ha cambiado con el teclado y hay que llevarla a la vista.
    scroll_to_current: bool,
    /// La fila seleccionada debe recibir el foco, para que el lector de
    /// pantalla anuncie la entrada.
    focus_current: bool,
}

impl EntriesState {
    /// Al desbloquear, el foco empieza en la lista, como en la prueba de Slint.
    fn new() -> Self {
        Self {
            focus_current: true,
            ..Self::default()
        }
    }
}

fn row_id(index: usize) -> Id {
    Id::unique(("row", index))
}

#[derive(Default)]
struct App {
    unlocked: bool,
    unlock_failed: bool,
    master: String,
    focus_master: bool,
    entries: EntriesState,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_fonts(load_fonts()?);
        setup_style(&cc.egui_ctx);
        Ok(Self {
            focus_master: true,
            ..Self::default()
        })
    }

    fn unlock(&mut self) {
        let correct = self.master == DEMO_PASSWORD;
        self.master.clear();
        self.unlock_failed = !correct;
        self.unlocked = correct;
        self.focus_master = !correct;
        if correct {
            self.entries = EntriesState::new();
        }
    }

    fn lock(&mut self) {
        self.unlocked = false;
        self.unlock_failed = false;
        self.focus_master = true;
        self.entries = EntriesState::default();
    }

    fn unlock_screen(&mut self, ui: &mut egui::Ui) {
        let width: f32 = 380.0;
        let height: f32 = 300.0;
        let area = ui.max_rect();
        let rect = Rect::from_center_size(area.center(), vec2(width, height.min(area.height())));
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.label(RichText::new("Desbloquear bóveda").text_style(TextStyle::Heading));
                ui.label(RichText::new("personal.stck").weak());
                ui.add_space(4.0);
                let label = ui.label("Contraseña maestra");
                let field = ui
                    .add(
                        TextEdit::singleline(&mut self.master)
                            .password(true)
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(label.id);
                if std::mem::take(&mut self.focus_master) {
                    field.request_focus();
                }
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if self.unlock_failed {
                    let red = if ui.visuals().dark_mode {
                        Color32::from_rgb(0xff, 0x99, 0xa4)
                    } else {
                        Color32::from_rgb(0xc4, 0x2b, 0x1c)
                    };
                    ui.label(RichText::new("Contraseña incorrecta o archivo dañado").color(red));
                }
                let button = ui.add_sized(
                    vec2(ui.available_width(), 32.0),
                    egui::Button::new("Desbloquear").fill(ui.visuals().selection.bg_fill),
                );
                ui.label(
                    RichText::new("Pantalla de prueba: la contraseña es «prueba».")
                        .small()
                        .weak(),
                );
                if enter || button.clicked() {
                    self.unlock();
                }
            },
        );
    }

    fn copy(&mut self, ctx: &egui::Context, index: usize) {
        let entry = &ENTRIES[index];
        let state = &mut self.entries;
        state.status = if copy_to_clipboard(entry.password).is_ok() {
            format!("Contraseña de {} copiada", entry.title)
        } else {
            "No se ha podido copiar la contraseña".to_owned()
        };
        state.status_until = ctx.input(|i| i.time) + STATUS_SECONDS;
    }

    fn select(&mut self, index: usize) {
        let state = &mut self.entries;
        if state.current != index {
            // Al cambiar de entrada, la contraseña vuelve a ocultarse.
            state.revealed = false;
        }
        state.current = index.min(ENTRIES.len() - 1);
    }

    fn open(&mut self) {
        self.entries.revealed = false;
        self.entries.detail_open = true;
    }

    fn close(&mut self) {
        self.entries.revealed = false;
        self.entries.detail_open = false;
    }

    /// Atajos de la lista. Ninguno actúa mientras se escribe en un campo,
    /// para no quitarle el Ctrl+C ni las flechas.
    fn handle_keys(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::L)) {
            self.lock();
            return;
        }
        if ctx.text_edit_focused() {
            return;
        }
        // Las flechas e Intro solo son de la lista si el foco está en ella o en
        // ningún sitio: con un botón enfocado, Intro debe pulsar el botón.
        let focused = ctx.memory(|m| m.focused());
        let on_list = focused.is_none_or(|id| (0..ENTRIES.len()).any(|i| row_id(i) == id));
        let (copy, up, down, enter, escape) = ctx.input_mut(|i| {
            let copy = i.events.iter().any(|e| matches!(e, Event::Copy))
                || i.consume_key(Modifiers::COMMAND, Key::C);
            (
                copy,
                on_list && i.consume_key(Modifiers::NONE, Key::ArrowUp),
                on_list && i.consume_key(Modifiers::NONE, Key::ArrowDown),
                on_list && i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let current = self.entries.current;
        if copy {
            self.copy(ctx, current);
        }
        if up || down {
            let next = if up {
                current.saturating_sub(1)
            } else {
                current + 1
            };
            self.select(next);
            self.entries.scroll_to_current = true;
            self.entries.focus_current = true;
        }
        if enter {
            self.open();
        }
        if escape && self.entries.detail_open {
            self.close();
        }
    }

    fn entries_screen(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.handle_keys(&ctx);

        // 0 con el listado centrado, 1 con la ficha abierta. Se anima este valor
        // y no la posición, para que cambiar el tamaño de la ventana no se anime.
        let progress = ctx.animate_bool_with_time_and_easing(
            Id::unique("open-progress"),
            self.entries.detail_open,
            OPEN_TIME,
            easing::cubic_in_out,
        );

        let area = ui.max_rect();
        let list_left = area.left() + (1.0 - progress) * (area.width() - LIST_WIDTH) / 2.0;
        let list_rect =
            Rect::from_min_size(pos2(list_left, area.top()), vec2(LIST_WIDTH, area.height()));
        ui.scope_builder(
            UiBuilder::new()
                .id_salt("list")
                .max_rect(list_rect)
                .layout(Layout::top_down_justified(Align::Min)),
            |ui| self.list_column(ui, progress),
        );

        // La ficha se mantiene mientras se desvanece al cerrar.
        if progress > 0.0 {
            let left = list_rect.right() + 16.0 + (1.0 - progress) * 24.0;
            let detail_rect = Rect::from_min_max(
                pos2(left, area.top()),
                pos2(
                    left + (area.right() - list_rect.right() - 16.0),
                    area.bottom(),
                ),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .id_salt("detail")
                    .max_rect(detail_rect)
                    .layout(Layout::top_down_justified(Align::Min)),
                |ui| {
                    ui.multiply_opacity(progress);
                    self.detail(ui);
                },
            );
        }
    }

    fn list_column(&mut self, ui: &mut egui::Ui, progress: f32) {
        let ctx = ui.ctx().clone();
        ui.add(
            TextEdit::singleline(&mut self.entries.search)
                .hint_text("Buscar (sin conectar en la prueba)"),
        )
        .accessible_name("Buscar");
        ui.add_space(4.0);

        // El pie se coloca de abajo arriba; la lista ocupa lo que queda.
        ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
            if ui
                .add_sized(
                    vec2(ui.available_width(), 32.0),
                    egui::Button::new("Bloquear (Ctrl+L)"),
                )
                .clicked()
            {
                self.lock();
            }

            let now = ctx.input(|i| i.time);
            let shown = now < self.entries.status_until;
            if shown {
                ctx.request_repaint_after_secs((self.entries.status_until - now) as f32);
            }
            let status_opacity = ctx.animate_bool_with_time(Id::unique("status"), shown, 0.2);
            if !shown && status_opacity == 0.0 {
                // Vacío al terminar, para que copiar otra vez la misma
                // contraseña vuelva a anunciarse.
                self.entries.status.clear();
            }
            ui.scope(|ui| {
                ui.multiply_opacity(status_opacity);
                let status = ui.add_sized(
                    vec2(ui.available_width(), 24.0),
                    egui::Label::new(&self.entries.status),
                );
                // Región activa: el lector de pantalla lee el aviso sin moverse.
                ctx.accesskit_node_builder(status.id, |node| {
                    node.set_live(accesskit::Live::Polite);
                });
            });

            ui.scope(|ui| {
                ui.multiply_opacity(1.0 - progress);
                ui.label(
                    RichText::new("Ctrl+C: copiar contraseña · Intro o doble clic: abrir")
                        .small()
                        .weak(),
                );
            });

            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.rows(ui));
            });
        });
    }

    fn rows(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        for (index, entry) in ENTRIES.iter().enumerate() {
            let selected = index == self.entries.current;
            let id = row_id(index);
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
            // Id fijo para poder darle el foco desde el teclado.
            let row = ui.interact(rect, id, Sense::click());
            let label = format!("{}, {}", entry.title, entry.username);
            row.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &label));
            // `WidgetInfo::selected` lo marcaría como casilla (`toggled`); Windows
            // solo anuncia la selección de una fila con `selected`.
            ctx.accesskit_node_builder(id, |node| {
                node.set_selected(selected);
                node.set_position_in_set(index + 1);
                node.set_size_of_set(ENTRIES.len());
            });

            if selected && std::mem::take(&mut self.entries.focus_current) {
                row.request_focus();
            }
            if row.has_focus() {
                // La fila enfocada se queda las flechas; si no, egui las usa
                // para mover el foco a otro control.
                let filter = egui::EventFilter {
                    vertical_arrows: true,
                    escape: true,
                    ..Default::default()
                };
                ctx.memory_mut(|m| m.set_focus_lock_filter(id, filter));
            }
            if row.gained_focus() && !selected {
                // Se ha llegado con el tabulador: la selección sigue al foco.
                self.select(index);
            }

            let copy_rect = Rect::from_center_size(
                pos2(rect.right() - 6.0 - 16.0, rect.center().y),
                Vec2::splat(32.0),
            );
            let copy = ui.interact(copy_rect, id.with("copy"), Sense::click());
            let copy_label = format!("Copiar contraseña de {}", entry.title);
            copy.widget_info(|| WidgetInfo::labeled(Role::Button, true, &copy_label));

            if selected && std::mem::take(&mut self.entries.scroll_to_current) {
                row.scroll_to_me(None);
            }

            // Fondo y marca de selección, con transiciones suaves.
            let visuals = ui.visuals();
            let ink = visuals.text_color();
            let hover = ctx.animate_bool_with_time(id.with("hover"), row.hovered(), 0.12);
            let chosen = ctx.animate_bool_with_time(id.with("selected"), selected, 0.15);
            let alpha = (0.04 * hover).max(0.08 * chosen);
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(4), ink.gamma_multiply(alpha));
            if row.has_focus() {
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(4),
                    Stroke::new(2.0, ink),
                    StrokeKind::Inside,
                );
            }
            if chosen > 0.0 {
                let marker = Rect::from_center_size(
                    pos2(rect.left() + 1.5, rect.center().y),
                    vec2(3.0, 20.0 * chosen),
                );
                painter.rect_filled(marker, CornerRadius::same(2), visuals.selection.bg_fill);
            }

            let text_left = rect.left() + 14.0;
            let text_width = copy_rect.left() - 8.0 - text_left;
            let title = painter.layout(
                entry.title.to_owned(),
                FontId::proportional(14.0),
                ink,
                text_width,
            );
            let user = painter.layout(
                entry.username.to_owned(),
                FontId::proportional(12.0),
                visuals.weak_text_color(),
                text_width,
            );
            let top = rect.center().y - (title.size().y + user.size().y) / 2.0;
            let user_top = top + title.size().y;
            painter.galley(pos2(text_left, top), title, ink);
            painter.galley(pos2(text_left, user_top), user, ink);

            let pressed = copy.is_pointer_button_down_on();
            let copy_hover = ctx.animate_bool_with_time(id.with("copy-hover"), copy.hovered(), 0.1);
            let copy_alpha = if pressed { 0.2 } else { 0.12 * copy_hover };
            painter.rect_filled(
                copy_rect,
                CornerRadius::same(4),
                ink.gamma_multiply(copy_alpha),
            );
            paint_copy_icon(painter, copy_rect.center(), ink, visuals.panel_fill);
            if copy.has_focus() {
                painter.rect_stroke(
                    copy_rect,
                    CornerRadius::same(4),
                    Stroke::new(2.0, ink),
                    StrokeKind::Inside,
                );
            }
            if copy.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }

            if copy.clicked() {
                self.select(index);
                self.copy(&ctx, index);
            } else if row.double_clicked() {
                self.select(index);
                self.open();
            } else if row.clicked() {
                self.select(index);
                // Quita el foco del buscador para que funcionen los atajos de la lista.
                row.request_focus();
            }
        }
    }

    fn detail(&mut self, ui: &mut egui::Ui) {
        let entry = &ENTRIES[self.entries.current];
        ui.horizontal(|ui| {
            ui.label(RichText::new(entry.title).size(24.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Cerrar").clicked() {
                    self.close();
                }
            });
        });
        ui.label(RichText::new(entry.category).weak());
        ui.add_space(4.0);

        read_only_field(ui, "Usuario", entry.username, false);
        read_only_field(ui, "Contraseña", entry.password, !self.entries.revealed);
        ui.horizontal(|ui| {
            let text = if self.entries.revealed {
                "Ocultar contraseña"
            } else {
                "Mostrar contraseña"
            };
            if ui.button(text).clicked() {
                self.entries.revealed = !self.entries.revealed;
            }
            if ui.button("Copiar contraseña").clicked() {
                let ctx = ui.ctx().clone();
                self.copy(&ctx, self.entries.current);
            }
        });
        read_only_field(ui, "URL", entry.url, false);
        let label = ui.label("Descripción");
        let mut description = entry.description;
        ui.add_sized(
            vec2(ui.available_width(), 90.0),
            TextEdit::multiline(&mut description).frame(read_only_frame(ui)),
        )
        .labelled_by(label.id);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default_margins().show(ui, |ui| {
            if self.unlocked {
                self.entries_screen(ui);
            } else {
                self.unlock_screen(ui);
            }
        });
    }
}

/// Campo de solo lectura con su etiqueta. Se puede seleccionar el texto.
fn read_only_field(ui: &mut egui::Ui, label: &str, value: &str, password: bool) {
    let label = ui.label(label);
    let mut value = value;
    ui.add(
        TextEdit::singleline(&mut value)
            .password(password)
            .desired_width(f32::INFINITY)
            .frame(read_only_frame(ui)),
    )
    .labelled_by(label.id);
}

/// egui pinta los campos de solo lectura sin fondo ni borde, como texto suelto.
/// Se les pone el recuadro de un campo normal para que se reconozcan como campos.
fn read_only_frame(ui: &egui::Ui) -> egui::Frame {
    let style = ui.style();
    let visuals = &style.visuals;
    egui::Frame::new()
        .fill(visuals.text_edit_bg_color())
        .stroke(Stroke::new(
            1.0,
            visuals.widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(visuals.widgets.inactive.corner_radius)
        .inner_margin(style.spacing.button_padding)
}

/// Dos cuadrados superpuestos, como el icono de la prueba de Slint.
fn paint_copy_icon(painter: &egui::Painter, center: egui::Pos2, ink: Color32, fill: Color32) {
    let origin = center - vec2(7.0, 7.0);
    let stroke = Stroke::new(1.0, ink);
    let back = Rect::from_min_size(origin + vec2(4.0, 0.0), Vec2::splat(10.0));
    let front = Rect::from_min_size(origin + vec2(0.0, 4.0), Vec2::splat(10.0));
    painter.rect_stroke(back, CornerRadius::same(2), stroke, StrokeKind::Inside);
    painter.rect_filled(front, CornerRadius::same(2), fill);
    painter.rect_stroke(front, CornerRadius::same(2), stroke, StrokeKind::Inside);
}

/// Fuentes de Windows: Segoe UI para el texto y Consolas para el monoespaciado.
///
/// No se usan las fuentes que trae egui: sus licencias (Ubuntu Font Licence y
/// OFL) no están en la lista de `deny.toml`. Sin fuentes, egui no puede pintar
/// nada, así que si falta Segoe UI la aplicación no arranca.
fn load_fonts() -> Result<FontDefinitions, String> {
    let dir = std::path::PathBuf::from(
        std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
    )
    .join("Fonts");
    let read = |file: &str| std::fs::read(dir.join(file)).ok();

    let mut fonts = FontDefinitions::empty();
    let mut add = |name: &str, bytes: Vec<u8>, families: &[FontFamily]| {
        fonts
            .font_data
            .insert(name.to_owned(), FontData::from_owned(bytes).into());
        for family in families {
            fonts
                .families
                .entry(family.clone())
                .or_default()
                .push(name.to_owned());
        }
    };

    let segoe = read("segoeui.ttf")
        .ok_or_else(|| format!("No se encuentra la fuente Segoe UI en {}", dir.display()))?;
    match read("consola.ttf") {
        Some(consolas) => {
            add("consolas", consolas, &[FontFamily::Monospace]);
            add("segoe", segoe, &[FontFamily::Proportional]);
        }
        None => add(
            "segoe",
            segoe,
            &[FontFamily::Proportional, FontFamily::Monospace],
        ),
    }
    // Símbolos que Segoe UI no tiene. Opcional.
    if let Some(symbols) = read("seguisym.ttf") {
        add(
            "segoe-symbol",
            symbols,
            &[FontFamily::Proportional, FontFamily::Monospace],
        );
    }
    Ok(fonts)
}

/// Tamaños y márgenes parecidos a los del estilo `fluent` de la prueba con Slint.
fn setup_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(12.0));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(24.0));
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.interact_size.y = 32.0;
    });
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("StackPass")
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([700.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "StackPass",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)?))),
    )
}
