// GPUI Multiplayer Cursor / Presence Demo
// Features: Fake multiple users, moving cursors, names + colors
// Teaches: Real-time sync, multiple user state, overlays

use gpui::*;
use rand::Rng;
use std::collections::HashMap;
use std::time::Duration;

const COLORS: &[&str] = &["red", "blue", "green", "orange", "purple", "teal"];
const NAMES: &[&str] = &["Alice", "Bob", "Carol", "Dave", "Eve", "Mallory"];

struct UserCursor {
    name: String,
    color: String,
    x: f32,
    y: f32,
}

struct PresenceState {
    users: HashMap<String, UserCursor>,
}

impl PresenceState {
    fn new() -> Self {
        let mut users = HashMap::new();
        for (i, &name) in NAMES.iter().enumerate() {
            users.insert(
                name.to_string(),
                UserCursor {
                    name: name.to_string(),
                    color: COLORS[i % COLORS.len()].to_string(),
                    x: 50.0 + (i as f32) * 40.0,
                    y: 100.0 + (i as f32) * 30.0,
                },
            );
        }
        Self { users }
    }
}

fn multiplayer_cursor_app(cx: &mut WindowContext) {
    let state = cx.state(|| PresenceState::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        let mut rng = rand::thread_rng();
        loop {
            gpui::timeout(Duration::from_millis(300)).await;
            state_handle.mutate(|s| {
                for user in s.users.values_mut() {
                    user.x += rng.gen_range(-8.0..8.0);
                    user.y += rng.gen_range(-6.0..6.0);
                    user.x = user.x.clamp(0.0, 400.0);
                    user.y = user.y.clamp(0.0, 300.0);
                }
            });
        }
    });
    cx.column(|cx| {
        cx.text("Multiplayer Cursor / Presence Demo").heading();
        cx.text("(Fake users, moving cursors, names + colors)");
        cx.overlay(|cx| {
            for user in state.users.values() {
                cx.absolute(user.x, user.y, |cx| {
                    cx.row(|cx| {
                        cx.boxed(|cx| {
                            cx.text("⬤").color(&user.color);
                        });
                        cx.text(&user.name).color(&user.color);
                    });
                });
            }
        });
        cx.boxed(|cx| {
            cx.text("(Imagine a shared document here)");
            cx.size(420.0, 320.0);
        });
    });
}

pub fn run_multiplayer_cursor_demo() {
    App::new().run(multiplayer_cursor_app);
}
