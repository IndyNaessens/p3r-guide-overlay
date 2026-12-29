use hudhook::imgui::{Context, FontSource, StyleColor, Ui};

pub(super) const ACCENT: [f32; 4] = [0.26, 0.94, 1.0, 1.0];
pub(super) const MUTED: [f32; 4] = [0.72, 0.84, 0.97, 1.0];
pub(super) const PADDING: f32 = 14.0;
pub(super) const GAP: f32 = 10.0;

pub(super) fn apply(ctx: &mut Context) {
    let regular = include_bytes!("../../../../data/Lato-Regular.ttf");
    let bold = include_bytes!("../../../../data/Lato-Bold.ttf");
    for data in [regular.as_slice(), bold.as_slice()] {
        ctx.fonts().add_font(&[FontSource::TtfData {
            data,
            size_pixels: 20.0,
            config: None,
        }]);
    }

    let style = ctx.style_mut();
    style.window_padding = [PADDING, 12.0];
    style.frame_padding = [0.0, 6.0];
    style.item_spacing = [GAP, 3.0];

    style[StyleColor::WindowBg] = [0.01, 0.05, 0.16, 0.93];
    style[StyleColor::MenuBarBg] = [0.02, 0.24, 0.64, 1.0];
    style[StyleColor::Border] = [0.1, 0.6, 1.0, 0.7];
    style[StyleColor::ScrollbarGrab] = ACCENT;
}

pub(super) fn bold_text(ui: &Ui, text: &str) {
    // Font IDs belong to the current ImGui context. Bold is loaded last.
    let fonts = ui.fonts().fonts();
    let _bold = fonts.last().map(|&id| ui.push_font(id));
    ui.text_wrapped(text);
}
