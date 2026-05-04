// GPUI File Explorer Demo
// Features: Folder tree, click to expand/collapse, highlight selected file
// Teaches: Tree structures, recursive UI, expand/collapse state, file system integration

use gpui::*;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
struct Node {
    path: PathBuf,
    is_dir: bool,
    expanded: bool,
    children: Option<Vec<Node>>,
}

impl Node {
    fn new(path: PathBuf) -> Self {
        let is_dir = path.is_dir();
        Self {
            path,
            is_dir,
            expanded: false,
            children: None,
        }
    }

    fn load_children(&mut self) {
        if self.is_dir && self.children.is_none() {
            let mut children = vec![];
            if let Ok(entries) = fs::read_dir(&self.path) {
                for entry in entries.flatten() {
                    children.push(Node::new(entry.path()));
                }
            }
            self.children = Some(children);
        }
    }
}

struct ExplorerState {
    root: Node,
    selected: Option<PathBuf>,
}

impl ExplorerState {
    fn new() -> Self {
        let root = Node::new(PathBuf::from("."));
        Self { root, selected: None }
    }
}

fn render_node(cx: &mut WindowContext, node: &mut Node, selected: &Option<PathBuf>, select: &mut Option<PathBuf>) {
    let is_selected = selected.as_ref().map_or(false, |p| p == &node.path);
    let label = node.path.file_name().and_then(|n| n.to_str()).unwrap_or(".");
    let mut row = cx.row(|cx| {
        if node.is_dir {
            let symbol = if node.expanded { "▼" } else { "▶" };
            if cx.button(symbol).clicked() {
                node.expanded = !node.expanded;
                if node.expanded {
                    node.load_children();
                }
            }
        } else {
            cx.text("");
        }
        let text = if is_selected {
            cx.text(label).highlighted();
        } else {
            cx.text(label);
        };
        if cx.button(label).clicked() {
            *select = Some(node.path.clone());
        }
    });
    if node.is_dir && node.expanded {
        if let Some(children) = node.children.as_mut() {
            cx.column(|cx| {
                for child in children {
                    render_node(cx, child, selected, select);
                }
            });
        }
    }
}

fn file_explorer_app(cx: &mut WindowContext) {
    let state = cx.state(|| ExplorerState::new());
    let mut select = None;
    cx.column(|cx| {
        cx.text("File Explorer Demo").heading();
        render_node(cx, &mut state.root, &state.selected, &mut select);
        if let Some(sel) = &state.selected {
            cx.text(format!("Selected: {}", sel.display()));
        }
    });
    if let Some(sel) = select {
        state.selected = Some(sel);
    }
}

pub fn run_file_explorer_demo() {
    App::new().run(file_explorer_app);
}
