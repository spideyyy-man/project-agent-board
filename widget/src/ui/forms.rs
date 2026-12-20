use std::time::Duration;

use rune::{Cursor, El, Key, KeyEvent, Tx, col, el, row, text, text_input};

use crate::api::{spawn_create_agent, spawn_create_project};
use crate::geometry::{ACTION_PRIMARY_H, CHIP_ROW_H, INPUT_H, PANEL_GAP, SECTION_H};
use crate::state::{Route, State};
use crate::theme::{
    ACCENT, ACCENT_LIGHT, AMBER, BORDER, BTN_PRIMARY, CARD_SOFT, GREEN, INK, INPUT_BG, MUTED, SKY,
    SURFACE, TEXT, TEXT_SEC, alpha, btn_style, chip_style, input_style, section_style, small_style,
    white,
};

fn status_chip(label: &'static str, status: &'static str, selected: bool, tone: rune::Color) -> El {
    el().grow(1.0)
        .h(CHIP_ROW_H)
        .radius(7.0)
        .fill(if selected { alpha(tone, 0.16) } else { SURFACE })
        .border(1.0, if selected { alpha(tone, 0.55) } else { BORDER })
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.06))
        .press(white(0.11))
        .child(
            text(label)
                .font(chip_style())
                .color(if selected { tone } else { TEXT_SEC }),
        )
        .on_press_tx(move |s: &mut State, _tx: &mut Tx| {
            s.create_project_status = status.to_string();
        })
}

pub fn create_project_form(s: &State) -> El {
    let busy = s.submitting_form;

    col()
        .w_full()
        .gap(PANEL_GAP)
        .child(
            row()
                .w_full()
                .h(16.0)
                .items_center()
                .justify_between()
                .child(
                    text("NEW PROJECT")
                        .font(section_style())
                        .color(ACCENT_LIGHT),
                )
                .child(text("Enter ↵ · Esc").font(chip_style()).color(MUTED)),
        )
        .child(
            text_input(&s.create_project_name, input_style())
                .key("project-name")
                .single_line()
                .w_full()
                .h(INPUT_H)
                .px(10.0)
                .py(8.0)
                .radius(9.0)
                .fill(INPUT_BG)
                .color(TEXT)
                .border(1.2, alpha(ACCENT, 0.72))
                .placeholder("Project name", MUTED)
                .on_edit(|s: &mut State| &mut s.create_project_name)
                .on_submit(|s: &mut State, tx: &mut Tx| {
                    spawn_create_project(s);
                    tx.wake_after(Duration::ZERO);
                })
                .on_input_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| match ev.key {
                    Key::Escape => {
                        s.route = Route::Home;
                        s.clear_feedback();
                        tx.blur();
                        tx.wake_after(Duration::ZERO);
                        true
                    }
                    Key::Tab if !ev.mods.shift => {
                        tx.focus("project-desc", false);
                        true
                    }
                    _ => false,
                }),
        )
        .child(
            row().w_full().h(SECTION_H).items_center().child(
                text("Description · optional")
                    .font(small_style())
                    .color(MUTED),
            ),
        )
        .child(
            text_input(&s.create_project_desc, input_style())
                .key("project-desc")
                .single_line()
                .w_full()
                .h(INPUT_H)
                .px(10.0)
                .py(8.0)
                .radius(9.0)
                .fill(INPUT_BG)
                .color(TEXT)
                .border(1.0, BORDER)
                .placeholder("Short description", MUTED)
                .on_edit(|s: &mut State| &mut s.create_project_desc)
                .on_submit(|s: &mut State, tx: &mut Tx| {
                    spawn_create_project(s);
                    tx.wake_after(Duration::ZERO);
                })
                .on_input_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| match ev.key {
                    Key::Escape => {
                        s.route = Route::Home;
                        s.clear_feedback();
                        tx.blur();
                        tx.wake_after(Duration::ZERO);
                        true
                    }
                    Key::Tab if ev.mods.shift => {
                        tx.focus("project-name", false);
                        true
                    }
                    _ => false,
                }),
        )
        .child(
            row()
                .w_full()
                .h(CHIP_ROW_H)
                .gap(5.0)
                .child(status_chip(
                    "Planned",
                    "planned",
                    s.create_project_status == "planned",
                    SKY,
                ))
                .child(status_chip(
                    "Paused",
                    "paused",
                    s.create_project_status == "paused",
                    AMBER,
                ))
                .child(status_chip(
                    "Active",
                    "active",
                    s.create_project_status == "active",
                    GREEN,
                )),
        )
        .child(
            row()
                .w_full()
                .h(ACTION_PRIMARY_H)
                .gap(6.0)
                .child(
                    el().grow(1.0)
                        .h(ACTION_PRIMARY_H)
                        .radius(10.0)
                        .fill(if busy {
                            alpha(BTN_PRIMARY, 0.55)
                        } else {
                            BTN_PRIMARY
                        })
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.12))
                        .press(white(0.20))
                        .child(
                            text(if busy {
                                "Creating…"
                            } else {
                                "Create Project"
                            })
                            .font(btn_style())
                            .color(INK),
                        )
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            spawn_create_project(s);
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el().px(14.0)
                        .h(ACTION_PRIMARY_H)
                        .radius(10.0)
                        .fill(CARD_SOFT)
                        .border(1.0, BORDER)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.07))
                        .press(white(0.13))
                        .child(text("Cancel").font(btn_style()).color(TEXT_SEC))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.route = Route::Home;
                            s.clear_feedback();
                            tx.blur();
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}

pub fn create_agent_form(s: &State) -> El {
    let busy = s.submitting_form;

    col()
        .w_full()
        .gap(PANEL_GAP)
        .child(
            row()
                .w_full()
                .h(16.0)
                .items_center()
                .justify_between()
                .child(text("NEW AGENT").font(section_style()).color(SKY))
                .child(text("Enter ↵ · Esc").font(chip_style()).color(MUTED)),
        )
        .child(
            text_input(&s.create_agent_name, input_style())
                .key("agent-name")
                .single_line()
                .w_full()
                .h(INPUT_H)
                .px(10.0)
                .py(8.0)
                .radius(9.0)
                .fill(INPUT_BG)
                .color(TEXT)
                .border(1.2, alpha(SKY, 0.72))
                .placeholder("e.g. Claude, Codex, Gemini", MUTED)
                .on_edit(|s: &mut State| &mut s.create_agent_name)
                .on_submit(|s: &mut State, tx: &mut Tx| {
                    spawn_create_agent(s);
                    tx.wake_after(Duration::ZERO);
                })
                .on_input_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| match ev.key {
                    Key::Escape => {
                        s.route = Route::Home;
                        s.clear_feedback();
                        tx.blur();
                        tx.wake_after(Duration::ZERO);
                        true
                    }
                    Key::Tab if !ev.mods.shift => {
                        tx.focus("agent-provider", false);
                        true
                    }
                    _ => false,
                }),
        )
        .child(
            row()
                .w_full()
                .h(SECTION_H)
                .items_center()
                .child(text("Provider · optional").font(small_style()).color(MUTED)),
        )
        .child(
            text_input(&s.create_agent_provider, input_style())
                .key("agent-provider")
                .single_line()
                .w_full()
                .h(INPUT_H)
                .px(10.0)
                .py(8.0)
                .radius(9.0)
                .fill(INPUT_BG)
                .color(TEXT)
                .border(1.0, BORDER)
                .placeholder("e.g. Anthropic, OpenAI, Google", MUTED)
                .on_edit(|s: &mut State| &mut s.create_agent_provider)
                .on_submit(|s: &mut State, tx: &mut Tx| {
                    spawn_create_agent(s);
                    tx.wake_after(Duration::ZERO);
                })
                .on_input_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| match ev.key {
                    Key::Escape => {
                        s.route = Route::Home;
                        s.clear_feedback();
                        tx.blur();
                        tx.wake_after(Duration::ZERO);
                        true
                    }
                    Key::Tab if ev.mods.shift => {
                        tx.focus("agent-name", false);
                        true
                    }
                    _ => false,
                }),
        )
        .child(
            row()
                .w_full()
                .h(ACTION_PRIMARY_H)
                .gap(6.0)
                .child(
                    el().grow(1.0)
                        .h(ACTION_PRIMARY_H)
                        .radius(10.0)
                        .fill(if busy { alpha(SKY, 0.55) } else { SKY })
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.12))
                        .press(white(0.20))
                        .child(
                            text(if busy { "Creating…" } else { "Create Agent" })
                                .font(btn_style())
                                .color(INK),
                        )
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            spawn_create_agent(s);
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el().px(14.0)
                        .h(ACTION_PRIMARY_H)
                        .radius(10.0)
                        .fill(CARD_SOFT)
                        .border(1.0, BORDER)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.07))
                        .press(white(0.13))
                        .child(text("Cancel").font(btn_style()).color(TEXT_SEC))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.route = Route::Home;
                            s.clear_feedback();
                            tx.blur();
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}
