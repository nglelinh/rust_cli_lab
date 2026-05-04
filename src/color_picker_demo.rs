use gpui::*;

struct ColorPicker {
    r: u8,
    g: u8,
    b: u8,
}

impl ColorPicker {
    fn new() -> Self {
        Self {
            r: 240,
            g: 128,
            b: 128,
        }
    }

    fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    fn rgb_hex(&self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    fn on_increase_r(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.r = self.r.saturating_add(15);
        cx.notify();
    }

    fn on_increase_g(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.g = self.g.saturating_add(15);
        cx.notify();
    }

    fn on_increase_b(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.b = self.b.saturating_add(15);
        cx.notify();
    }

    fn on_decrease_r(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.r = self.r.saturating_sub(15);
        cx.notify();
    }

    fn on_decrease_g(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.g = self.g.saturating_sub(15);
        cx.notify();
    }

    fn on_decrease_b(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.b = self.b.saturating_sub(15);
        cx.notify();
    }
}

impl Render for ColorPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hex = self.hex();
        let color_hex = self.rgb_hex();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .size(px(350.0))
            .bg(rgb(0x1a1a1a))
            .text_color(rgb(0xffffff))
            .child(
                div()
                    .text_2xl()
                    .child("Color Picker Tool")
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_lg().child(format!("R: {}", self.r)))
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("-")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_decrease_r)),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .h(px(20.0))
                            .bg(rgb(0x333333))
                            .child(
                                div()
                                    .h(px(20.0))
                                    .w(px((self.r as f32 / 255.0 * 280.0) as f32))
                                    .bg(rgb(0xff0000))
                            )
                    )
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("+")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_r)),
                    )
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_lg().child(format!("G: {}", self.g)))
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("-")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_decrease_g)),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .h(px(20.0))
                            .bg(rgb(0x333333))
                            .child(
                                div()
                                    .h(px(20.0))
                                    .w(px((self.g as f32 / 255.0 * 280.0) as f32))
                                    .bg(rgb(0x00ff00))
                            )
                    )
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("+")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_g)),
                    )
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_lg().child(format!("B: {}", self.b)))
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("-")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_decrease_b)),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .h(px(20.0))
                            .bg(rgb(0x333333))
                            .child(
                                div()
                                    .h(px(20.0))
                                    .w(px((self.b as f32 / 255.0 * 280.0) as f32))
                                    .bg(rgb(0x0000ff))
                            )
                    )
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(0xffffff))
                            .child("+")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_b)),
                    )
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_xl().child(format!("HEX: {}", hex)))
                    .child(
                        div()
                            .w(px(80.0))
                            .h(px(40.0))
                            .bg(rgb(color_hex))
                            .border_2()
                            .border_color(rgb(0xffffff))
                    )
            )
    }
}

pub fn run_color_picker_demo() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_| ColorPicker::new()),
        )
        .unwrap();
    });
}