// GPUI Sticky Notes App Demo
// Features: Create, edit, drag, delete notes
// Teaches: Multiple windows, dragging, focus, persistence

use gpui::*;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Note {
    id: u64,
    text: String,
    x: f32,
    y: f32,
}

struct NotesState {
    notes: HashMap<u64, Note>,
    next_id: u64,
    dragging: Option<u64>,
    drag_offset: (f32, f32),
    persist_path: PathBuf,
}

impl NotesState {
    fn new() -> Self {
        let persist_path = PathBuf::from("sticky_notes.json");
        let mut state = Self {
            notes: HashMap::new(),
            next_id: 1,
            dragging: None,
            drag_offset: (0.0, 0.0),
            persist_path,
        };
        state.load();
        state
    }

    fn save(&self) {
        let data = serde_json::to_string(&self.notes).unwrap_or_default();
        let _ = fs::write(&self.persist_path, data);
    }

    fn load(&mut self) {
        if let Ok(data) = fs::read_to_string(&self.persist_path) {
            if let Ok(notes) = serde_json::from_str::<HashMap<u64, Note>>(&data) {
                self.next_id = notes.keys().max().copied().unwrap_or(0) + 1;
                self.notes = notes;
            }
        }
    }

    fn create_note(&mut self) {
        let note = Note {
            id: self.next_id,
            text: "New note".to_string(),
            x: 100.0 + (self.next_id as f32) * 20.0,
            y: 100.0 + (self.next_id as f32) * 20.0,
        };
        self.notes.insert(self.next_id, note);
        self.next_id += 1;
        self.save();
    }

    fn delete_note(&mut self, id: u64) {
        self.notes.remove(&id);
        self.save();
    }

    fn update_text(&mut self, id: u64, text: String) {
        if let Some(note) = self.notes.get_mut(&id) {
            note.text = text;
            self.save();
        }
    }

    fn start_drag(&mut self, id: u64, mouse_x: f32, mouse_y: f32) {
        if let Some(note) = self.notes.get(&id) {
            self.dragging = Some(id);
            self.drag_offset = (mouse_x - note.x, mouse_y - note.y);
        }
    }

    fn drag_to(&mut self, mouse_x: f32, mouse_y: f32) {
        if let Some(id) = self.dragging {
            if let Some(note) = self.notes.get_mut(&id) {
                note.x = mouse_x - self.drag_offset.0;
                note.y = mouse_y - self.drag_offset.1;
                self.save();
            }
        }
    }

    fn stop_drag(&mut self) {
        self.dragging = None;
    }
}


pub fn run_sticky_notes_demo() {
    App::new(|app_cx: &mut App| {
        app_cx.open_window(WindowOptions::default(), move |win_cx: &mut Window, _win| {
            let state = win_cx.state(|| NotesState::new());
            win_cx.column(|ui_cx: &mut Ui, _| {
                ui_cx.text("Sticky Notes App Demo").heading();
                if ui_cx.button("Create Note").clicked() {
                    state.create_note();
                }
                for note in state.notes.values_mut() {
                    ui_cx.absolute(note.x, note.y, |abs_cx: &mut Ui, _| {
                        abs_cx.boxed(|box_cx: &mut Ui, _| {
                            let mut text = note.text.clone();
                            if box_cx.text_area(&mut text).changed() {
                                state.update_text(note.id, text);
                            }
                            box_cx.row(|row_cx: &mut Ui, _| {
                                if row_cx.button("Delete").clicked() {
                                    state.delete_note(note.id);
                                }
                                if row_cx.button("Drag").clicked() {
                                    state.start_drag(note.id, note.x, note.y);
                                }
                            });
                        });
                    });
                }
            })
        });
    });
}

