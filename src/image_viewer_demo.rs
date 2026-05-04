// Image Viewer Demo
// Features: Open image, zoom in/out, pan
// Teaches: Rendering images, mouse interactions, transformations

use gpui::*;

struct ImageViewerState {
    image_path: String,
    zoom: f32,
    offset_x: f32,
    offset_y: f32,
    dragging: bool,
    last_x: f32,
    last_y: f32,
}

impl ImageViewerState {
    fn new() -> Self {
        Self {
            image_path: String::new(),
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            dragging: false,
            last_x: 0.0,
            last_y: 0.0,
        }
    }
}

fn image_viewer_app(cx: &mut WindowContext) {
    let state = cx.state(|| ImageViewerState::new());
    cx.column(|cx| {
        cx.text("Image Viewer").heading();
        cx.row(|cx| {
            cx.text_input("Image path", &mut state.image_path);
            if cx.button("Open").clicked() {
                // In a real app, validate file exists
            }
        });
        if !state.image_path.is_empty() {
            cx.row(|cx| {
                if cx.button("-").clicked() { state.zoom *= 0.9; }
                cx.text(format!("Zoom: {:.1}x", state.zoom));
                if cx.button("+").clicked() { state.zoom *= 1.1; }
            });
            cx.boxed(|cx| {
                cx.size(320.0, 240.0);
                // Placeholder: In real app, load and draw image
                cx.text("[Image would render here]");
                // Mouse drag/pan logic would go here
            });
        }
    });
}

pub fn run_image_viewer_demo() {
    App::new().run(image_viewer_app);
}
