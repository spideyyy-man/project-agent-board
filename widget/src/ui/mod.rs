pub mod forms;
pub mod list;
pub mod manage;
pub mod start;

use std::time::Duration;

use rune::{Cursor, Cx, El, Key, KeyEvent, Tx, col, el, row, text};

use crate::api::spawn_end_session;
use crate::geometry::{
    DIVIDER_H, FEEDBACK_H, HEADER_H, PANEL_GAP, PANEL_PAD, SESSION_BAR_H, SESSION_CONFIRM_H,
    drag_window, set_expanded,
};
use crate::persistence::save_pos;
use crate::state::{ActiveSession, Feedback, Route, State, Status, active_count, format_elapsed};
use crate::theme::{
    ACCENT, ACCENT_LIGHT, AMBER, BG, BORDER, BORDER_STRONG, BRAND_BOT, BRAND_TOP, CARD, CARD_SOFT,
    GREEN, RED, SKY, SURFACE, TEXT, TEXT_SEC, alpha, badge_style, btn_style, chip_style,
    section_style, small_style, sub_style, timer_style, title_style, tooltip_look, white,
};

pub fn handle_escape(s: &mut State, tx: &mut Tx) -> bool {
    if s.confirm_end_session {
        s.confirm_end_session = false;
        tx.wake_after(Duration::ZERO);
        return true;
    }
    if s.route != Route::Home {
        s.route = Route::Home;
        s.clear_feedback();
        tx.blur();
        tx.wake_after(Duration::ZERO);
        return true;
    }
    if s.pinned {
        s.pinned = false;
        s.leave_at = None;
        tx.wake_after(Duration::ZERO);
        return true;
    }
    if s.expanded {
        set_expanded(s, false, tx);
        return true;
    }
    false
}

pub fn handle_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        return handle_escape(s, tx);
    }
    false
}

pub fn sync_label(s: &State) -> (&'static str, rune::Color) {
    match &s.status {
        Status::Loading => ("syncing", AMBER),
        Status::Error(_) => ("offline", RED),
        Status::Ready(_) => ("synced", GREEN),
    }
}

pub fn orb(size: f32, draggable: bool) -> El {
    let mut o = el()
        .size(size, size)
        .radius(size / 2.0)
        .gradient(BRAND_TOP, BRAND_BOT)
        .border(1.0, white(0.22))
        .center();
    if draggable {
        o = o.cursor(Cursor::Grab).on_drag(drag_window);
    }
    o
}

fn header(s: &State) -> El {
    let (label, tone) = sync_label(s);
    let pinned = s.pinned;

    row()
        .w_full()
        .h(HEADER_H)
        .gap(8.0)
        .items_center()
        .child(orb(28.0, true).help("Drag to move"))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text("Agent Board")
                        .font(title_style())
                        .color(TEXT)
                        .truncate(),
                )
                .child(
                    row()
                        .gap(5.0)
                        .items_center()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(tone))
                        .child(
                            text(format!("{} active · {}", active_count(s), label))
                                .font(sub_style())
                                .color(TEXT_SEC)
                                .truncate(),
                        ),
                ),
        )
        .child(
            el().key("pin-btn")
                .px(8.0)
                .h(26.0)
                .radius(7.0)
                .fill(if pinned {
                    alpha(ACCENT, 0.20)
                } else {
                    CARD_SOFT
                })
                .border(1.0, if pinned { alpha(ACCENT, 0.65) } else { BORDER })
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.14))
                .help(if pinned {
                    "Unpin panel"
                } else {
                    "Keep panel open"
                })
                .child(
                    text(if pinned { "Pinned" } else { "Pin" })
                        .font(chip_style())
                        .color(if pinned { ACCENT_LIGHT } else { TEXT_SEC }),
                )
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    s.pinned = !s.pinned;
                    s.leave_at = None;
                    tx.wake_after(Duration::ZERO);
                }),
        )
        .child(
            el().key("open-dashboard-btn")
                .size(26.0, 26.0)
                .radius(7.0)
                .fill(CARD_SOFT)
                .border(1.0, BORDER)
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.14))
                .help("Open web dashboard")
                .child(text("↗").font(btn_style()).color(ACCENT_LIGHT))
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    if let Err(err) = tx.open_url("http://localhost:3000") {
                        s.set_feedback(format!("✗ Could not open browser: {}", err), false);
                        tx.wake_after(Duration::ZERO);
                    }
                }),
        )
        .child(
            el().key("quit-btn")
                .size(26.0, 26.0)
                .radius(7.0)
                .fill(CARD_SOFT)
                .border(1.0, BORDER)
                .center()
                .cursor(Cursor::Pointer)
                .hover(alpha(RED, 0.18))
                .press(alpha(RED, 0.28))
                .help("Quit widget")
                .child(text("×").font(title_style()).color(TEXT_SEC))
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    save_pos(s.icon_pos);
                    tx.quit();
                }),
        )
}

fn session_banner(s: &State, session: &ActiveSession) -> El {
    let elapsed = format_elapsed(&session.started_at);
    let proj_count = session.projects.len();
    let busy = s.session_busy;

    if s.confirm_end_session {
        col()
            .key("session-banner")
            .w_full()
            .h(SESSION_CONFIRM_H)
            .px(10.0)
            .py(7.0)
            .gap(6.0)
            .radius(11.0)
            .fill(alpha(ACCENT, 0.12))
            .border(1.0, alpha(ACCENT, 0.34))
            .child(
                row()
                    .w_full()
                    .h(22.0)
                    .gap(6.0)
                    .items_center()
                    .child(el().size(6.0, 6.0).radius(3.0).fill(GREEN))
                    .child(text(elapsed).font(timer_style()).color(ACCENT_LIGHT))
                    .child(
                        text("End session · set projects:")
                            .font(small_style())
                            .color(TEXT_SEC)
                            .truncate(),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .h(26.0)
                    .gap(5.0)
                    .child(end_choice_btn("Pause", "paused", "paused", AMBER, busy))
                    .child(end_choice_btn("Done", "completed", "completed", SKY, busy))
                    .child(end_choice_btn("Keep", "active", "kept active", GREEN, busy))
                    .child(
                        el().size(28.0, 26.0)
                            .radius(7.0)
                            .fill(CARD_SOFT)
                            .border(1.0, BORDER)
                            .center()
                            .cursor(Cursor::Pointer)
                            .hover(white(0.08))
                            .press(white(0.14))
                            .help("Cancel")
                            .child(text("×").font(btn_style()).color(TEXT_SEC))
                            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                                s.confirm_end_session = false;
                                tx.wake_after(Duration::ZERO);
                            }),
                    ),
            )
    } else {
        let project_names = session
            .projects
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let mut count_el = text(format!("· {} proj", proj_count))
            .font(small_style())
            .color(TEXT_SEC)
            .grow(1.0)
            .min_w(0.0)
            .truncate();
        if !project_names.is_empty() {
            count_el = count_el.help(project_names);
        }
        row()
            .key("session-banner")
            .w_full()
            .h(SESSION_BAR_H)
            .px(10.0)
            .gap(7.0)
            .radius(11.0)
            .fill(alpha(ACCENT, 0.11))
            .border(1.0, alpha(ACCENT, 0.30))
            .items_center()
            .child(el().size(7.0, 7.0).radius(3.5).fill(GREEN))
            .child(text("LIVE").font(section_style()).color(GREEN))
            .child(text(elapsed).font(timer_style()).color(ACCENT_LIGHT))
            .child(count_el)
            .child(
                el().size(44.0, 24.0)
                    .radius(7.0)
                    .fill(alpha(RED, 0.14))
                    .border(1.0, alpha(RED, 0.42))
                    .center()
                    .cursor(Cursor::Pointer)
                    .hover(white(0.08))
                    .press(white(0.14))
                    .help("End active session")
                    .child(
                        text(if busy { "…" } else { "End" })
                            .font(chip_style())
                            .color(RED),
                    )
                    .on_press_tx(|s: &mut State, tx: &mut Tx| {
                        if !s.session_busy {
                            s.confirm_end_session = true;
                            s.leave_at = None;
                            tx.wake_after(Duration::ZERO);
                        }
                    }),
            )
    }
}

fn end_choice_btn(
    label: &'static str,
    status: &'static str,
    outcome: &'static str,
    tone: rune::Color,
    busy: bool,
) -> El {
    el().grow(1.0)
        .h(26.0)
        .radius(7.0)
        .fill(alpha(tone, 0.15))
        .border(1.0, alpha(tone, 0.45))
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.08))
        .press(white(0.15))
        .child(
            text(if busy { "…" } else { label })
                .font(chip_style())
                .color(tone),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            spawn_end_session(s, status, outcome);
            tx.wake_after(Duration::ZERO);
        })
}

fn feedback_banner(fb: &Feedback) -> El {
    let tone = if fb.ok { GREEN } else { RED };
    row()
        .key("feedback")
        .w_full()
        .h(FEEDBACK_H)
        .px(10.0)
        .radius(9.0)
        .fill(alpha(tone, 0.12))
        .border(1.0, alpha(tone, 0.40))
        .items_center()
        .justify_center()
        .child(
            text(fb.msg.as_str())
                .font(small_style())
                .color(tone)
                .truncate(),
        )
}

fn divider() -> El {
    el().w_full().h(DIVIDER_H).fill(BORDER)
}

fn expanded_view(s: &State) -> El {
    let header_top = s.anchor.header_top();

    let body = match &s.route {
        Route::CreateProject => forms::create_project_form(s),
        Route::CreateAgent => forms::create_agent_form(s),
        Route::Manage(pid) => manage::manage_view(s, pid),
        Route::Start => start::start_view(s),
        Route::Home => col()
            .w_full()
            .gap(PANEL_GAP)
            .child(list::tab_row(s))
            .child(list::list_for_tab(s))
            .child(list::actions_row(s)),
    };

    let mut panel = col()
        .key("panel")
        .w_full()
        .h_full()
        .padding(PANEL_PAD)
        .gap(PANEL_GAP)
        .radius(16.0)
        .fill(BG)
        .border(1.0, BORDER_STRONG)
        .on_escape(|s: &mut State, tx: &mut Tx| {
            handle_escape(s, tx);
        });

    if !rune::is_headless() && !s.expanded && s.anim < 0.99 {
        let fade = ((s.anim - 0.16) / 0.84).clamp(0.0, 1.0);
        panel = panel.opacity(fade);
    }

    if header_top {
        panel = panel
            .child(header(s).key("header"))
            .child(divider().key("divider"));
        if let Some(sess) = &s.active_session {
            panel = panel.child(session_banner(s, sess));
        }
        panel = panel.child(body.key("body"));
        if let Some(fb) = &s.feedback {
            panel = panel.child(feedback_banner(fb));
        }
    } else {
        if let Some(fb) = &s.feedback {
            panel = panel.child(feedback_banner(fb));
        }
        panel = panel.child(body.key("body"));
        if let Some(sess) = &s.active_session {
            panel = panel.child(session_banner(s, sess));
        }
        panel = panel
            .child(divider().key("divider"))
            .child(header(s).key("header"));
    }

    panel
}

fn collapsed_view(s: &State) -> El {
    let count = active_count(s);
    let has_session = s.active_session.is_some();

    let badge = match &s.status {
        Status::Error(_) => el()
            .size(42.0, 42.0)
            .radius(21.0)
            .fill(SURFACE)
            .border(1.5, RED)
            .center()
            .cursor(Cursor::Grab)
            .on_drag(drag_window)
            .child(text("!").font(badge_style()).color(RED)),
        Status::Loading => el()
            .size(42.0, 42.0)
            .radius(21.0)
            .fill(CARD)
            .border(1.5, AMBER)
            .center()
            .cursor(Cursor::Grab)
            .on_drag(drag_window)
            .child(text("…").font(badge_style()).color(AMBER)),
        Status::Ready(_) => {
            let mut o =
                orb(42.0, true).child(text(count.to_string()).font(badge_style()).color(TEXT));
            if has_session {
                o = o.border(2.0, GREEN);
            }
            o
        }
    };

    col()
        .key("collapsed-root")
        .w_full()
        .h_full()
        .center()
        .on_hover_change(|s: &mut State, inside: bool, tx: &mut Tx| {
            if inside && !s.expanded && s.grab.is_none() {
                if s.hover_enter_at.is_none() {
                    s.hover_enter_at = Some(s.last_clock);
                }
                tx.wake_after(Duration::from_millis(25));
            } else if !inside {
                s.hover_enter_at = None;
            }
        })
        .child(badge)
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    cx.help_look(tooltip_look());
    let show_expanded = if rune::is_headless() {
        s.expanded
    } else {
        s.expanded || s.anim >= 0.22
    };
    if show_expanded {
        expanded_view(s)
    } else {
        collapsed_view(s)
    }
}
