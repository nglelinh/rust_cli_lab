use gpui::*;
use std::time::{Duration, Instant};

struct CountdownAlarm {
    minutes: u32,
    seconds: u32,
    running: bool,
    end_time: Option<Instant>,
    remaining: u32,
    alerted: bool,
}

impl CountdownAlarm {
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

    fn on_start(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        let secs = self.total_seconds();
        if secs == 0 {
            return;
        }
        self.running = true;
        self.end_time = Some(Instant::now() + Duration::from_secs(secs as u64));
        self.remaining = secs;
        self.alerted = false;
        cx.notify();
    }

    fn on_pause(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.running {
            return;
        }
        self.running = false;
        if let Some(end) = self.end_time {
            let now = Instant::now();
            self.remaining = end.saturating_duration_since(now).as_secs() as u32;
        }
        cx.notify();
    }

    fn on_reset(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        self.remaining = self.total_seconds();
        self.end_time = None;
        self.alerted = false;
        cx.notify();
    }

    fn on_increase_minutes(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.minutes = (self.minutes + 1).min(59);
        if !self.running {
            self.remaining = self.total_seconds();
        }
        cx.notify();
    }

    fn on_decrease_minutes(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.minutes = self.minutes.saturating_sub(1);
        if !self.running {
            self.remaining = self.total_seconds();
        }
        cx.notify();
    }

    fn on_increase_seconds(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.seconds = (self.seconds + 5).min(59);
        if !self.running {
            self.remaining = self.total_seconds();
        }
        cx.notify();
    }

    fn on_decrease_seconds(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.seconds = self.seconds.saturating_sub(5);
        if !self.running {
            self.remaining = self.total_seconds();
        }
        cx.notify();
    }

    fn update_remaining(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.running {
            return;
        }
        if let Some(end) = self.end_time {
            let now = Instant::now();
            let remaining = end.saturating_duration_since(now).as_secs() as u32;
            if remaining == 0 {
                self.running = false;
                self.remaining = 0;
                if !self.alerted {
                    self.alerted = true;
                }
            } else if remaining != self.remaining {
                self.remaining = remaining;
            }
            window.request_animation_frame();
            cx.notify();
        }
    }
}

impl Render for CountdownAlarm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_remaining(_window, cx);

        let mins = self.remaining / 60;
        let secs = self.remaining % 60;
        let alert_color = if self.alerted { rgb(0xff6b6b) } else { rgb(0xffffff) };

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .size(px(420.0))
            .bg(rgb(0x121212))
            .text_color(rgb(0xf3f3f3))
            .child(div().text_2xl().child("Countdown / Alarm"))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().text_lg().child("Minutes"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xl()
                                            .child("-")
                                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_decrease_minutes)),
                                    )
                                    .child(div().text_xl().child(format!("{:02}", self.minutes)))
                                    .child(
                                        div()
                                            .text_xl()
                                            .child("+")
                                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_minutes)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().text_lg().child("Seconds"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xl()
                                            .child("-")
                                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_decrease_seconds)),
                                    )
                                    .child(div().text_xl().child(format!("{:02}", self.seconds)))
                                    .child(
                                        div()
                                            .text_xl()
                                            .child("+")
                                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_seconds)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x4c4c4c))
                            .bg(rgb(0x2a2a2a))
                            .child(if self.running { "Running" } else { "Start" })
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_start)),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x4c4c4c))
                            .bg(rgb(0x2a2a2a))
                            .child("Pause")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_pause)),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x4c4c4c))
                            .bg(rgb(0x2a2a2a))
                            .child("Reset")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_reset)),
                    ),
            )
            .child(
                div()
                    .text_3xl()
                    .text_color(alert_color)
                    .child(format!("{:02}:{:02}", mins, secs)),
            )
            .child(if self.alerted {
                div().text_color(rgb(0xff6b6b)).child("Time's up! ⏰")
            } else {
                div().text_color(rgb(0x9a9a9a)).child("Ready when you are")
            })
    }
}

pub fn run_countdown_alarm_demo() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.), px(520.0)), cx);
        let window = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_window, cx| cx.new(|_| CountdownAlarm::new()),
            )
            .unwrap();

    });
}
