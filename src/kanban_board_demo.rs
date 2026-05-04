// GPUI Kanban Board Demo (Trello-style)
// Features: Drag & drop, column layout, state sync
// Teaches: UI coordination, interaction design

use gpui::*;

#[derive(Clone, Debug)]
struct Card {
    id: u64,
    text: String,
}

#[derive(Clone, Debug)]
struct Column {
    name: String,
    cards: Vec<Card>,
}

struct KanbanState {
    columns: Vec<Column>,
    dragging: Option<(u64, usize)>, // (card_id, from_column_idx)
    next_id: u64,
    input: String,
}

impl KanbanState {
    fn new() -> Self {
        Self {
            columns: vec![
                Column { name: "Todo".to_string(), cards: vec![] },
                Column { name: "Doing".to_string(), cards: vec![] },
                Column { name: "Done".to_string(), cards: vec![] },
            ],
            dragging: None,
            next_id: 1,
            input: String::new(),
        }
    }

    fn add_card(&mut self, col: usize) {
        if !self.input.trim().is_empty() {
            self.columns[col].cards.push(Card {
                id: self.next_id,
                text: self.input.trim().to_string(),
            });
            self.next_id += 1;
            self.input.clear();
        }
    }

    fn start_drag(&mut self, card_id: u64, from_col: usize) {
        self.dragging = Some((card_id, from_col));
    }

    fn drop_card(&mut self, to_col: usize) {
        if let Some((card_id, from_col)) = self.dragging.take() {
            if from_col != to_col {
                if let Some(pos) = self.columns[from_col].cards.iter().position(|c| c.id == card_id) {
                    let card = self.columns[from_col].cards.remove(pos);
                    self.columns[to_col].cards.push(card);
                }
            }
        }
    }
}

fn kanban_board_app(cx: &mut WindowContext) {
    let state = cx.state(|| KanbanState::new());
    cx.column(|cx| {
        cx.text("Kanban Board Demo").heading();
        cx.row(|cx| {
            for (col_idx, col) in state.columns.iter_mut().enumerate() {
                cx.boxed(|cx| {
                    cx.text(&col.name).heading();
                    for card in &col.cards {
                        let mut row = cx.row(|cx| {
                            cx.text(&card.text);
                            if cx.button("Drag").clicked() {
                                state.start_drag(card.id, col_idx);
                            }
                        });
                        if let Some((drag_id, _)) = state.dragging {
                            if drag_id == card.id {
                                cx.text("(Dragging)").color("orange");
                            }
                        }
                    }
                    cx.row(|cx| {
                        cx.text_input("Add card...", &mut state.input);
                        if cx.button("Add").clicked() {
                            state.add_card(col_idx);
                        }
                        if let Some((drag_id, _)) = state.dragging {
                            if cx.button("Drop here").clicked() {
                                state.drop_card(col_idx);
                            }
                        }
                    });
                });
            }
        });
    });
}

pub fn run_kanban_board_demo() {
    App::new().run(kanban_board_app);
}
