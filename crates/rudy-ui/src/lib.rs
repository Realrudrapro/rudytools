//! Reusable egui theme and layout primitives for RudyTools.

use egui::{
    Color32, Context, CornerRadius, Stroke, ThemePreference as EguiThemePreference, Visuals,
};

/// Appearance mode selected by the desktop shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Neutral light surfaces.
    Light,
    /// Neutral dark surfaces.
    Dark,
}

/// Configurable, neutral design tokens shared by RudyTools views.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Main window background.
    pub background: Color32,
    /// Raised panel and card background.
    pub surface: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub muted_text: Color32,
    /// Configurable interactive accent.
    pub accent: Color32,
}

impl Palette {
    /// Returns neutral tokens for the requested theme and accent.
    pub fn new(theme: Theme, accent: Color32) -> Self {
        match theme {
            Theme::Light => Self {
                background: Color32::from_rgb(246, 245, 242),
                surface: Color32::from_rgb(255, 255, 253),
                text: Color32::from_rgb(36, 36, 34),
                muted_text: Color32::from_rgb(111, 110, 105),
                accent,
            },
            Theme::Dark => Self {
                background: Color32::from_rgb(30, 30, 28),
                surface: Color32::from_rgb(40, 40, 37),
                text: Color32::from_rgb(235, 234, 229),
                muted_text: Color32::from_rgb(167, 165, 157),
                accent,
            },
        }
    }
}

/// Applies the RudyTools base visual style to an egui context.
pub fn apply_theme(context: &Context, theme: Theme) {
    apply_theme_with_accent(context, theme, Color32::from_rgb(156, 112, 62));
}

/// Applies the RudyTools base visual style with a user-configurable accent color.
pub fn apply_theme_with_accent(context: &Context, theme: Theme, accent: Color32) {
    let palette = Palette::new(theme, accent);
    let mut visuals = match theme {
        Theme::Light => Visuals::light(),
        Theme::Dark => Visuals::dark(),
    };
    visuals.override_text_color = Some(palette.text);
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.surface;
    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.text);
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.hovered.bg_fill = palette.accent.gamma_multiply(0.16);
    visuals.widgets.active.bg_fill = palette.accent;
    visuals.widgets.open.bg_fill = palette.surface;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.38);
    visuals.widgets.inactive.bg_stroke =
        Stroke::new(1.0_f32, palette.muted_text.gamma_multiply(0.35));
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.window_corner_radius = CornerRadius::same(8);
    context.set_visuals(visuals);
}

/// Applies the user's font family, text size, and interface density.
pub fn apply_typography(context: &Context, family: egui::FontFamily, font_size: u8, compact: bool) {
    let mut style = egui::Style::default();
    let scale = f32::from(font_size.clamp(12, 24)) / 14.0;
    for font in style.text_styles.values_mut() {
        font.family = family.clone();
        font.size = (font.size * scale).clamp(12.0, 40.0);
    }
    style.spacing.item_spacing = if compact {
        egui::vec2(6.0, 5.0)
    } else {
        egui::vec2(10.0, 8.0)
    };
    style.spacing.button_padding = if compact {
        egui::vec2(8.0, 4.0)
    } else {
        egui::vec2(12.0, 7.0)
    };
    style.spacing.interact_size.y = if compact { 26.0 } else { 32.0 };
    context.set_style(style);
}

/// Sets the egui theme preference while retaining RudyTools' custom palette.
pub fn set_theme_preference(context: &Context, preference: EguiThemePreference, accent: Color32) {
    context.set_theme(preference);
    let theme = match preference {
        EguiThemePreference::Light => Theme::Light,
        EguiThemePreference::Dark => Theme::Dark,
        EguiThemePreference::System => match context.system_theme() {
            Some(egui::Theme::Light) => Theme::Light,
            Some(egui::Theme::Dark) => Theme::Dark,
            None if context.style().visuals.dark_mode => Theme::Dark,
            None => Theme::Light,
        },
    };
    apply_theme_with_accent(context, theme, accent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typography_applies_font_family_and_density() {
        let context = Context::default();
        apply_typography(&context, egui::FontFamily::Monospace, 20, true);
        let style = context.style();
        assert!(style
            .text_styles
            .values()
            .all(|font| font.family == egui::FontFamily::Monospace));
        assert_eq!(style.spacing.button_padding, egui::vec2(8.0, 4.0));
    }
}
