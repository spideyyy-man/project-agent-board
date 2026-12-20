use std::time::Duration;

use rune::{Cursor, El, Key, KeyEvent, Tx, col, el, row, text, text_input};

use crate::geometry::{BACK_BAR_H, INPUT_H, PANEL_GAP, ROW_GAP, SECTION_H};
use crate::state::{Route, State, Status, is_hidden, start_projects};
use crate::theme::{
    ACCENT, ACCENT_LIGHT, BORDER, CARD_SOFT, INPUT_BG, MUTED, TEXT, TEXT_SEC, alpha, chip_style,
    input_style, section_style, white,
};
use crate::ui::list::{empty_row, offline_row, project_row, wrap_scrollable_list};

pub fn start_view(s: &State) -> El {
    let all = match &s.status {
        Status::Ready(list) => list.iter().filter(|p| !is_hidden(p)).count(),
        _ => 0,
    };
    let projects = start_projects(s);
    let count_label = if s.search.text.trim().is_empty() {
        format!("{}", all)
    } else {
        format!("{}/{}", projects.len(), all)
    };

    let mut rows = col().w_full().gap(ROW_GAP);
    let count = match &s.status {
        Status::Loading => {
            rows = rows.child(empty_row("Connecting to Agent Board…"));
            0
        }
        Status::Error(err) => {
            rows = rows.child(offline_row(err));
            0
        }
        Status::Ready(_) => {
            if projects.is_empty() {
                let empty = if all == 0 {
                    "No projects to start"
                } else {
                    "No matching projects"
                };
                rows = rows.child(empty_row(empty));
                0
            } else {
                for p in &projects {
                    rows = rows.child(project_row(s, p, true));
                }
                projects.len()
            }
        }
    };

    col()
        .w_full()
        .gap(PANEL_GAP)
        .child(
            row()
                .w_full()
                .h(BACK_BAR_H)
                .gap(6.0)
                .items_center()
                .child(
                    el().px(10.0)
                        .h(BACK_BAR_H)
                        .radius(7.0)
                        .fill(CARD_SOFT)
                        .border(1.0, BORDER)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.07))
                        .press(white(0.13))
                        .child(text("← Back").font(chip_style()).color(TEXT_SEC))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.route = Route::Home;
                            s.clear_feedback();
                            tx.blur();
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(el().grow(1.0))
                .child(text(count_label).font(chip_style()).color(TEXT_SEC)),
        )
        .child(
            text_input(&s.search, input_style())
                .key("start-search")
                .single_line()
                .w_full()
                .h(INPUT_H)
                .px(10.0)
                .py(8.0)
                .radius(9.0)
                .fill(INPUT_BG)
                .color(TEXT)
                .border(1.0, alpha(ACCENT, 0.45))
                .placeholder("Search projects or agents…", MUTED)
                .on_edit(|s: &mut State| &mut s.search)
                .on_input_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.key == Key::Escape {
                        s.route = Route::Home;
                        s.clear_feedback();
                        tx.blur();
                        tx.wake_after(Duration::ZERO);
                        return true;
                    }
                    false
                }),
        )
        .child(
            row().w_full().h(SECTION_H).items_center().child(
                text("QUICK START · pick a project")
                    .font(section_style())
                    .color(ACCENT_LIGHT),
            ),
        )
        .child(wrap_scrollable_list(s, "list-start", rows, count))
}
