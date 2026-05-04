use gpui::*;

#[derive(Clone)]
struct TodoItem {
    id: u64,
    text: String,
    done: bool,
}

struct TodoApp {
    items: Vec<TodoItem>,
    next_id: u64,
    focused_id: Option<u64>,
    draft_index: usize,
}

const DRAFTS: [&str; 5] = [
    "Refactor UI layout",
    "Write gpui demo notes",
    "Ship new build",
    "Review PR feedback",
    "Plan next sprint",
];

impl TodoApp {
    fn new() -> Self {
        Self {
            items: vec![
                TodoItem {
                    id: 1,
                    text: DRAFTS[0].to_string(),
                    done: false,
                },
                TodoItem {
                    id: 2,
                    text: DRAFTS[1].to_string(),
                    done: true,
                },
                TodoItem {
                    id: 3,
                    text: DRAFTS[2].to_string(),
                    done: false,
                },
            ],
            next_id: 4,
            focused_id: None,
            draft_index: 0,
        }
    }

    fn on_add(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.items.push(TodoItem {
            id: self.next_id,
            text: self.current_draft().to_string(),
            done: false,
        });
        self.focused_id = Some(self.next_id);
        self.next_id += 1;
        cx.notify();
    }

    fn on_prev_draft(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.draft_index == 0 {
            self.draft_index = DRAFTS.len().saturating_sub(1);
        } else {
            self.draft_index -= 1;
        }
        cx.notify();
    }

    fn on_next_draft(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.draft_index = (self.draft_index + 1) % DRAFTS.len();
        cx.notify();
    }

    fn current_draft(&self) -> &'static str {
        DRAFTS[self.draft_index]
    }

    fn on_focus_item(&mut self, id: u64, cx: &mut Context<Self>) {
        self.focused_id = Some(id);
        cx.notify();
    }

    fn on_toggle_item(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.done = !item.done;
            cx.notify();
        }
    }

    fn on_remove_item(&mut self, id: u64, cx: &mut Context<Self>) {
        self.items.retain(|item| item.id != id);
        if self.focused_id == Some(id) {
            self.focused_id = None;
        }
        cx.notify();
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .size(px(420.0))
            .bg(rgb(0x141414))
            .text_color(rgb(0xf2f2f2))
            .child(div().text_2xl().child("Todo App"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_lg().child("Quick draft"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .text_xl()
                                    .child("-")
                                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_prev_draft)),
                            )
                            .child(
                                div()
                                    .flex_grow()
                                    .bg(rgb(0x1f1f1f))
                                    .border_1()
                                    .border_color(rgb(0x2e2e2e))
                                    .px_3()
                                    .py_2()
                                    .child(self.current_draft()),
                            )
                            .child(
                                div()
                                    .text_xl()
                                    .child("+")
                                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_next_draft)),
                            ),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x4c4c4c))
                            .bg(rgb(0x2a2a2a))
                            .child("Add")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_add)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(self.items.iter().map(|item| {
                        let id = item.id;
                        let is_focused = self.focused_id == Some(id);
                        let row_bg = if item.done { 0x1b1b1b } else { 0x1f1f1f };
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .py_2()
                            .bg(rgb(row_bg))
                            .border_1()
                            .border_color(if is_focused { rgb(0x6be675) } else { rgb(0x2a2a2a) })
                            .on_mouse_up(MouseButton::Left, cx.listener(move |view, _, _, cx| {
                                view.on_focus_item(id, cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w(px(18.0))
                                            .h(px(18.0))
                                            .border_1()
                                            .border_color(rgb(0x8a8a8a))
                                            .bg(if item.done { rgb(0x6be675) } else { rgb(0x141414) })
                                            .on_mouse_up(MouseButton::Left, cx.listener(move |view, _, _, cx| {
                                                view.on_toggle_item(id, cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_color(if item.done { rgb(0x8a8a8a) } else { rgb(0xffffff) })
                                            .child(item.text.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_color(rgb(0xff6b6b))
                                    .child("Delete")
                                    .on_mouse_up(MouseButton::Left, cx.listener(move |view, _, _, cx| {
                                        view.on_remove_item(id, cx);
                                    })),
                            )
                    })),
            )
    }
}

pub fn run_todo_app_demo() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.), px(520.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_| TodoApp::new()),
        )
        .unwrap();
    });
}
