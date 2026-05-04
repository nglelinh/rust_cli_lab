// Settings Panel UI Demo
// Features: Toggles, dropdowns, save config
// Teaches: Form design, state grouping, persistence

use gpui::*;

struct SettingsPanelState {
    dark_mode: bool,
    language: String,
    auto_save: bool,
    saved: bool,
}

impl SettingsPanelState {
    fn new() -> Self {
        Self {
            dark_mode: false,
            language: "English".to_string(),
            auto_save: true,
            saved: false,
        }
    }
}

fn settings_panel_app(cx: &mut WindowContext) {
    let state = cx.state(|| SettingsPanelState::new());
    cx.column(|cx| {
        cx.text("Settings Panel").heading();
        cx.checkbox(&mut state.dark_mode, "Dark mode");
        cx.checkbox(&mut state.auto_save, "Auto-save");
        cx.text("Language:");
        let langs = ["English", "Vietnamese", "French", "Japanese"];
        for lang in langs.iter() {
            if cx.button(lang).selected(&state.language == lang).clicked() {
                state.language = lang.to_string();
            }
        }
        if cx.button("Save").clicked() {
            state.saved = true;
        }
        if state.saved {
            cx.text("Settings saved!").color("green");
        }
    });
}

pub fn run_settings_panel_demo() {
    App::new().run(settings_panel_app);
}
