// Clipboard History Manager Demo
// Features: Stores last N copied texts, click to copy again, keyboard shortcuts
// Teaches: OS clipboard integration, list rendering, keyboard shortcuts

use gpui::*;
use std::sync::Arc;
use std::collections::VecDeque;

const HISTORY_SIZE: usize = 20;

struct ClipboardHistoryState {
    history: VecDeque<String>,
    selected: Option<usize>,
}

impl ClipboardHistoryState {
    fn new() -> Self {
        Self {
            history: VecDeque::new(),
            selected: None,
        }
    }
    fn add(&mut self, text: String) {
        if self.history.front().map_or(false, |t| t == &text) {
            return;
        }
        self.history.push_front(text);
        if self.history.len() > HISTORY_SIZE {
            self.history.pop_back();
        }
    }
}

fn clipboard_history_app(cx: &mut WindowContext) {
    let state = cx.state(|| ClipboardHistoryState::new());
    let clipboard = cx.clipboard();
    let state_handle = state.handle();
    // Poll clipboard every 1s
    cx.spawn(async move {
        let mut last = String::new();
        loop {
            gpui::timeout(std::time::Duration::from_secs(1)).await;
            if let Ok(text) = clipboard.get_text() {
                if !text.is_empty() && text != last {
                    state_handle.mutate(|s| s.add(text.clone()));
                    last = text;
                }
            }
        }
    });
    cx.column(|cx| {
        cx.text("Clipboard History Manager").heading();
        cx.text("Last copied texts:");
        for (i, item) in state.history.iter().enumerate() {
            let selected = state.selected == Some(i);
            if cx.button(item).selected(selected).clicked() {
                clipboard.set_text(item.clone()).ok();
                state.selected = Some(i);
            }
        }
        cx.text("Tip: Click to copy, history auto-updates");
    });
}

pub fn run_clipboard_history_demo() {
    App::new().run(clipboard_history_app);
}
