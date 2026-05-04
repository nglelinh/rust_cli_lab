// Hotkey Launcher Demo (Spotlight-like)
// Features: Press hotkey to open input, type to filter, select to launch
// Teaches: Global shortcuts, fast filtering, focus management

use gpui::*;

const COMMANDS: &[&str] = &[
    "Open File",
    "New Window",
    "Settings",
    "Clipboard History",
    "Color Picker",
    "Password Generator",
    "Notes List",
    "System Monitor",
    "Music Player",
];

struct HotkeyLauncherState {
    open: bool,
    input: String,
    filtered: Vec<String>,
    selected: usize,
}

impl HotkeyLauncherState {
    fn new() -> Self {
        Self {
            open: false,
            input: String::new(),
            filtered: COMMANDS.iter().map(|s| s.to_string()).collect(),
            selected: 0,
        }
    }
    fn filter(&mut self) {
        let q = self.input.to_lowercase();
        self.filtered = COMMANDS
            .iter()
            .filter(|c| c.to_lowercase().contains(&q))
            .map(|s| s.to_string())
            .collect();
        self.selected = 0;
    }
}

fn hotkey_launcher_app(cx: &mut WindowContext) {
    let state = cx.state(|| HotkeyLauncherState::new());
    let state_handle = state.handle();
    // Register global shortcut (Ctrl+Space)
    cx.on_key_down(|cx, event| {
        if event.modifiers.ctrl && event.key == Key::Space {
            state.open = true;
            cx.focus();
        }
        if state.open {
            match event.key {
                Key::Escape => state.open = false,
                Key::ArrowDown => {
                    if state.selected + 1 < state.filtered.len() {
                        state.selected += 1;
                    }
                }
                Key::ArrowUp => {
                    if state.selected > 0 {
                        state.selected -= 1;
                    }
                }
                Key::Enter => {
                    if let Some(cmd) = state.filtered.get(state.selected) {
                        cx.alert(&format!("Launched: {}", cmd));
                        state.open = false;
                    }
                }
                _ => {}
            }
        }
    });
    cx.column(|cx| {
        cx.text("Hotkey Launcher (Ctrl+Space)").heading();
        if state.open {
            cx.text_input("Type to filter", &mut state.input);
            state.filter();
            for (i, cmd) in state.filtered.iter().enumerate() {
                let selected = i == state.selected;
                if cx.button(cmd).selected(selected).clicked() {
                    cx.alert(&format!("Launched: {}", cmd));
                    state.open = false;
                }
            }
        } else {
            cx.text("Press Ctrl+Space to open launcher");
        }
    });
}

pub fn run_hotkey_launcher_demo() {
    App::new().run(hotkey_launcher_app);
}
