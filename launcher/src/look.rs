//! The look: a printed postcard of a run-down coast at dusk. DESIGN.md says what it comes from, which color means what,
//! and which rules hold. Big serif capitals over the picture, spaced capitals of a machine for what is pressed, plain
//! Inter for what is read, hairlines in the place of boxes.

use std::sync::Arc;

use eframe::egui::emath::easing::cubic_out;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Galley, Layout,
    Rect, Response, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextFormat, TextStyle, TextureHandle,
    TextureOptions, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::i18n::t;
use crate::mark::{INKS, Ink, bayer};
use crate::pc::State;
use crate::scene::{self, View};

const fn solid(ink: Ink) -> Color32 {
    Color32::from_rgb(ink[0], ink[1], ink[2])
}

/// The page, and the sea at the foot of the picture.
pub const NIGHT: Color32 = solid(INKS[0]);
/// The bar, and the top of every picture.
pub const DEEP: Color32 = solid(INKS[1]);
/// Wells, pressed outlines, tooltips.
const WELL: Color32 = Color32::from_rgb(0x1e, 0x15, 0x3a);
/// Between rows. Only an ornament.
const HAIRLINE: Color32 = Color32::from_rgb(0x38, 0x29, 0x63);
/// The edge of what can be pressed: 3:1 on the page.
const EDGE: Color32 = Color32::from_rgb(0x7c, 0x6c, 0xb4);
pub const CREAM: Color32 = Color32::from_rgb(0xff, 0xf4, 0xd6);
pub const LILAC: Color32 = Color32::from_rgb(0xcb, 0xbe, 0xf0);
pub const MUTED: Color32 = Color32::from_rgb(0xa8, 0x9b, 0xd1);
/// The one thing to press.
const PINK: Color32 = Color32::from_rgb(0xff, 0xb2, 0xc6);
const PLUM: Color32 = Color32::from_rgb(0x3b, 0x10, 0x3f);
/// Good, done: the lamps' light.
pub const TEAL: Color32 = solid(scene::TEAL);
/// May not be enough, or something new.
pub const GOLD: Color32 = Color32::from_rgb(0xff, 0xd0, 0x8a);
/// A fault.
pub const FAULT: Color32 = Color32::from_rgb(0xff, 0x80, 0x70);

const BODY: f32 = 15.0;
const CAPS: f32 = 12.5;
const DISPLAY: &str = "display";
const MEDIUM: &str = "medium";
/// The widest the content gets, what stays free beside it, and how far a line of text runs.
const SHELL: f32 = 1040.0;
const MEASURE: f32 = 620.0;
/// The column of section titles in a wide window.
const ASIDE: f32 = 220.0;
/// How much of the width a title and the line under it take on the picture: its dark side.
const TITLE_PART: f32 = 0.7;
const LEDE_PART: f32 = 0.55;
const LEDE: f32 = 460.0;

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    let inter = include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice();
    let medium = include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice();
    let mono = include_bytes!("../assets/fonts/GeistMono-Regular.ttf").as_slice();
    let serif = include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf").as_slice();
    for (family, name, bytes) in [
        (FontFamily::Proportional, "inter", inter),
        (FontFamily::Name(MEDIUM.into()), "inter-medium", medium),
        (FontFamily::Monospace, "geist-mono", mono),
        (FontFamily::Name(DISPLAY.into()), "instrument-serif", serif),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(family, vec![name.into(), "inter".into()]);
    }
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    (v.panel_fill, v.window_fill, v.faint_bg_color, v.extreme_bg_color, v.code_bg_color) =
        (NIGHT, WELL, WELL, WELL, WELL);
    v.window_stroke = Stroke::new(1.0, EDGE);
    (v.window_corner_radius, v.menu_corner_radius) = (CornerRadius::ZERO, CornerRadius::ZERO);
    v.hyperlink_color = CREAM;
    v.weak_text_color = Some(MUTED);
    v.selection.bg_fill = solid(INKS[2]);
    v.selection.stroke = Stroke::new(2.0, CREAM);
    v.text_cursor.stroke = Stroke::new(1.5, CREAM);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0, LILAC);
    w.noninteractive.corner_radius = CornerRadius::ZERO;
    for (s, edge) in [(&mut w.inactive, EDGE), (&mut w.hovered, LILAC), (&mut w.active, CREAM), (&mut w.open, CREAM)] {
        (s.bg_fill, s.weak_bg_fill) = (WELL, WELL);
        s.fg_stroke = Stroke::new(1.0, CREAM);
        s.bg_stroke = Stroke::new(1.0, edge);
        s.corner_radius = CornerRadius::ZERO;
        s.expansion = 0.0;
    }
    ctx.all_styles_mut(|style| {
        style.visuals = v.clone();
        style.text_styles = [
            (TextStyle::Body, FontId::proportional(BODY)),
            (TextStyle::Button, FontId::proportional(BODY)),
            (TextStyle::Heading, FontId::proportional(BODY)),
            (TextStyle::Small, FontId::proportional(BODY)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        let s = &mut style.spacing;
        s.item_spacing = vec2(12.0, 8.0);
        s.button_padding = vec2(12.0, 8.0);
        s.interact_size.y = 32.0;
        // Over the picture, which goes on under it.
        s.scroll = egui::style::ScrollStyle::floating();
        if !crate::win::motion() {
            style.animation_time = 0.0;
            style.scroll_animation = egui::style::ScrollAnimation::none();
        }
    });
}

/// Whether Windows is set to show motion. Nothing here needs it: every state also shows without.
fn moves(ui: &Ui) -> bool {
    ui.style().animation_time > 0.0
}

// --- Text -----------------------------------------------------------------------------------------------------------

/// Names, and what was said last.
pub fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(MEDIUM.into())).color(CREAM)
}

pub fn soft(text: impl Into<String>) -> RichText {
    RichText::new(text).color(LILAC)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED).line_height(Some(22.0))
}

/// What is measured or typed by a machine.
pub fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text).monospace().color(LILAC)
}

/// Text that runs to more than a line.
pub fn prose(text: impl Into<String>) -> RichText {
    soft(text).line_height(Some(24.0))
}

/// What went wrong.
pub fn fault(text: impl Into<String>) -> RichText {
    RichText::new(text).color(FAULT).line_height(Some(22.0))
}

/// Has a screen reader say a text as soon as it is there.
pub fn announce(r: &Response) {
    r.ctx.accesskit_node_builder(r.id, |node| node.set_live(egui::accesskit::Live::Polite));
}

/// One line of spaced capitals.
fn caps(ui: &Ui, text: &str, color: Color32) -> Arc<Galley> {
    let mut format = TextFormat::simple(FontId::monospace(CAPS), color);
    format.extra_letter_spacing = 1.2;
    ui.painter().layout_job(egui::text::LayoutJob::single_section(text.to_uppercase(), format))
}

/// Serif capitals, a word at a time. The biggest of `sizes` that fits into `lines` lines, or the last. With `rise`,
/// the words come up one after the other when the text has changed.
pub fn display(ui: &mut Ui, text: &str, sizes: &[f32], lines: usize, rise: bool) -> Response {
    let width = ui.available_width();
    // The words with their places, and how many lines they take. None when one of them is wider than there is room.
    let place = |ui: &Ui, size: f32, width: f32| {
        let mut words: Vec<(Arc<Galley>, f32, usize)> = Vec::new();
        let (mut x, mut line, mut fits) = (0.0, 0, true);
        for word in text.to_uppercase().split_whitespace() {
            let mut format = TextFormat::simple(FontId::new(size, FontFamily::Name(DISPLAY.into())), CREAM);
            format.extra_letter_spacing = -0.012 * size;
            let galley = ui.painter().layout_job(egui::text::LayoutJob::single_section(word.to_owned(), format));
            let wide = galley.size().x;
            if x > 0.0 && x + wide > width {
                (x, line) = (0.0, line + 1);
            }
            fits &= wide <= width;
            words.push((galley, x, line));
            x += wide + 0.22 * size;
        }
        (words, line + 1, fits)
    };
    let last = sizes[sizes.len() - 1];
    let good = |&size: &f32| {
        let (_, count, fits) = place(ui, size, width);
        count <= lines && fits
    };
    let size = sizes.iter().copied().find(good).unwrap_or(last);
    let (mut words, count, _) = place(ui, size, width);
    // As narrow as it gets in that many lines: no word is left alone on the last one.
    for part in (10..20u8).rev() {
        let (even, same, fits) = place(ui, size, width * f32::from(part) / 20.0);
        if same > count || !fits {
            break;
        }
        words = even;
    }
    // Capitals need no room for descenders, but a cedilla hangs, and accents stand over them.
    let leading = 1.05 * size;
    let (rect, r) = ui.allocate_exact_size(vec2(width, leading * count as f32), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));

    let now = ui.input(|i| i.time);
    let since = ui.data_mut(|d| {
        let last = d.get_temp_mut_or_insert_with(egui::Id::unique("risen"), || (String::new(), now));
        if rise && last.0 != text {
            *last = (text.to_owned(), now);
        }
        (now - last.1) as f32
    });
    for (n, (galley, x, line)) in words.into_iter().enumerate() {
        let part = if rise && moves(ui) { ((since - 0.05 * n as f32) / 0.3).clamp(0.0, 1.0) } else { 1.0 };
        if part < 1.0 {
            ui.ctx().request_repaint();
        }
        let part = cubic_out(part);
        let Some(base) = galley.rows.first().and_then(|r| r.glyphs.first().map(|g| r.pos.y + g.pos.y)) else {
            continue;
        };
        let y = leading * line as f32 + 0.82 * size - base + 0.3 * size * (1.0 - part);
        ui.painter().add(egui::epaint::TextShape::new(rect.min + vec2(x, y), galley, CREAM).with_opacity_factor(part));
    }
    r
}

// --- Buttons --------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Solid,
    Outline,
    Quiet,
}

/// The one filled button of a page.
pub fn primary(ui: &mut Ui, enabled: bool, text: impl AsRef<str>) -> Response {
    press(ui, Kind::Solid, enabled, text.as_ref())
}

pub fn button(ui: &mut Ui, enabled: bool, text: impl AsRef<str>) -> Response {
    press(ui, Kind::Outline, enabled, text.as_ref())
}

/// For what is seldom wanted: underlined, with no box.
pub fn quiet(ui: &mut Ui, enabled: bool, text: impl AsRef<str>) -> Response {
    press(ui, Kind::Quiet, enabled, text.as_ref())
}

fn press(ui: &mut Ui, kind: Kind, enabled: bool, text: &str) -> Response {
    let enabled = enabled && ui.is_enabled();
    let ink = match (kind, enabled) {
        (_, false) => MUTED,
        (Kind::Solid, _) => PLUM,
        (Kind::Outline, _) => CREAM,
        (Kind::Quiet, _) => LILAC,
    };
    let galley = caps(ui, text, ink);
    let size = match kind {
        Kind::Solid => vec2((galley.size().x + 56.0).max(148.0), 48.0),
        Kind::Outline => vec2(galley.size().x + 36.0, 40.0),
        // No box, so its words stand on the edge.
        Kind::Quiet => vec2(galley.size().x, 40.0),
    };
    let (rect, r) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let r = follow(r);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    let over = over(ui, &r);
    let down = enabled && r.is_pointer_button_down_on();
    let place = (rect.center() - galley.size() / 2.0).round();
    let mut shapes = Vec::new();
    match kind {
        Kind::Solid if enabled => {
            let fill = if down { Color32::from_rgb(0xf0, 0x8f, 0xa8) } else { PINK.lerp_to_gamma(CREAM, 0.45 * over) };
            shapes.push(Shape::rect_filled(rect, 0.0, fill));
        }
        Kind::Solid | Kind::Outline => {
            // Not clear: it also stands on the picture.
            let fill = if down { DEEP } else { NIGHT.lerp_to_gamma(WELL, over) };
            let edge = if enabled { EDGE.lerp_to_gamma(CREAM, over) } else { HAIRLINE };
            shapes.push(Shape::rect_filled(rect, 0.0, fill));
            shapes.push(Shape::rect_stroke(rect, 0.0, Stroke::new(1.0, edge), StrokeKind::Inside));
        }
        Kind::Quiet => {
            let y = place.y + galley.size().y + 2.0;
            let x = egui::Rangef::new(place.x, place.x + galley.size().x);
            shapes.push(Shape::hline(x, y, Stroke::new(1.0, EDGE.lerp_to_gamma(CREAM, over))));
        }
    }
    shapes.push(Shape::galley(place, galley, ink));
    let small = if moves(ui) && enabled {
        let id = r.id.with("press");
        1.0 - 0.03 * ui.ctx().animate_bool_with_time_and_easing(id, r.is_pointer_button_down_on(), 0.12, cubic_out)
    } else {
        1.0
    };
    for mut shape in shapes {
        if small < 1.0 {
            let about = egui::emath::TSTransform::from_translation(rect.center().to_vec2());
            shape.transform(about * egui::emath::TSTransform::from_scaling(small) * about.inverse());
        }
        ui.painter().add(shape);
    }
    if enabled && r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r.has_focus() {
        focus_ring(ui, rect.expand2(if kind == Kind::Quiet { vec2(6.0, 0.0) } else { vec2(3.0, 3.0) }));
    }
    r
}

/// Has a screen reader say what a button is for after its name, where several on a page have the same.
pub fn of(r: Response, what: &str) -> Response {
    r.ctx.accesskit_node_builder(r.id, |node| {
        let name = node.label().unwrap_or_default().to_owned();
        node.set_label(format!("{name}: {what}"));
    });
    r
}

/// How far the pointer's light is on, 0 to 1. Never on what cannot be pressed.
fn over(ui: &Ui, r: &Response) -> f32 {
    let time = if moves(ui) { 0.1 } else { 0.0 };
    let on = r.hovered() && r.sense.senses_click();
    ui.ctx().animate_bool_with_time_and_easing(r.id.with("over"), on, time, cubic_out)
}

/// Scrolls to what the keyboard has just come to.
pub fn follow(r: Response) -> Response {
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
    r
}

/// Where the keyboard is.
fn focus_ring(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(2.0, CREAM), StrokeKind::Inside);
}

/// A page in the bar, or a language: cream with a line under it when it is the current one. `means` is what a screen
/// reader says; `new` puts a dot behind it.
pub fn tab(ui: &mut Ui, on: bool, label: &str, means: &str, new: bool) -> bool {
    let galley = caps(ui, label, if on { CREAM } else { LILAC });
    let dot = if new { 12.0 } else { 0.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + dot, 32.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, means));
    let place = pos2(rect.left(), (rect.center().y - galley.size().y / 2.0).round());
    let color = if on || r.hovered() { CREAM } else { LILAC };
    if on {
        let line = Rect::from_min_size(rect.left_bottom() - vec2(0.0, 5.0), vec2(galley.size().x, 2.0));
        ui.painter().rect_filled(line, 0.0, PINK);
    }
    if new {
        ui.painter().circle_filled(pos2(rect.right() - 4.0, rect.center().y - 1.0), 3.0, GOLD);
    }
    ui.painter().galley_with_override_text_color(place, galley, color);
    if r.hovered() && !on {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r.has_focus() {
        focus_ring(ui, rect.expand2(vec2(6.0, 0.0)));
    }
    r.clicked()
}

/// A step of getting ready in the bar: a check when it is done, cream when it is the one now.
pub fn step(ui: &mut Ui, label: &str, done: bool, now: bool, means: &str) {
    let color = if now {
        CREAM
    } else if done {
        TEAL
    } else {
        LILAC
    };
    let galley = caps(ui, label, color);
    let room = if done { 18.0 } else { 0.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + room, 32.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, means));
    if done {
        check(ui, rect.left_center() + vec2(6.0, 0.0));
    }
    let place = pos2(rect.left() + room, (rect.center().y - galley.size().y / 2.0).round());
    if now {
        let line = Rect::from_min_size(rect.left_bottom() - vec2(0.0, 5.0), vec2(galley.size().x, 2.0));
        ui.painter().rect_filled(line, 0.0, PINK);
    }
    ui.painter().galley(place, galley, color);
}

fn check(ui: &Ui, c: egui::Pos2) {
    let points = vec![c + vec2(-5.0, 0.5), c + vec2(-1.5, 4.0), c + vec2(5.5, -4.0)];
    ui.painter().line(points, Stroke::new(1.75, TEAL));
}

/// A few choices side by side. Returns the one that was just picked. `name` is what a screen reader says before it.
pub fn choice(ui: &mut Ui, name: &str, now: &str, all: &[(&'static str, String)]) -> Option<&'static str> {
    // In the row, which draws from the right; one under the other where they do not fit in it (the profiles).
    let wide: f32 = all.iter().map(|(_, label)| caps(ui, label, MUTED).size().x + 20.0).sum();
    if wide <= ui.available_width() {
        return options(ui, name, now, all.iter().rev());
    }
    ui.with_layout(Layout::top_down(Align::Max), |ui| options(ui, name, now, all.iter())).inner
}

fn options<'a>(
    ui: &mut Ui,
    name: &str,
    now: &str,
    all: impl Iterator<Item = &'a (&'static str, String)>,
) -> Option<&'static str> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.x = 0.0;
    for (value, label) in all {
        let on = *value == now;
        let galley = caps(ui, label, if on { CREAM } else { MUTED });
        let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 32.0), Sense::click());
        let r = follow(r);
        r.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, format!("{name}: {label}")));
        let light = over(ui, &r);
        if on {
            ui.painter().rect(rect, 0.0, DEEP, Stroke::new(1.0, CREAM), StrokeKind::Inside);
        }
        let color = if on { CREAM } else { MUTED.lerp_to_gamma(CREAM, light) };
        let place = (rect.center() - galley.size() / 2.0).round();
        ui.painter().galley_with_override_text_color(place, galley, color);
        if r.hovered() && !on {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if r.has_focus() {
            focus_ring(ui, rect.expand(3.0));
        }
        if r.clicked() && !on {
            picked = Some(*value);
        }
    }
    picked
}

// --- Rows -----------------------------------------------------------------------------------------------------------

pub fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, HAIRLINE);
}

/// A name at the left and what `add` puts at the right, in one line. In two where a line is too short for both.
pub fn line(ui: &mut Ui, name: RichText, add: impl FnOnce(&mut Ui)) {
    let one = ui.available_width() >= 500.0;
    if !one {
        ui.add_space(8.0);
        ui.label(name.clone());
    }
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        if one {
            ui.label(name);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

/// `line` with a hairline under it.
pub fn row(ui: &mut Ui, name: RichText, add: impl FnOnce(&mut Ui)) {
    line(ui, name, add);
    hairline(ui);
}

/// A check, an exclamation mark or a cross, with the words for it.
pub fn sign(ui: &mut Ui, state: State, means: &str) {
    let (rect, r) = ui.allocate_exact_size(vec2(16.0, 18.0), Sense::hover());
    let c = rect.center();
    let at = |x: f32, y: f32| c + vec2(x, y);
    let stroke = |color| Stroke::new(1.75, color);
    let p = ui.painter();
    match state {
        State::Good => check(ui, c),
        State::Doubt => {
            p.line_segment([at(0.0, -6.0), at(0.0, 2.0)], stroke(GOLD));
            p.circle_filled(at(0.0, 5.5), 1.3, GOLD);
        }
        State::Bad => {
            p.line_segment([at(-4.5, -4.5), at(4.5, 4.5)], stroke(FAULT));
            p.line_segment([at(-4.5, 4.5), at(4.5, -4.5)], stroke(FAULT));
        }
    }
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, means));
    r.on_hover_text(means);
}

/// A key of the keyboard.
pub fn key(ui: &mut Ui, name: &str, means: &str) {
    let galley = caps(ui, name, LILAC);
    let (rect, r) = ui.allocate_exact_size(galley.size() + vec2(10.0, 6.0), Sense::hover());
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    ui.painter().galley((rect.center() - galley.size() / 2.0).round(), galley, LILAC);
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, means));
    r.on_hover_text(means);
}

/// How far something has come, 0 to 1, in the inks of the picture from the night to the sun. `None`: it runs, and
/// nobody knows how far it is. Then a front sweeps over it, or it stands half-filled where Windows is set to show no
/// motion.
pub fn meter(ui: &mut Ui, part: Option<f32>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let percent = part.map(|p| f64::from(p) * 100.0);
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ProgressIndicator, true, t("Progress"));
        info.value = percent;
        info
    });
    let moving = part.is_none() && moves(ui) && ui.input(|i| i.focused);
    let front = if moving { (ui.input(|i| i.time) / 2.4).fract() as f32 * 1.3 } else { 0.0 };
    let cell = cell(ui);
    let (cols, rows) = ((rect.width() / cell) as usize, (rect.height() / cell) as usize);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, WELL);
    for c in 0..cols {
        let x = c as f32 / cols as f32;
        let lit = match part {
            Some(p) if x <= p => 1.0,
            Some(_) => 0.06,
            None if moving => (front - x).clamp(0.0, 1.0),
            None => 0.5,
        };
        let color = solid(INKS[if lit > 0.1 { 2 + (x * 5.0) as usize } else { 2 }]);
        for r in 0..rows {
            if bayer(c, r) < lit {
                let p = rect.min + vec2(c as f32 * cell, r as f32 * cell);
                painter.rect_filled(Rect::from_min_size(p, Vec2::splat(cell)), 0.0, color);
            }
        }
    }
    if moving {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// The side of one printed dot: about 2, in whole pixels of the screen.
fn cell(ui: &Ui) -> f32 {
    let ppp = ui.ctx().pixels_per_point();
    (2.0 * ppp).round().max(1.0) / ppp
}

/// The mark at the whole multiple of its pixels nearest `size`.
pub fn mark(ui: &mut Ui, texture: &TextureHandle, size: f32) {
    let (ppp, art) = (ui.ctx().pixels_per_point(), texture.size()[0] as f32);
    let k = (size * ppp / art).round().max(1.0);
    ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(k * art / ppp)));
}

// --- The page -------------------------------------------------------------------------------------------------------

/// The picture, drawn again only when its size or what it shows has changed.
pub struct Picture {
    texture: TextureHandle,
    drawn: (usize, usize, Option<View>),
    /// How fast the sun goes up, in its radiuses a second.
    speed: f32,
}

impl Picture {
    pub fn new(ctx: &egui::Context) -> Picture {
        let texture = ctx.load_texture("scene", ColorImage::filled([1, 1], NIGHT), TextureOptions::NEAREST);
        Picture { texture, drawn: (0, 0, None), speed: 0.0 }
    }

    /// The sun goes to its new height on a spring without bounce, from where it is and as fast as it goes now. Another
    /// place's sun stands there at once, as does every sun where Windows is set to show no motion.
    fn sun(&mut self, ui: &Ui, view: View) -> View {
        /// How stiff the spring is: it is there after about half a second.
        const STIFF: f32 = 12.0;
        let last = self.drawn.2.filter(|last| moves(ui) && (last.across, last.shore) == (view.across, view.shore));
        let away = last.map_or(0.0, |last| last.up - view.up);
        let dt = ui.input(|i| i.stable_dt).min(0.04);
        let (push, fade) = (self.speed + STIFF * away, (-STIFF * dt).exp());
        let left = (away + push * dt) * fade;
        if away == 0.0 || left.abs() < 0.01 {
            self.speed = 0.0;
            return view;
        }
        self.speed = (self.speed - STIFF * push * dt) * fade;
        ui.ctx().request_repaint();
        View { up: view.up + left, ..view }
    }

    fn shape(&mut self, ui: &Ui, rect: Rect, view: View) -> Shape {
        let view = self.sun(ui, view);
        let cell = cell(ui);
        let (w, h) = ((rect.width() / cell).ceil() as usize, (rect.height() / cell).ceil() as usize);
        if self.drawn != (w, h, Some(view)) {
            let dots = scene::draw(w, h, &view).into_iter().map(solid).collect();
            self.texture.set(ColorImage::new([w, h], dots), TextureOptions::NEAREST);
            self.drawn = (w, h, Some(view));
        }
        let place = Rect::from_min_size(rect.min, vec2(w as f32, h as f32) * cell);
        Shape::image(self.texture.id(), place, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE)
    }
}

/// The picture over the whole width with the title of the page, a line under it, and `add` just over the waterline.
pub fn hero(
    ui: &mut Ui,
    picture: &mut Picture,
    view: View,
    tall: bool,
    (title, lede): (&str, &str),
    add: impl FnOnce(&mut Ui),
) {
    let clip = ui.clip_rect();
    let top = ui.cursor().top();
    let slot = ui.painter().add(Shape::Noop);
    ui.add_space(if tall { 64.0 } else { 32.0 });
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.set_max_width((width * TITLE_PART).min(MEASURE));
        display(ui, title, if tall { &[88.0, 72.0, 60.0, 48.0] } else { &[56.0, 44.0] }, 2, tall);
    });
    if !lede.is_empty() {
        ui.add_space(4.0);
        ui.scope(|ui| {
            ui.set_max_width((width * LEDE_PART).min(LEDE));
            ui.label(prose(lede).color(CREAM));
        });
    }
    ui.add_space(if tall { 12.0 } else { 8.0 });
    ui.horizontal_wrapped(add);
    let words = ui.min_rect().bottom() - top;
    let rect = Rect::from_min_max(pos2(clip.left(), top), pos2(clip.right(), (top + words / 0.7).round()));
    ui.add_space(rect.bottom() - ui.cursor().top() + 24.0);
    let shape = picture.shape(ui, rect, view);
    ui.painter().set(slot, shape);
}

/// A part of a page: its title in a column of its own where there is room, and over it where there is not.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let part = |ui: &mut Ui| {
        ui.set_max_width(ui.available_width().min(MEASURE));
        add(ui);
    };
    let head = |ui: &mut Ui| {
        if !title.is_empty() {
            display(ui, title, &[26.0], 3, false);
        }
    };
    if ui.available_width() >= ASIDE + 500.0 {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_width(ASIDE);
                ui.add_space(8.0);
                ui.set_max_width(ASIDE - 24.0);
                head(ui);
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                part(ui);
            });
        });
    } else {
        head(ui);
        ui.scope(part);
    }
    ui.add_space(40.0);
}

/// Between the two edges that everything stands on.
pub fn shell(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let mut rect = ui.max_rect();
    let gutter = if rect.width() < 720.0 { 24.0 } else { 40.0 };
    let width = SHELL.min(rect.width() - 2.0 * gutter);
    rect.min.x += (rect.width() - width) / 2.0;
    rect.max.x = rect.min.x + width;
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add);
}

/// The page under the bar, scrolled by the whole window.
pub fn column(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
        for (key, pages) in [(egui::Key::PageDown, -0.8), (egui::Key::PageUp, 0.8)] {
            if ui.input(|i| i.key_pressed(key)) {
                ui.scroll_with_delta(vec2(0.0, pages * ui.clip_rect().height()));
            }
        }
        shell(ui, add);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_reader_hears_more_than_is_drawn() {
        let ctx = egui::Context::default();
        install(&ctx);
        ctx.enable_accesskit();
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            of(quiet(ui, true, "Open"), "Monday");
            announce(&ui.label("Done."));
        });
        let nodes = out.platform_output.accesskit_update.clone().unwrap().nodes;
        assert!(nodes.iter().any(|(_, n)| n.label() == Some("Open: Monday")));
        assert!(nodes.iter().any(|(_, n)| n.live() == Some(egui::accesskit::Live::Polite)));
        out.drop_without_applying_deltas();
    }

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
