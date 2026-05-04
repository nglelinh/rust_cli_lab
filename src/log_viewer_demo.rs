// Log Viewer Demo
// Features: Append logs in real time, scroll, filter
// Teaches: Streaming data UI, performance (large lists)

use gpui::*;
use std::time::Duration;

struct LogViewerState {
    logs: Vec<String>,
    filter: String,
    counter: usize,
}

impl LogViewerState {
    fn new() -> Self {
        Self {
            logs: vec![],
            filter: String::new(),
            counter: 0,
        }
    }
}

fn log_viewer_app(cx: &mut WindowContext) {
    let state = cx.state(|| LogViewerState::new());
    let state_handle = state.handle();
    // Simulate streaming logs
    cx.spawn(async move {
        loop {
            gpui::timeout(Duration::from_millis(500)).await;
            state_handle.mutate(|s| {
                s.counter += 1;
                s.logs.push(format!("Log entry {} at {}", s.counter, chrono::Local::now().format("%H:%M:%S")));
                if s.logs.len() > 500 {
                    s.logs.remove(0);
                }
            });
        }
    });
    cx.column(|cx| {
        cx.text("Log Viewer").heading();
        cx.text_input("Filter", &mut state.filter);
        let filter = state.filter.to_lowercase();
        let logs: Vec<_> = state.logs.iter().filter(|l| l.to_lowercase().contains(&filter)).collect();
        cx.boxed(|cx| {
            cx.size(400.0, 200.0);
            for log in logs.iter().rev().take(50) {
                cx.text(log);
            }
        });
    });
}

pub fn run_log_viewer_demo() {
    App::new().run(log_viewer_app);
}
