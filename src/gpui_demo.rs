use gpui::{
    div, prelude::*, px, rgb, size, App, Application, Bounds, Context,
    Window, WindowBounds, WindowOptions,
    ImageSource, IntoElement, Render,
    MouseUpEvent, MouseButton
};

struct HelloWorld {
    count: i32,
}

impl HelloWorld {
    fn new() -> Self {
        Self {
            count: 0,
        }
    }


}

impl HelloWorld {
    fn on_increase_count(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();
    }

    fn on_reset_count(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.count = 0;
        cx.notify();
    }
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path = std::env::current_dir()
            .unwrap()
            .join("src/resources/rust_clean.png");
        let image = ImageSource::from(path);
        let image_element = gpui::img(image)
            .w(px(200.0))
            .h(px(200.0));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(gpui::black())
            .size(px(500.0))
            .justify_center()
            .items_center()
            .text_xl()
            .text_color(rgb(0xffffff))
            .child("GPUI Demo")
            .child(format!("Count: {}", self.count))
            .child(
                div()
                    .border_1()
                    .border_color(rgb(0xffffff))
                    .child(image_element)
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_increase_count)),
            ).child(
                div()
                    .border_1()
                    .border_color(rgb(0xffffff))
                    .child("Reset Count")
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_reset_count)),
            )
    }
}

pub fn run_gpui_demo() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                let entity = cx.new(|_| HelloWorld::new());
                entity
            },
        )
        .unwrap();
    });
}