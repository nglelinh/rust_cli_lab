// GPUI Pomodoro App Demo
// Features: 25:00 countdown, start/pause/reset, auto switch, configurable durations, progress bar
// Teaches: Time-based state, event loop, state modeling, efficient re-rendering

use gpui::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Work,
    Break,
}

struct PomodoroState {
    phase: Phase,
    work_duration: u64,   // seconds
    break_duration: u64,  // seconds
    remaining: u64,       // seconds
    running: bool,
    last_tick: Instant,
}

impl PomodoroState {
    fn new() -> Self {
        let work = 25 * 60;
        let brk = 5 * 60;
        Self {
            phase: Phase::Work,
            work_duration: work,
            break_duration: brk,
            remaining: work,
            running: false,
            last_tick: Instant::now(),
        }
    }

    fn start(&mut self) {
        self.running = true;
        self.last_tick = Instant::now();
    }

    fn pause(&mut self) {
        self.running = false;
    }

    fn reset(&mut self) {
        self.running = false;
        self.remaining = match self.phase {
            Phase::Work => self.work_duration,
            Phase::Break => self.break_duration,
        };
    }

    fn tick(&mut self) {
        if self.running && self.remaining > 0 {
            let now = Instant::now();
            let elapsed = now.duration_since(self.last_tick).as_secs();
            if elapsed > 0 {
                self.last_tick = now;
                if self.remaining > elapsed {
                    self.remaining -= elapsed;
                } else {
                    self.remaining = 0;
                }
            }
        }
    }

    fn switch_phase(&mut self) {
        self.phase = match self.phase {
            Phase::Work => Phase::Break,
            Phase::Break => Phase::Work,
        };
        self.reset();
    }

    fn set_work_duration(&mut self, min: u64) {
        self.work_duration = min * 60;
        if self.phase == Phase::Work {
            self.reset();
        }
    }

    fn set_break_duration(&mut self, min: u64) {
        self.break_duration = min * 60;
        if self.phase == Phase::Break {
            self.reset();
        }
    }
}

fn format_time(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn pomodoro_app(cx: &mut WindowContext) {
    let state = cx.state(|| PomodoroState::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        loop {
            gpui::timeout(Duration::from_secs(1)).await;
            state_handle.mutate(|s| {
                s.tick();
                if s.running && s.remaining == 0 {
                    s.switch_phase();
                    s.start();
                }
            });
        }
    });
    cx.column(|cx| {
        cx.text("Pomodoro App Demo").heading();
        cx.text(match state.phase {
            Phase::Work => "Work Phase",
            Phase::Break => "Break Phase",
        });
        cx.text(format_time(state.remaining)).size(48.0);
        let progress = match state.phase {
            Phase::Work => 1.0 - (state.remaining as f32 / state.work_duration as f32),
            Phase::Break => 1.0 - (state.remaining as f32 / state.break_duration as f32),
        };
        cx.progress_bar(progress);
        cx.row(|cx| {
            if !state.running {
                if cx.button("Start").clicked() {
                    state.start();
                }
            } else {
                if cx.button("Pause").clicked() {
                    state.pause();
                }
            }
            if cx.button("Reset").clicked() {
                state.reset();
            }
        });
        cx.row(|cx| {
            cx.text("Work (min):");
            let mut work_min = state.work_duration / 60;
            if cx.text_input("", &mut work_min.to_string()).submitted() {
                if let Ok(val) = work_min.to_string().parse() {
                    state.set_work_duration(val);
                }
            }
            cx.text("Break (min):");
            let mut break_min = state.break_duration / 60;
            if cx.text_input("", &mut break_min.to_string()).submitted() {
                if let Ok(val) = break_min.to_string().parse() {
                    state.set_break_duration(val);
                }
            }
        });
    });
}

pub fn run_pomodoro_demo() {
    App::new().run(pomodoro_app);
}
