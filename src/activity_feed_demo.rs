// GPUI Realtime Activity Feed Demo
// Features: Async updates, random events, incremental UI updates
// Teaches: Streams, channels, async, real-time UI

use gpui::*;
use rand::Rng;
use std::time::Duration;

struct FeedState {
    events: Vec<String>,
}

impl FeedState {
    fn new() -> Self {
        Self { events: vec!["Feed started.".to_string()] }
    }
}

fn activity_feed_app(cx: &mut WindowContext) {
    let state = cx.state(|| FeedState::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        let mut i = 1;
        let mut rng = rand::thread_rng();
        loop {
            gpui::timeout(Duration::from_secs(1)).await;
            let event = match rng.gen_range(0..4) {
                0 => format!("User{} joined", rng.gen_range(1..10)),
                1 => format!("User{} left", rng.gen_range(1..10)),
                2 => format!("User{} sent a message", rng.gen_range(1..10)),
                _ => format!("System event {}", i),
            };
            state_handle.mutate(|s| s.events.push(event));
            i += 1;
        }
    });
    cx.column(|cx| {
        cx.text("Realtime Activity Feed Demo").heading();
        cx.column(|cx| {
            for event in &state.events {
                cx.text(event);
            }
        });
    });
}

pub fn run_activity_feed_demo() {
    App::new().run(activity_feed_app);
}
