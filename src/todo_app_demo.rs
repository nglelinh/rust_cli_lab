use gpui::*;
use crate::input_component::TextInput;
use crate::input_component::Backspace;
use crate::input_component::Delete;

use crate::input_component::Left;
use crate::input_component::SelectLeft;
use crate::input_component::Paste;
use crate::input_component::Copy;
use crate::input_component::Cut;
use crate::input_component::Home;
use crate::input_component::End;
use crate::input_component::ShowCharacterPalette;
use crate::input_component::Right;
use crate::input_component::SelectRight;
use crate::input_component::SelectAll;


#[derive(Clone)]
struct TodoItem {
    id: u64,
    text: String,
    done: bool,
}

struct TodoApp {
    items: Vec<TodoItem>,
    input: Entity<TextInput>,
    next_id: u64,
    focused_id: Option<u64>,
}

impl TodoApp {
    fn new_with_input(input: Entity<TextInput>) -> Self {
        Self {
            items: vec![
                TodoItem {
                    id: 1,
                    text: "Refactor UI layout".to_string(),
                    done: false,
                },
                TodoItem {
                    id: 2,
                    text: "Write gpui demo notes".to_string(),
                    done: true,
                },
                TodoItem {
                    id: 3,
                    text: "Ship new build".to_string(),
                    done: false,
                },
            ],
            input,
            next_id: 4,
            focused_id: None,
        }
    }

    fn add_item(&mut self, cx: &mut Context<Self>) {
        let trimmed = self
            .input
            .update(cx, |input, _cx| input.text())
            .trim()
            .to_string();
        if trimmed.is_empty() {
            return;
        }

        self.items.push(TodoItem {
            id: self.next_id,
            text: trimmed,
            done: false,
        });
        self.focused_id = Some(self.next_id);
        self.next_id += 1;
        self.input.update(cx, |input, _cx| input.reset());
        cx.notify();
    }

    fn on_add(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.add_item(cx);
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
                    .gap_2()
                    .items_center()
                    .child(div().flex_grow().child(self.input.clone()))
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
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, None),
            KeyBinding::new("delete", Delete, None),
            KeyBinding::new("left", Left, None),
            KeyBinding::new("right", Right, None),
            KeyBinding::new("shift-left", SelectLeft, None),
            KeyBinding::new("shift-right", SelectRight, None),
            KeyBinding::new("cmd-a", SelectAll, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("end", End, None),
            KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
        ]);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                let input = cx.new(|cx| TextInput::new(cx.focus_handle(), "Add a task..."));
                cx.new(|_| TodoApp::new_with_input(input))
            },
        )
        .map(|window| {
            window
                .update(cx, |view, window, cx| {
                    window.focus(&view.input.read(cx).focus_handle(cx));
                    cx.activate(true);
                })
                .ok();
        })
        .unwrap();
    });
}
