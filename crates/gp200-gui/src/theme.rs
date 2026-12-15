use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};
use gp200_domain::ThemePreference;

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_ink: Color32,
    pub selected: Color32,
    pub rule: Color32,
    pub track: Color32,
    pub on: Color32,
    pub warning: Color32,
}
impl Palette {
    pub fn for_context(ctx: &egui::Context) -> Self {
        if ctx.global_style().visuals.dark_mode {
            Self {
                canvas: Color32::from_rgb(0x14, 0x17, 0x1c),
                surface: Color32::from_rgb(0x1b, 0x1f, 0x26),
                raised: Color32::from_rgb(0x22, 0x27, 0x30),
                ink: Color32::from_rgb(0xe8, 0xeb, 0xf0),
                muted: Color32::from_rgb(0x8b, 0x94, 0xa3),
                accent: Color32::from_rgb(0xf0, 0xa2, 0x3a),
                accent_ink: Color32::from_rgb(0x1a, 0x12, 0x04),
                selected: Color32::from_rgb(0x2a, 0x31, 0x40),
                rule: Color32::from_rgb(0x2d, 0x33, 0x3d),
                track: Color32::from_rgb(0x34, 0x3b, 0x47),
                on: Color32::from_rgb(0x3d, 0xdc, 0x97),
                warning: Color32::from_rgb(0xf0, 0xb2, 0x4a),
            }
        } else {
            Self {
                canvas: Color32::from_rgb(0xf2, 0xf3, 0xf5),
                surface: Color32::WHITE,
                raised: Color32::WHITE,
                ink: Color32::from_rgb(0x1c, 0x21, 0x28),
                muted: Color32::from_rgb(0x6a, 0x73, 0x81),
                accent: Color32::from_rgb(0xc9, 0x6a, 0x06),
                accent_ink: Color32::WHITE,
                selected: Color32::from_rgb(0xfd, 0xf0, 0xe0),
                rule: Color32::from_rgb(0xe0, 0xe3, 0xe8),
                track: Color32::from_rgb(0xdf, 0xe3, 0xe9),
                on: Color32::from_rgb(0x14, 0xa0, 0x64),
                warning: Color32::from_rgb(0xa6, 0x5f, 0x00),
            }
        }
    }
    /// Module identity colour used for chain blocks and knob arcs.
    pub fn module(module: &str) -> Color32 {
        let (r, g, b) = match module {
            "PRE" => (0xe0, 0xb8, 0x4a),
            "WAH" => (0xb5, 0x7e, 0xdc),
            "DST" => (0xe0, 0x64, 0x4a),
            "AMP" => (0xf0, 0xa2, 0x3a),
            "NR" => (0x6b, 0xb6, 0xa8),
            "CAB" => (0x8f, 0xa0, 0xb8),
            "EQ" => (0x5a, 0xa6, 0xe0),
            "MOD" => (0xd8, 0x6a, 0xa8),
            "DLY" => (0x6a, 0xc0, 0xd8),
            "RVB" => (0x7c, 0x8c, 0xe0),
            _ => (0x9a, 0xa6, 0xb4),
        };
        Color32::from_rgb(r, g, b)
    }
}
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Cantarell".into(),
        FontData::from_static(include_bytes!(
            "../../../assets/ui/fonts/Cantarell-Regular.otf"
        ))
        .into(),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "Cantarell".into());
    }
    ctx.set_fonts(fonts);
}
pub fn apply(ctx: &egui::Context, preference: ThemePreference, scale: f32) {
    let dark = match preference {
        ThemePreference::Dark => true,
        ThemePreference::Light => false,
        ThemePreference::System => ctx
            .system_theme()
            .is_none_or(|theme| theme == egui::Theme::Dark),
    };
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.set_zoom_factor(scale);
    let mut style = (*ctx.global_style()).clone();
    let palette = Palette::for_context(ctx);
    style.visuals.panel_fill = palette.canvas;
    style.visuals.window_fill = palette.surface;
    style.visuals.extreme_bg_color = palette.surface;
    style.visuals.faint_bg_color = palette.raised;
    style.visuals.override_text_color = Some(palette.ink);
    style.visuals.selection.bg_fill = palette.selected;
    style.visuals.selection.stroke = egui::Stroke::new(1.0, palette.accent);
    style.visuals.widgets.inactive.bg_fill = palette.surface;
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.rule);
    style.visuals.widgets.hovered.bg_fill = palette.raised;
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, palette.accent);
    style.visuals.widgets.active.bg_fill = palette.selected;
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.accent);
    style.visuals.hyperlink_color = palette.accent;
    for widget in [
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(8);
    }
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, palette.rule);
    style.visuals.window_corner_radius = egui::CornerRadius::same(16);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(12);
    style.visuals.window_stroke = egui::Stroke::new(1.0, palette.rule);
    style.visuals.window_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 40 }),
    };
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = 30.0;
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
        .insert(TextStyle::Heading, FontId::proportional(26.0));
    ctx.set_global_style(style);
}

/// Pulse-tile logo, drawn natively so it matches `packaging/gp200-studio.svg`.
pub fn logo(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let palette = Palette::for_context(ui.ctx());
    let painter = ui.painter();
    let scale = size / 64.0;
    let origin = rect.min;
    let map = |x: f32, y: f32| origin + egui::vec2(x * scale, y * scale);
    painter.rect_filled(
        egui::Rect::from_min_max(map(3.0, 3.0), map(61.0, 61.0)),
        egui::CornerRadius::same((15.0 * scale).round() as u8),
        palette.accent,
    );
    let points: Vec<_> = [
        (11.0, 35.0),
        (20.0, 35.0),
        (25.0, 20.0),
        (33.0, 48.0),
        (39.0, 27.0),
        (43.0, 35.0),
        (53.0, 35.0),
    ]
    .iter()
    .map(|(x, y)| map(*x, *y))
    .collect();
    let ink = Color32::from_rgb(0x1a, 0x12, 0x04);
    painter.add(egui::Shape::line(
        points.clone(),
        egui::Stroke::new(5.0 * scale, ink),
    ));
    for point in [points[0], points[points.len() - 1]] {
        painter.circle_filled(point, 2.5 * scale, ink);
    }
    response
}

/// Display-only arc knob: a 270 degree track with a value arc and caption.
pub fn arc_knob(ui: &mut egui::Ui, fraction: f32, color: Color32, value: &str, label: &str) {
    let palette = Palette::for_context(ui.ctx());
    let width = 76.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 84.0), egui::Sense::hover());
    let center = egui::pos2(rect.center().x, rect.min.y + 28.0);
    let radius = 22.0;
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    let arc = |from: f32, to: f32| -> Vec<egui::Pos2> {
        let steps = 40;
        (0..=steps)
            .map(|index| {
                let angle =
                    start + from * sweep + (to - from) * sweep * index as f32 / steps as f32;
                center + egui::vec2(angle.cos(), angle.sin()) * radius
            })
            .collect()
    };
    let painter = ui.painter();
    painter.add(egui::Shape::line(
        arc(0.0, 1.0),
        egui::Stroke::new(4.0, palette.track),
    ));
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        painter.add(egui::Shape::line(
            arc(0.0, fraction),
            egui::Stroke::new(4.0, color),
        ));
    }
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        value,
        FontId::proportional(11.0),
        palette.ink,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.min.y + 66.0),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        palette.muted,
    );
    response.on_hover_text(format!("{label}: {value}"));
}

/// Rounded card used for grouped content on every screen.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let palette = Palette::for_context(ui.ctx());
    egui::Frame::new()
        .fill(palette.surface)
        .stroke(egui::Stroke::new(1.0, palette.rule))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Small rounded status chip.
pub fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    let palette = Palette::for_context(ui.ctx());
    egui::Frame::new()
        .fill(palette.raised)
        .stroke(egui::Stroke::new(1.0, palette.rule))
        .corner_radius(egui::CornerRadius::same(99))
        .inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().color(color));
        });
}

/// Segmented tab strip: a rounded track holding the tab buttons.
pub fn segmented<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let palette = Palette::for_context(ui.ctx());
    egui::Frame::new()
        .fill(palette.track)
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.horizontal_wrapped(add).inner
        })
        .inner
}

/// Page title with an optional muted one-line description.
pub fn page_intro(ui: &mut egui::Ui, subtitle: &str) {
    let palette = Palette::for_context(ui.ctx());
    if !subtitle.is_empty() {
        ui.label(egui::RichText::new(subtitle).color(palette.muted));
    }
    ui.add_space(10.0);
}
