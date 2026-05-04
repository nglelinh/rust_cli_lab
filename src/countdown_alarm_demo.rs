// Countdown / Alarm App Demo
// Features: Set time, countdown, alert when done
// Teaches: Time-based updates, event loop, state transitions

use gpui::*;
use std::time::{Duration, Instant};

struct CountdownState {
    minutes: u32,
    seconds: u32,
    running: bool,
    end_time: Option<Instant>,
    remaining: u32,
    alerted: bool,
}

impl CountdownState {
    fn new() -> Self {
        Self {
            minutes: 0,
            seconds: 10,
            running: false,
            end_time: None,
            remaining: 10,
            alerted: false,
        }
    }
    fn total_seconds(&self) -> u32 {
        self.minutes * 60 + self.seconds
    }
}

fn countdown_alarm_app(cx: &mut WindowContext) {
    let state = cx.state(|| CountdownState::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        loop {
            gpui::timeout(Duration::from_millis(200)).await;
            state_handle.mutate(|s| {
                if s.running {
                    if let Some(end) = s.end_time {
                        let now = Instant::now();
                        if now >= end {
                            s.running = false;
                            s.remaining = 0;
                            if !s.alerted {
                                s.alerted = true;
                            }
                        } else {
                            s.remaining = (end - now).as_secs() as u32;
                        }
                    }
                }
            });
        }
    });
    cx.column(|cx| {
        cx.text("Countdown / Alarm App").heading();
        cx.row(|cx| {
            cx.text("Minutes:");
            cx.slider(&mut state.minutes, 0..=59);
            cx.text("Seconds:");
            cx.slider(&mut state.seconds, 0..=59);
        });
        if !state.running && cx.button("Start").clicked() {
            let secs = state.total_seconds();
            if secs > 0 {
                state.running = true;
                state.end_time = Some(Instant::now() + Duration::from_secs(secs as u64));
                state.remaining = secs;
                state.alerted = false;
            }
        }
        if state.running && cx.button("Pause").clicked() {
            state.running = false;
            if let Some(end) = state.end_time {
                let now = Instant::now();
                state.remaining = (end - now).as_secs() as u32;
            }
        }
        if !state.running && state.remaining > 0 && cx.button("Reset").clicked() {
            state.remaining = state.total_seconds();
            state.end_time = None;
            state.alerted = false;
        }
        let mins = state.remaining / 60;
        let secs = state.remaining % 60;
        cx.text(format!("Time left: {:02}:{:02}", mins, secs));
        if state.alerted {
            cx.text("⏰ Time's up!").color("red");
        }
    });
}

pub fn run_countdown_alarm_demo() {
    App::new().run(countdown_alarm_app);
}
