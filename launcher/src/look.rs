//! The look, from Deskline by the same author (luannzin.com's neutral system): one size of Inter, ink in three tiers,
//! hairlines, rows that light up under the pointer, no accent color. Color only means something: red is a fault, green
//! is good. The dusk of the mark (violet, plum, ember, gold in a 4x4 Bayer dither) is the one piece of art, and it does
//! a job: it is how far something has come.

use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, vec2,
};

use crate::i18n::t;

pub const GROUND: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
pub const TILE: Color32 = Color32::from_rgb(0x1f, 0x1f, 0x1f);
const WELL: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1c);
const HAIRLINE: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
const RAISED: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
const HOVER: Color32 = Color32::from_rgb(0x32, 0x32, 0x32);
const PRESSED: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
pub const INK: Color32 = Color32::from_rgb(0xf5, 0xf5, 0xf5);
pub const SOFT: Color32 = Color32::from_rgb(0xb2, 0xb2, 0xb2);
/// 4.5:1 or better on the ground, the tile and the well.
pub const MUTED: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);
/// A fault. Lighter than Deskline's red bar, as it is written in and must be read: 4.5:1 on the ground.
pub const RED: Color32 = Color32::from_rgb(0xe0, 0x6a, 0x6a);
pub const GREEN: Color32 = Color32::from_rgb(0x5a, 0xc8, 0x78);
/// Sky to horizon.
pub const DUSK: [Color32; 4] = [
    Color32::from_rgb(0x3a, 0x2a, 0x6b),
    Color32::from_rgb(0x7a, 0x33, 0x61),
    Color32::from_rgb(0xe0, 0x70, 0x3f),
    Color32::from_rgb(0xff, 0xd1, 0x80),
];
pub const GOLD: Color32 = DUSK[3];
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// One size for everything; what is more important is heavier or brighter.
const SIZE: f32 = 15.0;
const MEDIUM: &str = "medium";
/// The reading column.
pub const COLUMN: f32 = 560.0;

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    };
    add("inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add("inter-medium", include_bytes!("../assets/fonts/Inter-Medium.ttf"));
    add("geist-mono", include_bytes!("../assets/fonts/GeistMono-Regular.ttf"));
    fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "geist-mono".into());
    let fallbacks = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.insert(FontFamily::Proportional, [vec!["inter".into()], fallbacks.clone()].concat());
    fonts.families.insert(FontFamily::Name(MEDIUM.into()), [vec!["inter-medium".into()], fallbacks].concat());
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    (v.panel_fill, v.window_fill, v.faint_bg_color, v.extreme_bg_color, v.code_bg_color) =
        (GROUND, TILE, TILE, WELL, WELL);
    v.window_stroke = Stroke::new(1.0, HAIRLINE);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.hyperlink_color = INK;
    v.weak_text_color = Some(MUTED);
    v.selection.bg_fill = PRESSED;
    v.selection.stroke = Stroke::new(1.0, INK);
    v.text_cursor.stroke = Stroke::new(1.5, INK);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0, SOFT);
    w.noninteractive.corner_radius = CornerRadius::same(6);
    // Pressed, or holding keyboard focus (egui draws both as active): an ink edge.
    for (s, fill, edge) in [
        (&mut w.inactive, RAISED, HAIRLINE),
        (&mut w.hovered, HOVER, PRESSED),
        (&mut w.active, PRESSED, INK),
        (&mut w.open, HOVER, PRESSED),
    ] {
        (s.bg_fill, s.weak_bg_fill) = (fill, fill);
        s.fg_stroke = Stroke::new(1.0, INK);
        s.bg_stroke = Stroke::new(1.0, edge);
        s.corner_radius = CornerRadius::same(6);
        s.expansion = 0.0;
    }
    ctx.all_styles_mut(|style| {
        style.visuals = v.clone();
        style.text_styles = [
            (TextStyle::Body, FontId::proportional(SIZE)),
            (TextStyle::Button, FontId::proportional(SIZE)),
            (TextStyle::Heading, FontId::new(SIZE, FontFamily::Name(MEDIUM.into()))),
            (TextStyle::Small, FontId::proportional(SIZE)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        let s = &mut style.spacing;
        s.item_spacing = vec2(8.0, 8.0);
        s.button_padding = vec2(12.0, 6.0);
        s.interact_size.y = 30.0;
        s.text_edit_width = 280.0;
        if !crate::win::motion() {
            style.animation_time = 0.0;
            style.scroll_animation = egui::style::ScrollAnimation::none();
        }
    });
}

/// Ink, at the medium weight: titles and names.
pub fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(MEDIUM.into())).color(INK)
}

pub fn soft(text: impl Into<String>) -> RichText {
    RichText::new(text).color(SOFT)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED)
}

/// What is measured or typed by a machine.
pub fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text).monospace().color(SOFT)
}

/// Text that runs to more than a line.
pub fn prose(text: impl Into<String>) -> RichText {
    soft(text).line_height(Some(22.0))
}

/// The one filled button of a group: paper ink, ground text. With keyboard focus, a ring just outside it.
pub fn primary(ui: &mut Ui, enabled: bool, text: impl Into<String>) -> Response {
    let label = RichText::new(text).family(FontFamily::Name(MEDIUM.into())).color(if enabled { GROUND } else { MUTED });
    let fills = if enabled { [INK, Color32::from_gray(0xde), Color32::from_gray(0xc8)] } else { [RAISED; 3] };
    let r = ui
        .scope(|ui| {
            let w = &mut ui.visuals_mut().widgets;
            for (s, fill) in [
                (&mut w.inactive, fills[0]),
                (&mut w.hovered, fills[1]),
                (&mut w.active, fills[2]),
                (&mut w.noninteractive, fills[0]),
            ] {
                (s.weak_bg_fill, s.bg_stroke) = (fill, Stroke::NONE);
            }
            follow(ui.add_enabled(enabled, egui::Button::new(label).min_size(vec2(0.0, 32.0))))
        })
        .inner;
    if r.has_focus() {
        focus_ring(ui, r.rect.expand(2.0), 8.0, StrokeKind::Outside);
    }
    r
}

pub fn button(ui: &mut Ui, enabled: bool, text: impl Into<String>) -> Response {
    follow(ui.add_enabled(enabled, egui::Button::new(RichText::new(text)).min_size(vec2(0.0, 32.0))))
}

/// Scrolls to what the keyboard has just come to.
pub fn follow(r: Response) -> Response {
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
    r
}

/// Where the keyboard is: a 2px ring.
fn focus_ring(ui: &Ui, rect: Rect, radius: f32, kind: StrokeKind) {
    ui.painter().rect_stroke(rect, radius, Stroke::new(2.0, INK), kind);
}

pub fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, HAIRLINE);
}

/// A name at the left and what `add` puts at the right, in one line.
pub fn line(ui: &mut Ui, name: RichText, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

/// `line` with a hairline under it.
pub fn row(ui: &mut Ui, name: RichText, add: impl FnOnce(&mut Ui)) {
    line(ui, name, add);
    hairline(ui);
}

/// A tab or a language: ink with a hairline under it when it is the current one, soft otherwise.
pub fn tab(ui: &mut Ui, on: bool, label: &str) -> bool {
    let text = if on { strong(label) } else { soft(label) };
    let r = ui.add(egui::Label::new(text).selectable(false).sense(Sense::click()));
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
    if on {
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 6.0, Stroke::new(1.0, INK));
    } else if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r.has_focus() {
        focus_ring(ui, r.rect.expand2(vec2(6.0, 4.0)), 6.0, StrokeKind::Outside);
    }
    r.clicked()
}

/// A few choices side by side. Returns the one that was just picked. `name` is what a screen reader says before it.
pub fn choice<T: Copy + PartialEq>(ui: &mut Ui, name: &str, current: T, all: &[(T, String)]) -> Option<T> {
    let mut picked = None;
    // The row draws from the right.
    for (value, label) in all.iter().rev() {
        let on = *value == current;
        let text = if on { strong(label) } else { muted(label) };
        let r = ui
            .scope(|ui| {
                ui.spacing_mut().button_padding = vec2(10.0, 4.0);
                let w = &mut ui.visuals_mut().widgets.inactive;
                w.weak_bg_fill = if on { PRESSED } else { Color32::TRANSPARENT };
                w.bg_stroke = Stroke::NONE;
                follow(ui.add(egui::Button::new(text)))
            })
            .inner;
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, format!("{name}: {label}")));
        if r.clicked() && !on {
            picked = Some(*value);
        }
    }
    picked
}

/// A small dot with a meaning, and the words for it under the pointer.
pub fn dot(ui: &mut Ui, color: Color32, means: &str) {
    let (rect, r) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.0, color);
    if !means.is_empty() {
        r.on_hover_text(means);
    }
}

/// Paint `rect` with 2px dots on a 3px grid, in whole device pixels, so that they stay crisp at 125% and 150%.
fn dots(ui: &Ui, rect: Rect, at: impl Fn(usize, usize, usize) -> Option<Color32>) {
    let ppp = ui.ctx().pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let (cell, dot) = ((3.0 * ppp).round().max(2.0) / ppp, (2.0 * ppp).round().max(1.0) / ppp);
    let origin = egui::pos2(snap(rect.min.x), snap(rect.min.y));
    let (cols, rows) = ((rect.width() / cell) as usize, (rect.height() / cell) as usize);
    let painter = ui.painter_at(rect);
    for c in 0..cols {
        for r in 0..rows {
            if let Some(color) = at(c, r, cols) {
                let p = origin + vec2(c as f32 * cell, r as f32 * cell);
                painter.rect_filled(Rect::from_min_size(p, vec2(dot, dot)), 0.0, color);
            }
        }
    }
}

fn bayer(c: usize, r: usize) -> f32 {
    f32::from(BAYER[(r % 4) * 4 + c % 4]) / 16.0
}

/// How far something has come, 0 to 1. `None`: it runs, and nobody knows how far it is. Then a front sweeps over it,
/// or it stands half-filled where Windows is set to show no motion.
pub fn meter(ui: &mut Ui, part: Option<f32>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let percent = part.map(|p| f64::from(p) * 100.0);
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, t("Progress"));
        info.value = percent;
        info
    });
    let moving = part.is_none() && ui.style().animation_time > 0.0;
    let front = if moving { (ui.input(|i| i.time) / 2.4).fract() as f32 * 1.3 } else { 0.0 };
    dots(ui, rect, |c, r, cols| {
        let x = c as f32 / cols as f32;
        let lit = match part {
            Some(p) if x <= p => 1.0,
            Some(_) => 0.12,
            None if moving => (front - x).clamp(0.0, 1.0),
            None => 0.5,
        };
        let color = if lit > 0.2 { DUSK[((x * 4.0) as usize).min(3)] } else { DUSK[0] };
        (bayer(c, r) < lit).then_some(color)
    });
    if moving {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// The mark at the whole multiple of its pixels nearest `size`.
pub fn mark(ui: &mut Ui, texture: &egui::TextureHandle, size: f32) {
    let (ppp, art) = (ui.ctx().pixels_per_point(), texture.size()[0] as f32);
    let k = (size * ppp / art).round().max(1.0);
    ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(k * art / ppp)));
}

/// One centered column, left-aligned inside, scrolled by the whole window.
pub fn column(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
        let mut rect = ui.max_rect();
        let width = COLUMN.min(rect.width() - 32.0);
        rect.min.x += (rect.width() - width) / 2.0;
        rect.max.x = rect.min.x + width;
        for (key, pages) in [(egui::Key::PageDown, -0.8), (egui::Key::PageUp, 0.8)] {
            if ui.input(|i| i.key_pressed(key)) {
                ui.scroll_with_delta(vec2(0.0, pages * ui.clip_rect().height()));
            }
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.add_space(32.0);
            add(ui);
            ui.add_space(40.0);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page longer than the window, and Tab again and again: what has the keyboard comes into the window.
    #[test]
    fn the_window_follows_the_keyboard() {
        let ctx = egui::Context::default();
        install(&ctx);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(620.0, 420.0));
        let mut reached = std::collections::BTreeSet::new();
        for frame in 0..1200 {
            let time = Some(f64::from(frame) / 60.0);
            let mut input = egui::RawInput { screen_rect: Some(screen), time, ..Default::default() };
            if frame % 30 == 0 {
                input.events.push(egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let mut page = |ui: &mut Ui| {
                for n in 0..30 {
                    let r = button(ui, true, n.to_string());
                    if r.has_focus() && frame % 30 == 29 {
                        assert!(screen.contains_rect(r.rect), "{n} is at {:?}", r.rect);
                        reached.insert(n);
                    }
                }
            };
            ctx.run_ui(input, |ui| column(ui, "page", &mut page)).drop_without_applying_deltas();
        }
        assert_eq!(reached.len(), 30);
    }
}
