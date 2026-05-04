// GPUI Command Palette Demo
// Features: Cmd+K to open, type to filter, arrow keys to navigate, enter to execute
// Teaches: Keyboard event handling, fuzzy search, list rendering, real-time state

use gpui::*;

struct Command {
    name: &'static str,
    action: fn(),
}

static COMMANDS: &[Command] = &[
    Command { name: "Open File", action: || println!("Open File executed") },
    Command { name: "Save File", action: || println!("Save File executed") },
    Command { name: "Close File", action: || println!("Close File executed") },
    Command { name: "Run Build", action: || println!("Run Build executed") },
    Command { name: "Show Command Palette", action: || println!("Palette opened") },
];

struct PaletteState {
    open: bool,
    input: String,
    filtered: Vec<usize>,
    selected: usize,
    last_executed: Option<String>,
}

impl PaletteState {
    fn new() -> Self {
        Self {
            open: false,
            input: String::new(),
            filtered: (0..COMMANDS.len()).collect(),
            selected: 0,
            last_executed: None,
        }
    }

    fn filter(&mut self) {
        let q = self.input.to_lowercase();
        self.filtered = COMMANDS.iter().enumerate()
            .filter(|(_, c)| c.name.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        if self.selected >= self.filtered.len() {
            self.selected = 0;
        }
    }
}

fn command_palette_app(cx: &mut WindowContext) {
    let state = cx.state(|| PaletteState::new());
    cx.on_key(|cx, event| {
        if event.modifiers.command && event.key == Key::Character("k".into()) && event.kind == KeyEventKind::Press {
            state.open = true;
            state.input.clear();
            state.filter();
            state.selected = 0;
            cx.request_repaint();
        }
        if state.open {
            match event.key {
                Key::Escape => { state.open = false; },
                Key::ArrowDown => {
                    if state.selected + 1 < state.filtered.len() {
                        state.selected += 1;
                    }
                },
                Key::ArrowUp => {
                    if state.selected > 0 {
                        state.selected -= 1;
                    }
                },
                Key::Enter => {
                    if let Some(&idx) = state.filtered.get(state.selected) {
                        let cmd = &COMMANDS[idx];
                        (cmd.action)();
                        state.last_executed = Some(cmd.name.to_string());
                        state.open = false;
                    }
                },
                Key::Character(ref c) if !event.modifiers.command && event.kind == KeyEventKind::Press => {
                    state.input.push_str(&c.to_string());
                    state.filter();
                },
                Key::Backspace => {
                    state.input.pop();
                    state.filter();
                },
                _ => {}
            }
            cx.request_repaint();
        }
    });
    cx.column(|cx| {
        cx.text("Command Palette Demo").heading();
        if let Some(ref last) = state.last_executed {
            cx.text(format!("Last executed: {}", last));
        }
        if state.open {
            cx.overlay(|cx| {
                cx.column(|cx| {
                    cx.text_input("Type a command...", &mut state.input);
                    cx.column(|cx| {
                        for (i, &idx) in state.filtered.iter().enumerate() {
                            let cmd = &COMMANDS[idx];
                            let mut row = cx.row(|cx| {
                                if i == state.selected {
                                    cx.text(cmd.name).highlighted();
                                } else {
                                    cx.text(cmd.name);
                                }
                            });
                        }
                    });
                });
            });
        }
    });
}

pub fn run_command_palette_demo() {
    App::new().run(command_palette_app);
}
