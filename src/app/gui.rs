use super::DRAWING_ALPHA;

use super::GuiMode;
use super::JokowifyApp;
use crate::app::DEFAULT_RESOLUTION;
#[cfg(not(target_arch = "wasm32"))]
use crate::app::calculate;
use crate::app::calculate::ProgressMsg;
use crate::app::calculate::util::Algorithm;
use crate::app::calculate::util::CropScale;
use crate::app::calculate::util::GenerationSettings;
use crate::app::calculate::util::SourceImg;
use crate::app::gif_recorder::GIF_FRAMERATE;
use crate::app::gif_recorder::GIF_RESOLUTION;
use crate::app::gif_recorder::GifStatus;
use crate::app::preset::Preset;
use crate::app::preset::UnprocessedPreset;
use eframe::App;
use eframe::Frame;
use egui::Color32;
use egui::Modal;
use egui::RichText;
use egui::Stroke;
use egui::TextureHandle;
use egui::Window;
use image::buffer::ConvertBuffer;
use image::imageops;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use uuid::Uuid;

const SOURCE_URL: &str = "https://github.com/rayaamrullah/jokowify";

// ---------------------------------------------------------------------------
// Visual language. Near-black workspace so the image is the brightest thing on
// screen, one warm accent reserved for the primary action and the current
// selection, everything else in two neutral layers.
// ---------------------------------------------------------------------------
const BG: Color32 = Color32::from_rgb(14, 15, 19);
const CANVAS_BG: Color32 = Color32::from_rgb(9, 10, 13);
const SURFACE: Color32 = Color32::from_rgb(24, 26, 32);
const SURFACE_HI: Color32 = Color32::from_rgb(34, 37, 46);
const SURFACE_HOVER: Color32 = Color32::from_rgb(46, 50, 62);
const SURFACE_PRESS: Color32 = Color32::from_rgb(56, 61, 75);
const HAIRLINE: Color32 = Color32::from_rgb(40, 44, 54);
const TEXT: Color32 = Color32::from_rgb(236, 238, 242);
const TEXT_SOFT: Color32 = Color32::from_rgb(200, 204, 214);
const MUTED: Color32 = Color32::from_rgb(150, 156, 170);
const ACCENT: Color32 = Color32::from_rgb(224, 164, 88);
const ACCENT_HI: Color32 = Color32::from_rgb(238, 184, 114);
const ACCENT_LO: Color32 = Color32::from_rgb(200, 142, 70);
/// Text on the accent fill.
const INK: Color32 = Color32::from_rgb(28, 20, 8);
const RADIUS: u8 = 8;

/// Drawing palette. The last entry is white, which is how erasing works:
/// it paints over whatever is there.
const PALETTE: [(u32, &str); 6] = [
    (0x000000, "black"),
    (0x86d9e3, "sky"),
    (0x383232, "charcoal"),
    (0xD49976, "skin"),
    (0x793025, "brick"),
    (0xFFFFFF, "white, erases"),
];

fn hex_rgb(hex: u32) -> [u8; 3] {
    [
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    ]
}

#[derive(Default)]
struct GuiImageCache {
    source_preview: Option<egui::TextureHandle>,
    target_preview: Option<egui::TextureHandle>,
    overlap_preview: Option<egui::TextureHandle>,
}

pub(crate) struct GuiState {
    pub last_mouse_pos: Option<(f32, f32)>,
    pub drawing_color: [f32; 4],
    mode: GuiMode,
    pub animate: bool,
    show_progress_modal: Option<Uuid>,
    progress_error: Option<String>,
    last_progress: f32,
    process_cancelled: Arc<AtomicBool>,
    pub presets: Vec<Preset>,
    configuring_generation: Option<(SourceImg, GenerationSettings, GuiImageCache)>,
    saved_config: Option<(SourceImg, GenerationSettings)>,
    pub current_preset: usize,
    error_message: Option<String>,
    /// Which spacing set is installed, so the style is only rebuilt on a change.
    theme_compact: Option<bool>,

    has_jokowified_once: bool,
}

impl GuiState {
    pub fn default(
        presets: Vec<Preset>,
        current_preset: usize,
        has_jokowified_once: bool,
    ) -> GuiState {
        GuiState {
            animate: true,
            presets,
            mode: GuiMode::Transform,
            show_progress_modal: None,
            progress_error: None,
            last_progress: 0.0,
            process_cancelled: Arc::new(AtomicBool::new(false)),
            last_mouse_pos: None,
            drawing_color: [0.0, 0.0, 0.0, DRAWING_ALPHA],
            configuring_generation: None,
            saved_config: None,
            current_preset,
            error_message: None,
            theme_compact: None,
            has_jokowified_once,
        }
    }

    fn show_progress_modal(&mut self, id: Uuid) {
        self.show_progress_modal = Some(id);
        self.progress_error = None;
        self.last_progress = 0.0;
    }

    fn hide_progress_modal(&mut self) {
        self.show_progress_modal = None;
        self.progress_error = None;
    }

    fn show_error(&mut self, msg: String) {
        self.error_message = Some(msg);
    }

    fn hide_error(&mut self) {
        self.error_message = None;
    }
}

fn install_theme(ctx: &egui::Context, compact: bool) {
    use egui::CornerRadius;
    use egui::{FontFamily, FontId, TextStyle};

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = CANVAS_BG;
    v.faint_bg_color = SURFACE_HI;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = MUTED;
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_stroke = Stroke::new(1.0, HAIRLINE);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };

    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(RADIUS);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.bg_fill = SURFACE_HI;
    v.widgets.inactive.weak_bg_fill = SURFACE_HI;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_SOFT);
    v.widgets.hovered.bg_fill = SURFACE_HOVER;
    v.widgets.hovered.weak_bg_fill = SURFACE_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, TEXT);
    v.widgets.active.bg_fill = SURFACE_PRESS;
    v.widgets.active.weak_bg_fill = SURFACE_PRESS;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.fg_stroke = Stroke::new(1.5, TEXT);
    v.widgets.open.bg_fill = SURFACE_HOVER;
    v.widgets.open.weak_bg_fill = SURFACE_HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT.gamma_multiply(0.6));
    v.selection.bg_fill = ACCENT.gamma_multiply(0.38);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.slider_trailing_fill = true;
    v.text_cursor.stroke = Stroke::new(2.0, ACCENT);
    v.handle_shape = egui::style::HandleShape::Circle;

    let mut style = (*ctx.style()).clone();
    style.visuals = v;

    let mut text = std::collections::BTreeMap::new();
    text.insert(TextStyle::Heading, FontId::new(19.0, FontFamily::Proportional));
    text.insert(TextStyle::Body, FontId::new(15.0, FontFamily::Proportional));
    text.insert(TextStyle::Button, FontId::new(15.0, FontFamily::Proportional));
    text.insert(TextStyle::Small, FontId::new(12.5, FontFamily::Proportional));
    text.insert(TextStyle::Monospace, FontId::new(13.5, FontFamily::Monospace));
    style.text_styles = text;

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(18);
    // Phones get finger-sized targets; desktop stays compact.
    style.spacing.interact_size.y = if compact { 44.0 } else { 34.0 };
    style.spacing.slider_rail_height = 4.0;
    style.spacing.combo_height = 360.0;
    style.interaction.selectable_labels = false;
    ctx.set_style(style);
}

// ---------------------------------------------------------------------------
// Icons, drawn as vectors in one stroke weight so they stay crisp at any zoom.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq)]
enum Icon {
    Play,
    Pencil,
    Back,
    Undo,
    Clear,
    Reverse,
    Download,
    Image,
}

fn paint_icon(p: &egui::Painter, r: egui::Rect, icon: Icon, c: Color32) {
    use egui::Shape;
    let at = |x: f32, y: f32| r.min + egui::vec2(x * r.width(), y * r.height());
    let s = Stroke::new(1.8, c);
    let line = |pts: Vec<egui::Pos2>| Shape::line(pts, s);
    match icon {
        Icon::Play => {
            p.add(Shape::convex_polygon(
                vec![at(0.26, 0.16), at(0.86, 0.5), at(0.26, 0.84)],
                c,
                Stroke::NONE,
            ));
        }
        Icon::Pencil => {
            p.add(Shape::closed_line(
                vec![at(0.66, 0.12), at(0.88, 0.34), at(0.38, 0.84), at(0.16, 0.62)],
                s,
            ));
            p.add(Shape::convex_polygon(
                vec![at(0.16, 0.62), at(0.38, 0.84), at(0.1, 0.9)],
                c,
                Stroke::NONE,
            ));
            p.line_segment([at(0.56, 0.22), at(0.78, 0.44)], s);
        }
        Icon::Back => {
            p.line_segment([at(0.84, 0.5), at(0.2, 0.5)], s);
            p.add(line(vec![at(0.46, 0.24), at(0.2, 0.5), at(0.46, 0.76)]));
        }
        Icon::Undo => {
            let mut pts = vec![at(0.24, 0.36), at(0.6, 0.36)];
            let (cx, cy) = (0.6, 0.56);
            for i in 1..=10 {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 10.0;
                pts.push(at(cx + 0.22 * a.cos(), cy + 0.2 * a.sin()));
            }
            pts.push(at(0.32, 0.76));
            p.add(line(pts));
            p.add(line(vec![at(0.38, 0.22), at(0.24, 0.36), at(0.38, 0.5)]));
        }
        Icon::Clear => {
            p.line_segment([at(0.24, 0.24), at(0.76, 0.76)], s);
            p.line_segment([at(0.76, 0.24), at(0.24, 0.76)], s);
        }
        Icon::Reverse => {
            p.line_segment([at(0.16, 0.32), at(0.8, 0.32)], s);
            p.add(line(vec![at(0.64, 0.16), at(0.82, 0.32), at(0.64, 0.48)]));
            p.line_segment([at(0.84, 0.68), at(0.2, 0.68)], s);
            p.add(line(vec![at(0.36, 0.52), at(0.18, 0.68), at(0.36, 0.84)]));
        }
        Icon::Download => {
            p.line_segment([at(0.5, 0.12), at(0.5, 0.64)], s);
            p.add(line(vec![at(0.28, 0.44), at(0.5, 0.66), at(0.72, 0.44)]));
            p.line_segment([at(0.16, 0.86), at(0.84, 0.86)], s);
        }
        Icon::Image => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(0.1, 0.18), at(0.9, 0.82)),
                2.0,
                s,
                egui::StrokeKind::Middle,
            );
            p.add(line(vec![
                at(0.16, 0.76),
                at(0.4, 0.5),
                at(0.58, 0.68),
                at(0.7, 0.56),
                at(0.84, 0.7),
            ]));
            p.circle_filled(at(0.66, 0.36), 0.07 * r.width(), c);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Primary,
    Secondary,
    Ghost,
}

/// The one button used everywhere: optional icon, optional label, three weights.
fn tool_button(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    text: &str,
    kind: Kind,
    selected: bool,
    min_width: f32,
) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    let icon_side = 16.0;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = (!text.is_empty()).then(|| {
        let fg = if kind == Kind::Primary { INK } else { TEXT };
        ui.painter().layout_no_wrap(text.to_owned(), font.clone(), fg)
    });
    let text_w = galley.as_ref().map_or(0.0, |g| g.size().x);
    let gap = if icon.is_some() && !text.is_empty() { 8.0 } else { 0.0 };
    let content_w = icon.map_or(0.0, |_| icon_side) + gap + text_w;
    let pad = if text.is_empty() { 0.0 } else { 14.0 };
    let w = (content_w + pad * 2.0).max(min_width).max(h);

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, text)
    });

    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let hovered = resp.hovered() && enabled;
        let pressed = resp.is_pointer_button_down_on() && enabled;
        let (fill, stroke, fg) = match kind {
            Kind::Primary => (
                if pressed {
                    ACCENT_LO
                } else if hovered {
                    ACCENT_HI
                } else {
                    ACCENT
                },
                Stroke::NONE,
                INK,
            ),
            _ if selected => (
                ACCENT.gamma_multiply(if hovered { 0.24 } else { 0.16 }),
                Stroke::new(1.0, ACCENT.gamma_multiply(0.7)),
                ACCENT_HI,
            ),
            Kind::Secondary => (
                if pressed {
                    SURFACE_PRESS
                } else if hovered {
                    SURFACE_HOVER
                } else {
                    SURFACE_HI
                },
                Stroke::NONE,
                TEXT,
            ),
            Kind::Ghost => (
                if pressed {
                    SURFACE_HOVER
                } else if hovered {
                    SURFACE_HI
                } else {
                    Color32::TRANSPARENT
                },
                Stroke::NONE,
                if hovered { TEXT } else { TEXT_SOFT },
            ),
        };
        let painter = ui.painter();
        painter.rect(rect, RADIUS, fill, stroke, egui::StrokeKind::Inside);
        if resp.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                RADIUS + 2,
                Stroke::new(1.5, ACCENT),
                egui::StrokeKind::Outside,
            );
        }
        let mut x = rect.center().x - content_w / 2.0;
        if let Some(icon) = icon {
            let ir = egui::Rect::from_min_size(
                egui::pos2(x, rect.center().y - icon_side / 2.0),
                egui::vec2(icon_side, icon_side),
            );
            paint_icon(painter, ir, icon, fg);
            x += icon_side + gap;
        }
        if let Some(galley) = galley {
            let pos = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
            painter.galley(pos, galley, fg);
        }
    }
    resp
}

fn wordmark(ui: &mut egui::Ui) {
    ui.label(RichText::new("jokowify").size(19.0).strong().color(TEXT));
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(MUTED).size(13.0)
}

fn truncate(name: &str, max_chars: usize) -> String {
    if name.chars().count() > max_chars {
        let short: String = name.chars().take(max_chars.saturating_sub(1).max(1)).collect();
        format!("{short}…")
    } else {
        name.to_owned()
    }
}

impl App for JokowifyApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "presets", &self.gui.presets);
        eframe::set_value(storage, "has_jokowified_once", &self.gui.has_jokowified_once);
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut Frame) {
        let Some(rs) = frame.wgpu_render_state() else {
            return;
        };

        // On some browsers the canvas buffer is not scaled by the device pixel ratio, so
        // egui's screen (in points) ends up a fraction or a multiple of the CSS viewport
        // and the whole UI renders at the wrong size. Keep one invariant instead:
        // egui's screen width in points equals the CSS width. Points scale as 1/zoom,
        // so the zoom that restores it is `zoom * screen_points / css_width`. When the
        // browser behaves, that ratio is 1 and nothing happens. This is the only place
        // that sets the zoom.
        #[cfg(target_arch = "wasm32")]
        {
            use std::sync::atomic::{AtomicU8, Ordering};
            // Frames to wait after a change: the new zoom only reaches screen_rect
            // on a later frame, and measuring earlier would overshoot.
            static COOLDOWN: AtomicU8 = AtomicU8::new(3);
            let cooldown = COOLDOWN.load(Ordering::Relaxed);
            if cooldown > 0 {
                COOLDOWN.store(cooldown - 1, Ordering::Relaxed);
            } else if let Some(css_w) = web_sys::window()
                .and_then(|w| w.inner_width().ok())
                .and_then(|v| v.as_f64())
            {
                let points = ctx.screen_rect().width() as f64;
                let zoom = ctx.zoom_factor() as f64;
                if css_w > 100.0 && points > 50.0 {
                    let ratio = points / css_w;
                    if ratio.is_finite() && (ratio - 1.0).abs() > 0.04 {
                        // Clamp hard: a bogus value makes the UI vanish (a black screen).
                        let target = (zoom * ratio).clamp(0.25, 4.0);
                        ctx.set_zoom_factor(target as f32);
                        COOLDOWN.store(3, Ordering::Relaxed);
                    }
                }
            }
        }

        let device = &rs.device;

        // Ensure texture is registered exactly once per allocation
        self.ensure_registered_texture(
            rs,
            if self.size.0 < 512 {
                wgpu::FilterMode::Nearest
            } else {
                wgpu::FilterMode::Linear
            },
        );

        #[cfg(target_arch = "wasm32")]
        self.ensure_worker(ctx);

        // Run GPU pipeline
        if let Some(img) = &self.preview_image {
            // show image
            let img = if img.width() != self.size.0 || img.height() != self.size.1 {
                &image::imageops::resize(
                    img,
                    self.size.0,
                    self.size.1,
                    image::imageops::FilterType::Nearest,
                )
            } else {
                img
            };
            let rgba: image::ImageBuffer<image::Rgba<u8>, Vec<u8>> = img.convert();
            let rgba = rgba.into_raw();
            rs.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.color_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * self.size.0),
                    rows_per_image: Some(self.size.1),
                },
                wgpu::Extent3d {
                    width: self.size.0,
                    height: self.size.1,
                    depth_or_array_layers: 1,
                },
            );
        } else {
            self.run_gpu(rs);

            if self.gui.animate {
                if self.gif_recorder.is_recording() {
                    if self.gif_recorder.no_inflight() {
                        if let Err(e) = self.get_color_image_data(device, &rs.queue) {
                            self.gif_recorder.status = GifStatus::Error(e.to_string());
                        }
                    }
                    match self.gif_recorder.try_write_frame() {
                        Err(e) => {
                            self.gif_recorder.status = GifStatus::Error(e.to_string());
                            self.gui.animate = false;
                        }
                        Ok(true) => {
                            for _ in 0..(60 / GIF_FRAMERATE) {
                                self.sim.update(&mut self.seeds, self.size.0);
                            }

                            self.gif_recorder.frame_count += 1;

                            if self.gif_recorder.should_stop() {
                                // finish recording
                                if !self.gif_recorder.finish(
                                    self.gif_recorder.get_name(self.sim.name(), self.reverse),
                                ) {
                                    // cancelled, or handed over to the browser's save dialog
                                    self.stop_recording_gif(device, &rs.queue);
                                }

                                self.gui.animate = false;
                            } else {
                                // queue next frame
                                if let Err(e) = self.get_color_image_data(device, &rs.queue) {
                                    self.gif_recorder.status = GifStatus::Error(e.to_string());
                                }
                            }
                        }

                        Ok(false) => { /* not ready yet */ }
                    }
                } else {
                    self.sim.update(&mut self.seeds, self.size.0);
                }
                rs.queue
                    .write_buffer(&self.seed_buf, 0, bytemuck::cast_slice(&self.seeds));
                // Update seed texture for WebGL compatibility
                self.update_seed_texture_data(&rs.queue, &self.seeds);
            }
        }

        // Deep link: /?draw opens drawing mode directly (handy on phones).
        #[cfg(target_arch = "wasm32")]
        {
            use std::sync::atomic::{AtomicBool, Ordering};
            // Only once: otherwise leaving drawing mode bounced straight back into it.
            static DEEP_LINK_DONE: AtomicBool = AtomicBool::new(false);
            if !DEEP_LINK_DONE.swap(true, Ordering::Relaxed) {
                let wants_draw = web_sys::window()
                    .and_then(|w| w.location().search().ok())
                    .map(|q| q.contains("draw"))
                    .unwrap_or(false);
                if wants_draw {
                    self.enter_draw_mode(device, &rs.queue);
                }
            }
        }

        // Web drawing: spend a fixed slice of every frame refining the arrangement so the
        // drawing keeps moving, the way the native thread does.
        #[cfg(target_arch = "wasm32")]
        if matches!(self.gui.mode, GuiMode::Draw) {
            self.step_draw_refiner(ctx);
        }

        // Drawing mode: the native refiner thread reports through the same channel.
        if matches!(self.gui.mode, GuiMode::Draw) && self.gui.show_progress_modal.is_none() {
            while let Some(msg) = self.get_latest_msg() {
                match msg {
                    ProgressMsg::UpdatePreview {
                        width,
                        height,
                        data,
                    } => {
                        self.preview_image = image::ImageBuffer::from_vec(width, height, data);
                    }
                    ProgressMsg::Cancelled => {
                        self.gui.process_cancelled.store(false, Ordering::Relaxed);
                        self.preview_image = None;
                    }
                    ProgressMsg::UpdateAssignments(assignments) => {
                        self.sim.set_assignments(assignments, self.size.0)
                    }
                    ProgressMsg::Progress(p) => self.gui.last_progress = p,
                    ProgressMsg::Done(_) => {}
                    ProgressMsg::Error(e) => self.gui.show_error(e),
                }
            }
        }

        let screen = ctx.screen_rect();
        let screen_width = screen.width();
        // Touch-first layout below 620 points: controls move to a bottom bar within
        // thumb reach, and every target becomes 44 points tall.
        let compact = screen_width < 620.0;
        // Wide enough for the whole toolbar on one row.
        let wide = screen_width >= 1000.0;

        if self.gui.theme_compact != Some(compact) {
            install_theme(ctx, compact);
            self.gui.theme_compact = Some(compact);
        }

        let bar_frame = |top: bool| {
            let (x, y) = if compact { (12, 10) } else { (16, 12) };
            egui::Frame::new().fill(BG).inner_margin(egui::Margin {
                left: x,
                right: x,
                top: y,
                // A little extra under the bottom bar for the phone's home indicator.
                bottom: if top { y } else { y + 6 },
            })
        };

        let busy = self.gui.configuring_generation.is_some()
            || self.gui.show_progress_modal.is_some();

        egui::TopBottomPanel::top("top")
            .frame(bar_frame(true))
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| match self.gui.mode {
                    GuiMode::Draw => {
                        ui.horizontal(|ui| {
                            if tool_button(ui, Some(Icon::Back), "back", Kind::Ghost, false, 0.0)
                                .on_hover_text("back to the transformations")
                                .clicked()
                            {
                                self.leave_draw_mode(device, &rs.queue);
                            }
                            ui.add_space(4.0);
                            if tool_button(ui, Some(Icon::Undo), "undo", Kind::Secondary, false, 0.0)
                                .on_hover_text("undo the last stroke")
                                .clicked()
                            {
                                self.undo_stroke(device, &rs.queue);
                            }
                            if tool_button(
                                ui,
                                Some(Icon::Clear),
                                "clear",
                                Kind::Secondary,
                                false,
                                0.0,
                            )
                            .on_hover_text("start over with a blank canvas")
                            .clicked()
                            {
                                self.undo_stack.clear();
                                self.init_canvas(device, &rs.queue);
                            }
                            if !compact {
                                ui.add_space(16.0);
                                self.ui_color_palette(ui, 34.0);
                                if wide {
                                    ui.add_space(8.0);
                                    ui.label(muted("keys 1–6 pick a colour. white erases."));
                                }
                            }
                        });
                    }

                    GuiMode::Transform if compact => {
                        ui.horizontal(|ui| {
                            wordmark(ui);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if tool_button(
                                        ui,
                                        Some(Icon::Pencil),
                                        "",
                                        Kind::Ghost,
                                        false,
                                        0.0,
                                    )
                                    .on_hover_text("drawing mode")
                                    .clicked()
                                    {
                                        self.enter_draw_mode(device, &rs.queue);
                                    }
                                    ui.hyperlink_to(muted("source"), SOURCE_URL);
                                },
                            );
                        });
                        ui.add_space(2.0);
                        let w = ui.available_width();
                        self.ui_new_image_button(ui, w);
                    }

                    GuiMode::Transform => {
                        ui.horizontal(|ui| {
                            wordmark(ui);
                            if wide {
                                ui.add_space(24.0);
                                self.ui_playback_controls(ui, device, &rs.queue, false);
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.hyperlink_to(muted("source"), SOURCE_URL);
                                    ui.add_space(8.0);
                                    self.ui_new_image_button(ui, 0.0);
                                    if tool_button(
                                        ui,
                                        Some(Icon::Pencil),
                                        "draw",
                                        Kind::Secondary,
                                        false,
                                        0.0,
                                    )
                                    .on_hover_text("drawing mode")
                                    .clicked()
                                    {
                                        self.enter_draw_mode(device, &rs.queue);
                                    }
                                },
                            );
                        });
                        if !wide {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                self.ui_playback_controls(ui, device, &rs.queue, false);
                            });
                        }
                    }
                });
            });

        if compact {
            egui::TopBottomPanel::bottom("bottom")
                .frame(bar_frame(false))
                .show(ctx, |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal(|ui| match self.gui.mode {
                            GuiMode::Transform => {
                                self.ui_playback_controls(ui, device, &rs.queue, true);
                            }
                            GuiMode::Draw => {
                                let n = PALETTE.len() as f32;
                                let gap = ui.spacing().item_spacing.x;
                                let side = ((ui.available_width() - gap * (n - 1.0)) / n)
                                    .clamp(30.0, 52.0);
                                self.ui_color_palette(ui, side);
                            }
                        });
                    });
                });
        }

        self.ui_generation_dialog(ctx, device, screen);
        self.ui_progress(ctx, device, &rs.queue, screen_width);

        if self.gui.show_progress_modal.is_none() && !self.gif_recorder.not_recording() {
            Modal::new(format!("recording_progress_{}", self.gif_recorder.id).into()).show(
                ctx,
                |ui| {
                    ui.set_width((screen_width - 48.0).clamp(220.0, 320.0));
                    match self.gif_recorder.status.clone() {
                        GifStatus::Recording => {
                            ui.label(RichText::new("recording gif").strong());
                            ui.label(muted(format!(
                                "frame {} · keep this tab open",
                                self.gif_recorder.frame_count
                            )));
                            ui.add_space(6.0);
                            if tool_button(ui, None, "cancel", Kind::Secondary, false, 0.0)
                                .clicked()
                            {
                                self.stop_recording_gif(device, &rs.queue);
                                self.gui.animate = false;
                            }
                        }

                        GifStatus::Error(err) => {
                            ui.label(RichText::new("the gif could not be made").strong());
                            ui.label(muted(err));
                            ui.add_space(6.0);
                            if tool_button(ui, None, "close", Kind::Secondary, false, 0.0)
                                .clicked()
                            {
                                self.stop_recording_gif(device, &rs.queue);
                            }
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        GifStatus::Complete(path) => {
                            ui.label(RichText::new("gif saved").strong());
                            ui.label(muted(path.display().to_string()));
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if tool_button(ui, None, "show file", Kind::Secondary, false, 0.0)
                                    .clicked()
                                {
                                    opener::reveal(path).ok();
                                }
                                if tool_button(ui, None, "close", Kind::Ghost, false, 0.0)
                                    .clicked()
                                {
                                    self.stop_recording_gif(device, &rs.queue);
                                }
                            });
                        }
                        GifStatus::None => {}
                    }
                },
            );
        }

        if let Some(err) = self.gui.error_message.clone() {
            let mut close = false;
            Window::new("error_dialog")
                .title_bar(false)
                .collapsible(false)
                .movable(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_width((screen_width - 60.0).clamp(220.0, 360.0));
                    ui.label(RichText::new("something went wrong").strong());
                    ui.label(muted(err));
                    ui.add_space(8.0);
                    if tool_button(ui, None, "close", Kind::Secondary, false, 0.0).clicked() {
                        close = true;
                    }
                });
            if close {
                self.gui.hide_error();
            }
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(CANVAS_BG)
                    .inner_margin(if compact { 10 } else { 20 }),
            )
            .show(ctx, |ui| {
                ui.with_layout(
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        if let Some(id) = self.egui_tex_id {
                            let full = ui.available_size();
                            let aspect = self.size.0 as f32 / self.size.1 as f32;
                            let desired = full.x.min(full.y) * egui::vec2(1.0, aspect);
                            let image = ui.add(
                                egui::Image::new((id, desired))
                                    .maintain_aspect_ratio(true)
                                    .sense(egui::Sense::click_and_drag()),
                            );

                            if matches!(self.gui.mode, GuiMode::Draw) {
                                // Cells settle into place after a stroke; without an explicit
                                // repaint request the canvas looks frozen once the finger lifts.
                                if self.gui.animate {
                                    ctx.request_repaint();
                                }
                                let outer = image.rect;
                                let side = outer.width().min(outer.height());
                                let square = egui::Rect::from_center_size(
                                    outer.center(),
                                    egui::vec2(side, side),
                                );
                                // The blank canvas is white on white; outline it.
                                ui.painter().rect_stroke(
                                    square,
                                    0.0,
                                    Stroke::new(1.0, HAIRLINE),
                                    egui::StrokeKind::Outside,
                                );
                                // Interact with the image widget itself: it owns the exact rect
                                // and, unlike raw pointer state, it works for touch drags.
                                if !busy {
                                    self.handle_drawing(ctx, device, &rs.queue, &image);
                                }

                                // Brush preview: on touch there is no cursor, and it makes
                                // an offset between finger and canvas immediately visible.
                                if let Some(pos) = ui.ctx().pointer_latest_pos() {
                                    if square.contains(pos) {
                                        let brush = 30.0 / self.size.0 as f32 * square.width();
                                        ui.painter().circle_stroke(
                                            pos,
                                            brush,
                                            Stroke::new(1.5, Color32::from_gray(110)),
                                        );
                                    }
                                }
                            }
                        } else {
                            ui.label(muted("loading…"));
                        }
                    },
                );
            });

        // Number keys pick a colour while drawing.
        if matches!(self.gui.mode, GuiMode::Draw) && !busy {
            let keys = [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
            ];
            for (key, (hex, _)) in keys.iter().zip(PALETTE.iter()) {
                if ctx.input(|i| i.key_pressed(*key)) {
                    self.set_drawing_color(*hex);
                }
            }
        }

        // continuous repaint for animation
        ctx.request_repaint();
        self.frame_count += 1;
    }
}

impl JokowifyApp {
    fn enter_draw_mode(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.gui.mode = GuiMode::Draw;
        self.undo_stack.clear();
        self.init_canvas(device, queue);
    }

    fn leave_draw_mode(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.gui.mode = GuiMode::Transform;
        // Stops the native refiner thread; it checks this id as it works.
        self.current_drawing_id.fetch_add(1, Ordering::SeqCst);
        #[cfg(target_arch = "wasm32")]
        {
            self.draw_refiner = None;
        }
        self.preview_image = None;
        self.undo_stack.clear();
        let i = self.gui.current_preset.min(self.gui.presets.len() - 1);
        self.change_sim(device, queue, self.gui.presets[i].clone(), i);
        self.gui.animate = true;
    }

    fn set_drawing_color(&mut self, hex: u32) {
        let [r, g, b] = hex_rgb(hex);
        // White paints over the canvas, which is how erasing works here.
        let alpha = if hex == 0xFFFFFF { 1.0 } else { DRAWING_ALPHA };
        self.gui.drawing_color = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, alpha];
    }

    /// Preset picker, play, reverse and gif. One row on every layout.
    fn ui_playback_controls(
        &mut self,
        ui: &mut egui::Ui,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        compact: bool,
    ) {
        let h = ui.spacing().interact_size.y;
        let gap = ui.spacing().item_spacing.x;
        let combo_w = if compact {
            (ui.available_width() - 3.0 * (h + gap) - 4.0).max(90.0)
        } else {
            190.0
        };
        self.ui_preset_combo(ui, device, queue, combo_w);

        if !compact {
            ui.add_space(4.0);
        }
        let play = tool_button(
            ui,
            Some(Icon::Play),
            if compact { "" } else { "play" },
            Kind::Secondary,
            false,
            0.0,
        )
        .on_hover_text("play the transformation again");
        if play.clicked() {
            self.gui.animate = true;
            self.sim.prepare_play(&mut self.seeds, self.reverse);
        }

        let rev = tool_button(
            ui,
            Some(Icon::Reverse),
            if compact { "" } else { "reverse" },
            Kind::Secondary,
            self.reverse,
            0.0,
        )
        .on_hover_text(if self.reverse {
            "reverse is on: Jokowi turns back into the original"
        } else {
            "play it backwards: Jokowi turns back into the original"
        });
        if rev.clicked() {
            self.reverse = !self.reverse;
            self.gui.animate = true;
            self.reset_sim(device, queue);
        }

        let gif_label = if self.reverse { "save reverse gif" } else { "save gif" };
        if tool_button(
            ui,
            Some(Icon::Download),
            if compact { "" } else { gif_label },
            Kind::Secondary,
            false,
            0.0,
        )
        .on_hover_text(gif_label)
        .clicked()
        {
            self.start_gif_recording(device, queue);
        }
    }

    /// The primary action.
    fn ui_new_image_button(&mut self, ui: &mut egui::Ui, min_width: f32) {
        let response = tool_button(
            ui,
            Some(Icon::Image),
            "jokowify new image",
            Kind::Primary,
            false,
            min_width,
        );

        // A tap should not leave a keyboard-focus ring behind.
        response.surrender_focus();

        if response.clicked() {
            if let Some((ref img, ref settings)) = self.gui.saved_config {
                self.gui.configuring_generation = Some((
                    img.clone(),
                    settings.clone_with_new_id(),
                    GuiImageCache::default(),
                ));
            } else {
                prompt_image(
                    "choose image to jokowify",
                    self,
                    |name: String, mut img: SourceImg, app: &mut JokowifyApp| {
                        img = ensure_reasonable_size(img);
                        app.gui.configuring_generation = Some((
                            img,
                            GenerationSettings::default(Uuid::new_v4(), name),
                            GuiImageCache::default(),
                        ));
                    },
                );
            }
        }
    }

    fn ui_preset_combo(
        &mut self,
        ui: &mut egui::Ui,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: f32,
    ) {
        // ~8 points per character at 15 pt, minus the arrow.
        let max_chars = (((width - 36.0) / 8.0) as usize).max(4);
        egui::ComboBox::from_id_salt("preset_select")
            .width(width)
            .height(360.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .selected_text(truncate(&self.sim.name(), max_chars))
            .show_ui(ui, |ui| {
                ui.set_min_width(width.max(200.0));
                let mut to_remove: Option<usize> = None;
                let mut close_menu = false;
                // The five bundled presets stay; your own can be removed.
                let remove_enabled = self.gui.presets.len() > 5;
                let row_h = ui.spacing().interact_size.y;

                for (i, preset) in self.gui.presets.clone().into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        let del_w = if remove_enabled { row_h } else { 0.0 };
                        let spacing = if remove_enabled {
                            ui.spacing().item_spacing.x
                        } else {
                            0.0
                        };
                        let preset_w = (ui.available_width() - del_w - spacing).max(0.0);

                        let selected = i == self.gui.current_preset;
                        let preset_resp = ui.add_sized(
                            [preset_w, row_h],
                            egui::Button::selectable(selected, &preset.inner.name),
                        );

                        if remove_enabled
                            && tool_button(ui, Some(Icon::Clear), "", Kind::Ghost, false, 0.0)
                                .on_hover_text("delete this preset")
                                .clicked()
                        {
                            to_remove = Some(i);
                        } else if preset_resp.clicked() {
                            self.change_sim(device, queue, preset.clone(), i);
                            self.gui.animate = true;
                            self.gui.current_preset = i;
                            close_menu = true;
                        }
                    });
                }

                if let Some(idx) = to_remove {
                    let removed_current = idx == self.gui.current_preset;
                    self.gui.presets.remove(idx);
                    if removed_current {
                        let new_index = idx.min(self.gui.presets.len() - 1);
                        self.change_sim(
                            device,
                            queue,
                            self.gui.presets[new_index].clone(),
                            new_index,
                        );
                        self.gui.current_preset = new_index;
                    } else if idx < self.gui.current_preset {
                        self.gui.current_preset -= 1;
                    }
                }

                if close_menu {
                    ui.close();
                }
            })
            .response
            .on_hover_text("saved transformations");
    }

    fn start_gif_recording(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.gif_recorder.status = GifStatus::Recording;
        self.gif_recorder.encoder = None;
        if let Err(err) = self
            .gif_recorder
            .init_encoder(self.colors.read().unwrap().as_ref())
        {
            self.gif_recorder.status = GifStatus::Error(err.to_string());
        } else {
            self.resize_textures(device, (GIF_RESOLUTION, GIF_RESOLUTION), false);
            self.reset_sim(device, queue);
            self.gui.animate = true;
            for _ in 0..20 {
                self.sim.update(&mut self.seeds, self.size.0);
            }
        }
    }

    /// Colour swatches for drawing mode. Works for touch: no hover-only picker.
    fn ui_color_palette(&mut self, ui: &mut egui::Ui, side: f32) {
        for (i, (hex, name)) in PALETTE.iter().enumerate() {
            let [r, g, b] = hex_rgb(*hex);
            let color = Color32::from_rgb(r, g, b);
            let (rect, resp) =
                ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click());
            let resp = resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("{name} · key {}", i + 1));
            let c = self.gui.drawing_color;
            let selected = (c[0] * 255.0).round() as u8 == r
                && (c[1] * 255.0).round() as u8 == g
                && (c[2] * 255.0).round() as u8 == b;
            let radius = (side * 0.5 - 5.0).min(14.0);
            let p = ui.painter();
            p.circle_filled(rect.center(), radius, color);
            // Black and white disappear against the bar and the canvas; edge them.
            p.circle_stroke(
                rect.center(),
                radius,
                Stroke::new(1.0, Color32::from_white_alpha(40)),
            );
            if selected {
                p.circle_stroke(rect.center(), radius + 3.5, Stroke::new(2.0, ACCENT));
            } else if resp.hovered() {
                p.circle_stroke(rect.center(), radius + 3.5, Stroke::new(1.0, MUTED));
            }
            if resp.clicked() {
                self.set_drawing_color(*hex);
            }
        }
    }

    fn ui_generation_dialog(
        &mut self,
        ctx: &egui::Context,
        device: &wgpu::Device,
        screen: egui::Rect,
    ) {
        if self.gui.configuring_generation.is_none() {
            return;
        }
        let margin = 18.0;
        let dialog_w = (screen.width() - 24.0).clamp(260.0, 600.0);
        let inner_w = dialog_w - margin * 2.0;
        let columns = if inner_w >= 500.0 {
            3
        } else if inner_w >= 290.0 {
            2
        } else {
            1
        };

        let mut start = false;
        let mut cancel = false;
        let mut change_source = false;
        let mut change_target = false;

        Window::new("new_image_dialog")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .movable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::same(margin as i8)),
            )
            .show(ctx, |ui| {
                ui.set_width(inner_w);
                egui::ScrollArea::vertical()
                    .max_height(screen.height() * 0.88 - margin * 2.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        ui.label(RichText::new("new jokowification").size(18.0).strong());
                        ui.label(muted(
                            "Both images get cropped to a square. If both are faces, line up the eyes.",
                        ));
                        ui.add_space(12.0);

                        let Some((source_img, settings, cache)) =
                            self.gui.configuring_generation.as_mut()
                        else {
                            return;
                        };

                        ui.label(muted("name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut settings.name)
                                .desired_width(f32::INFINITY)
                                .margin(egui::vec2(10.0, 8.0)),
                        );
                        ui.add_space(14.0);

                        let target = settings.get_raw_target();
                        let source_img: &SourceImg = source_img;
                        let mut draw_source =
                            |ui: &mut egui::Ui, s: &mut GenerationSettings, c: &mut GuiImageCache| {
                                change_source |= image_crop_gui(
                                    "your image",
                                    "source",
                                    ui,
                                    source_img,
                                    &mut s.source_crop_scale,
                                    &mut c.source_preview,
                                    &mut c.overlap_preview,
                                );
                            };
                        let mut draw_target =
                            |ui: &mut egui::Ui, s: &mut GenerationSettings, c: &mut GuiImageCache| {
                                change_target |= image_crop_gui(
                                    "target",
                                    "target",
                                    ui,
                                    &target,
                                    &mut s.target_crop_scale,
                                    &mut c.target_preview,
                                    &mut c.overlap_preview,
                                );
                            };

                        match columns {
                            3 => {
                                ui.columns(3, |cols| {
                                    draw_source(&mut cols[0], settings, cache);
                                    draw_target(&mut cols[2], settings, cache);
                                    // After both crops, so it never shows last frame's crop.
                                    cols[1].vertical_centered(|ui| {
                                        ui.add_space(52.0);
                                        image_overlap_preview(
                                            ui, settings, cache, source_img, &target,
                                        );
                                        ui.label(muted("both, overlaid"));
                                    });
                                });
                            }
                            2 => {
                                ui.columns(2, |cols| {
                                    draw_source(&mut cols[0], settings, cache);
                                    draw_target(&mut cols[1], settings, cache);
                                });
                            }
                            _ => {
                                draw_source(ui, settings, cache);
                                ui.add_space(10.0);
                                draw_target(ui, settings, cache);
                            }
                        }

                        ui.add_space(10.0);
                        egui::CollapsingHeader::new(RichText::new("advanced").color(TEXT_SOFT))
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.spacing_mut().slider_width =
                                    (ui.available_width() - 160.0).clamp(80.0, 260.0);
                                ui.add(
                                    egui::Slider::new(&mut settings.sidelen, 64..=256)
                                        .text("resolution"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut settings.proximity_importance, 0..=50)
                                        .text("proximity importance"),
                                );
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label("algorithm");
                                    ui.selectable_value(
                                        &mut settings.algorithm,
                                        Algorithm::Genetic,
                                        "fast",
                                    );
                                    ui.selectable_value(
                                        &mut settings.algorithm,
                                        Algorithm::Optimal,
                                        "optimal",
                                    );
                                });
                                ui.label(muted(match settings.algorithm {
                                    Algorithm::Genetic => {
                                        "genetic search. a good result in seconds."
                                    }
                                    Algorithm::Optimal => {
                                        "the best possible match. can take minutes at high resolution."
                                    }
                                }));
                            });

                        ui.add_space(16.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            start = tool_button(ui, None, "jokowify", Kind::Primary, false, 120.0)
                                .clicked();
                            cancel =
                                tool_button(ui, None, "cancel", Kind::Ghost, false, 0.0).clicked();
                        });
                    });
            });

        if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.gui.configuring_generation = None;
            return;
        }

        if change_source {
            prompt_image(
                "choose image to jokowify",
                self,
                |_, mut img: SourceImg, app: &mut JokowifyApp| {
                    img = ensure_reasonable_size(img);
                    if let Some((src, _, cache)) = &mut app.gui.configuring_generation {
                        *src = img;
                        cache.source_preview = None;
                        cache.overlap_preview = None;
                    }
                },
            );
        } else if change_target {
            prompt_image(
                "choose custom target image",
                self,
                |_, mut img: SourceImg, app: &mut JokowifyApp| {
                    img = ensure_reasonable_size(img);
                    if let Some((_, settings, cache)) = &mut app.gui.configuring_generation {
                        settings.set_raw_target(img);
                        cache.target_preview = None;
                        cache.overlap_preview = None;
                    }
                },
            );
        }

        if !start {
            return;
        }
        let Some((img, mut settings, _)) = self.gui.configuring_generation.take() else {
            return;
        };
        self.gui.show_progress_modal(settings.id);
        self.gui.saved_config = Some((img.clone(), settings.clone()));

        // adjust for consistency across resolutions
        settings.proximity_importance = (settings.proximity_importance as f32
            / (settings.sidelen as f32 / 128.0)) as i64;

        self.gui.process_cancelled.store(false, Ordering::Relaxed);

        let unprocessed = UnprocessedPreset {
            name: settings.name.clone(),
            width: img.width(),
            height: img.height(),
            source_img: img.into_raw(),
        };

        self.resize_textures(device, (settings.sidelen, settings.sidelen), false);

        #[cfg(target_arch = "wasm32")]
        {
            self.start_job(unprocessed, settings);
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            std::thread::spawn({
                let tx = self.progress_tx.clone();
                let cancelled = self.gui.process_cancelled.clone();
                move || {
                    let result =
                        calculate::process(unprocessed, settings, &mut tx.clone(), cancelled);
                    if let Err(err) = result {
                        tx.send(ProgressMsg::Error(err.to_string())).ok();
                    }
                }
            });
        }
    }

    fn reset_after_job(&mut self, device: &wgpu::Device) {
        self.preview_image = None;
        self.resize_textures(device, (DEFAULT_RESOLUTION, DEFAULT_RESOLUTION), false);
        self.gui.last_progress = 0.0;
        self.gui.hide_progress_modal();
    }

    fn ui_progress(
        &mut self,
        ctx: &egui::Context,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen_width: f32,
    ) {
        let Some(progress_id) = self.gui.show_progress_modal else {
            return;
        };

        // Drain every message in arrival order before drawing anything.
        while let Some(msg) = self.get_latest_msg() {
            match msg {
                ProgressMsg::Done(new_preset) => {
                    self.reset_after_job(device);
                    self.gui.presets.push(new_preset.clone());
                    let i = self.gui.presets.len() - 1;
                    self.change_sim(device, queue, new_preset, i);
                    self.gui.animate = true;
                    self.gui.has_jokowified_once = true;
                    return;
                }
                ProgressMsg::Progress(p) => self.gui.last_progress = p,
                ProgressMsg::Error(err) => {
                    // Keep it on screen until dismissed; it used to flash for one frame.
                    self.gui.progress_error = Some(err);
                }
                ProgressMsg::UpdatePreview {
                    width,
                    height,
                    data,
                } => {
                    self.preview_image = image::ImageBuffer::from_vec(width, height, data);
                }
                ProgressMsg::Cancelled => {
                    self.reset_after_job(device);
                    return;
                }
                ProgressMsg::UpdateAssignments(assignments) => {
                    self.sim.set_assignments(assignments, self.size.0)
                }
            }
        }

        let mut cancel = false;
        let mut close_error = false;
        let w = (screen_width - 24.0).clamp(240.0, 420.0);
        Window::new(progress_id.to_string())
            .title_bar(false)
            .collapsible(false)
            .movable(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.set_width(w - 32.0);
                if let Some(err) = &self.gui.progress_error {
                    ui.label(RichText::new("that did not work").strong());
                    ui.label(muted(err.clone()));
                    ui.add_space(6.0);
                    close_error =
                        tool_button(ui, None, "close", Kind::Secondary, false, 0.0).clicked();
                    return;
                }
                let cancelling = self.gui.process_cancelled.load(Ordering::Relaxed);
                ui.horizontal(|ui| {
                    let status = if cancelling {
                        "cancelling…".to_owned()
                    } else if self.gui.last_progress == 0.0 {
                        "preparing…".to_owned()
                    } else {
                        format!("jokowifying · {:.0}%", self.gui.last_progress * 100.0)
                    };
                    ui.label(RichText::new(status).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !cancelling {
                            cancel =
                                tool_button(ui, None, "cancel", Kind::Ghost, false, 0.0).clicked();
                        }
                    });
                });
                ui.add(
                    egui::ProgressBar::new(self.gui.last_progress)
                        .desired_height(6.0)
                        .fill(ACCENT)
                        .corner_radius(3),
                );
            });

        if close_error {
            #[cfg(target_arch = "wasm32")]
            {
                // The worker may be dead after an error; start fresh next time.
                if let Some(w) = &self.worker {
                    w.terminate();
                }
                self.worker = None;
            }
            self.reset_after_job(device);
        }

        if cancel {
            #[cfg(target_arch = "wasm32")]
            {
                // A wasm worker cannot be interrupted mid-job; drop it instead.
                if let Some(w) = &self.worker {
                    w.terminate();
                }
                self.worker = None;
                self.reset_after_job(device);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                // The thread notices, then reports Cancelled.
                self.gui.process_cancelled.store(true, Ordering::Relaxed);
            }
        }
    }
}

fn prompt_image(
    title: &'static str,
    app: &mut JokowifyApp,
    callback: impl FnOnce(String, image::RgbImage, &mut JokowifyApp) + 'static,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen_futures::spawn_local;
        let app_ptr: *mut JokowifyApp = app;

        spawn_local(async move {
            if let Some(handle) = rfd::AsyncFileDialog::new()
                .set_title(title)
                .add_filter("image files", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
                .await
            {
                let name = get_default_preset_name(handle.file_name());
                let data = handle.read().await;
                match image::load_from_memory(&data) {
                    Ok(img) => unsafe {
                        if let Some(app) = app_ptr.as_mut() {
                            callback(name, img.to_rgb8(), app);
                        }
                    },
                    Err(e) => unsafe {
                        if let Some(app) = app_ptr.as_mut() {
                            app.gui.show_error(format!(
                                "That file could not be read as an image ({e}). Try a PNG, JPG or WebP."
                            ));
                        }
                    },
                }
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(file) = rfd::FileDialog::new()
            .set_title(title)
            .add_filter("image files", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        {
            let name = get_default_preset_name(
                file.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            );

            match image::open(file) {
                Ok(img) => callback(name, img.to_rgb8(), app),
                Err(e) => app.gui.show_error(format!(
                    "That file could not be read as an image ({e}). Try a PNG, JPG or WebP."
                )),
            }
        }
    }
}

fn ensure_reasonable_size(img: SourceImg) -> SourceImg {
    let max_side = 512;
    let (w, h) = img.dimensions();
    if w <= max_side && h <= max_side {
        return img;
    }
    let scale = (max_side as f32 / w as f32).min(max_side as f32 / h as f32);
    let new_w = ((w as f32 * scale).round() as u32).max(1);
    let new_h = ((h as f32 * scale).round() as u32).max(1);

    image::imageops::resize(&img, new_w, new_h, image::imageops::FilterType::Lanczos3)
}

fn image_overlap_preview(
    ui: &mut egui::Ui,
    settings: &GenerationSettings,
    cache: &mut GuiImageCache,
    source_img: &SourceImg,
    target: &SourceImg,
) {
    let tex = match &cache.overlap_preview {
        Some(t) => t.clone(),
        None => {
            let src_img = settings.source_crop_scale.apply(source_img, 96);
            let tgt_img = settings.target_crop_scale.apply(target, 96);
            let blended = blend_rgb_images(&src_img, &tgt_img, 0.5);
            let p = ui.ctx().load_texture(
                "overlap preview",
                egui::ColorImage::from_rgb([96, 96], blended.as_raw()),
                egui::TextureOptions::LINEAR,
            );
            cache.overlap_preview = Some(p.clone());
            p
        }
    };
    ui.add(egui::Image::from_texture(&tex).corner_radius(6));
}

/// Preview, a change button and the crop sliders for one image.
/// Returns true when the user wants to pick a different file.
fn image_crop_gui(
    title: &str,
    tex_name: &'static str,
    ui: &mut egui::Ui,
    img: &SourceImg,
    crop_scale: &mut CropScale,
    cache: &mut Option<TextureHandle>,
    overlap: &mut Option<TextureHandle>,
) -> bool {
    let mut open_file_dialog = false;
    ui.vertical(|ui| {
        let col_w = ui.available_width();
        ui.label(muted(title));
        let tex = match &cache {
            None => {
                let p = ui.ctx().load_texture(
                    tex_name,
                    egui::ColorImage::from_rgb([160, 160], crop_scale.apply(img, 160).as_raw()),
                    egui::TextureOptions::LINEAR,
                );
                *cache = Some(p.clone());
                p
            }
            Some(t) => t.clone(),
        };
        let side = col_w.min(160.0);
        ui.add(
            egui::Image::from_texture(&tex)
                .fit_to_exact_size(egui::vec2(side, side))
                .corner_radius(6),
        );
        if tool_button(ui, Some(Icon::Image), "change", Kind::Secondary, false, side)
            .on_hover_text(format!("pick a different {title}"))
            .clicked()
        {
            open_file_dialog = true;
        }

        let values = *crop_scale;
        ui.spacing_mut().slider_width = (col_w - 84.0).clamp(60.0, 200.0);
        ui.add(
            egui::Slider::new(&mut crop_scale.scale, 1.0..=5.0)
                .show_value(false)
                .text("zoom"),
        );
        ui.add(
            egui::Slider::new(&mut crop_scale.x, -1.0..=1.0)
                .show_value(false)
                .text("left/right"),
        );
        ui.add(
            egui::Slider::new(&mut crop_scale.y, -1.0..=1.0)
                .show_value(false)
                .text("up/down"),
        );

        if values != *crop_scale {
            *cache = None; // force reload
            *overlap = None;
        }
    });

    open_file_dialog
}

fn get_default_preset_name(mut n: String) -> String {
    let mut name = {
        if let Some(dot) = n.rfind('.') {
            if dot > 0 {
                n.truncate(dot);
            }
        }
        if n.is_empty() {
            "untitled".to_owned()
        } else {
            n
        }
    };
    if name.chars().count() > 20 {
        name = name.chars().take(20).collect();
    }
    name
}

pub fn blend_rgb_images(a: &SourceImg, b: &SourceImg, alpha: f32) -> SourceImg {
    assert_eq!(
        a.dimensions(),
        b.dimensions(),
        "Images must have same dimensions"
    );

    let (w, h) = a.dimensions();
    let k = alpha.clamp(0.0, 1.0);
    let sigma = 1.5;
    let a_blur = imageops::blur(a, sigma);
    let b_blur = imageops::blur(b, sigma);

    let mut out = SourceImg::new(w, h);

    for y in 0..h {
        for x in 0..w {
            let pa = a.get_pixel(x, y);
            let pb = b.get_pixel(x, y);
            let ga = a_blur.get_pixel(x, y);
            let gb = b_blur.get_pixel(x, y);

            let l0 = 0.5 * (ga[0] as f32 + gb[0] as f32);
            let l1 = 0.5 * (ga[1] as f32 + gb[1] as f32);
            let l2 = 0.5 * (ga[2] as f32 + gb[2] as f32);

            let ha0 = pa[0] as f32 - ga[0] as f32;
            let ha1 = pa[1] as f32 - ga[1] as f32;
            let ha2 = pa[2] as f32 - ga[2] as f32;

            let hb0 = pb[0] as f32 - gb[0] as f32;
            let hb1 = pb[1] as f32 - gb[1] as f32;
            let hb2 = pb[2] as f32 - gb[2] as f32;

            let r0 = (l0 + k * (ha0 + hb0)).clamp(0.0, 255.0).round() as u8;
            let r1 = (l1 + k * (ha1 + hb1)).clamp(0.0, 255.0).round() as u8;
            let r2 = (l2 + k * (ha2 + hb2)).clamp(0.0, 255.0).round() as u8;

            out.put_pixel(x, y, image::Rgb([r0, r1, r2]));
        }
    }

    out
}
