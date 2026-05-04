// GPUI Markdown Previewer Demo
// Features: Split view, live markdown preview, text input, parsing pipeline
// Teaches: Text input, rendering, split layout, live updates

use gpui::*;
use pulldown_cmark::{Parser, html};

struct MarkdownState {
    input: String,
    rendered: String,
}

impl MarkdownState {
    fn new() -> Self {
        let input = "# Hello, Markdown!\n\nType on the left.".to_string();
        let rendered = render_markdown(&input);
        Self { input, rendered }
    }
}

fn render_markdown(src: &str) -> String {
    let parser = Parser::new(src);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

fn markdown_previewer_app(cx: &mut WindowContext) {
    let state = cx.state(|| MarkdownState::new());
    cx.row(|cx| {
        cx.column(|cx| {
            cx.text("Raw Markdown").heading();
            let input = cx.text_area(&mut state.input);
            if input.changed() {
                state.rendered = render_markdown(&state.input);
            }
        });
        cx.column(|cx| {
            cx.text("Preview").heading();
            cx.html(&state.rendered);
        });
    });
}

pub fn run_markdown_previewer_demo() {
    App::new().run(markdown_previewer_app);
}
