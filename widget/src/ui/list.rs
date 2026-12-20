use std::time::Duration;

use rune::{Cursor, El, ScrollSpec, TextEdit, Tx, col, el, row, text};

use crate::api::{reset_api_cache, spawn_set_project_status, spawn_start_session};
use crate::geometry::{
    ACTION_GAP, ACTION_PRIMARY_H, ACTION_SECONDARY_H, AGENT_GAP, AGENT_H, EMPTY_H, ROW_GAP, ROW_H,
    TAB_H, list_needs_scroll, list_viewport_h,
};
use crate::state::{
    Project, Route, State, Status, Tab, Tool, active_count, active_projects, agent_usage,
    inactive_projects, short_label,
};
use crate::theme::{
    ACCENT, ACCENT_LIGHT, AMBER, BORDER, BTN_PRIMARY, CARD, CARD_SOFT, GREEN, INK, MUTED, RED, SKY,
    SURFACE, TEXT, TEXT_SEC, agent_style, alpha, btn_style, chip_style, row_style, small_style,
    white,
};

fn tab_pill(label: String, selected: bool, tone: rune::Color, tab: Tab) -> El {
    el().grow(1.0)
        .h(TAB_H)
        .radius(8.0)
        .fill(if selected { alpha(tone, 0.15) } else { SURFACE })
        .border(1.0, if selected { alpha(tone, 0.50) } else { BORDER })
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.06))
        .press(white(0.11))
        .child(
            text(label)
                .font(chip_style())
                .color(if selected { tone } else { TEXT_SEC }),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            s.clear_feedback();
            s.route = Route::Home;
            s.tab = tab;
            if tab == Tab::Agents && !s.agents_loaded {
                s.trigger_immediate_refresh();
            }
            tx.wake_after(Duration::ZERO);
        })
}

pub fn tab_row(s: &State) -> El {
    let agents_label = if s.agents_loaded {
        format!("Agents · {}", s.agents.len())
    } else {
        "Agents".to_string()
    };
    row()
        .w_full()
        .h(TAB_H)
        .gap(5.0)
        .key("tabs")
        .child(tab_pill(
            format!("Active · {}", active_projects(s).len()),
            s.tab == Tab::Active,
            GREEN,
            Tab::Active,
        ))
        .child(tab_pill(
            format!("Inactive · {}", inactive_projects(s).len()),
            s.tab == Tab::Inactive,
            AMBER,
            Tab::Inactive,
        ))
        .child(tab_pill(
            agents_label,
            s.tab == Tab::Agents,
            SKY,
            Tab::Agents,
        ))
}

pub fn project_row(s: &State, p: &Project, show_inactive_kind: bool) -> El {
    let active = p.status == "active";
    let pending = s.pending_projects.contains(&p.id);
    let dot_color = match p.status.as_str() {
        "active" => GREEN,
        "paused" => AMBER,
        _ => MUTED,
    };
    let btn_tone = if active { AMBER } else { GREEN };
    let btn_label = if pending {
        "…"
    } else if active {
        "Stop"
    } else {
        "Start"
    };
    let next_status = if active { "paused" } else { "active" };
    let verb = if active { "Paused" } else { "Started" };
    let action_pid = p.id.clone();
    let manage_pid = p.id.clone();

    let mut meta = row().gap(4.0).items_center();
    if show_inactive_kind && !active {
        let kind_color = if p.status == "paused" { AMBER } else { MUTED };
        meta = meta.child(
            el().px(5.0)
                .py(1.0)
                .radius(5.0)
                .fill(alpha(kind_color, 0.14))
                .child(text(p.status.clone()).font(chip_style()).color(kind_color)),
        );
    }
    if p.ai_tools.is_empty() {
        if !show_inactive_kind || active {
            meta = meta.child(text("no agents").font(small_style()).color(MUTED));
        }
    } else {
        let max_chips = if show_inactive_kind && !active { 1 } else { 2 };
        for t in p.ai_tools.iter().take(max_chips) {
            meta = meta.child(
                el().px(5.0)
                    .py(1.0)
                    .radius(5.0)
                    .fill(alpha(SKY, 0.14))
                    .child(text(short_label(&t.name, 11)).font(chip_style()).color(SKY)),
            );
        }
        if p.ai_tools.len() > max_chips {
            meta = meta.child(
                text(format!("+{}", p.ai_tools.len() - max_chips))
                    .font(chip_style())
                    .color(MUTED),
            );
        }
    }

    row()
        .key(format!("p-{}", p.id))
        .w_full()
        .h(ROW_H)
        .gap(8.0)
        .px(10.0)
        .radius(11.0)
        .fill(if active { CARD_SOFT } else { SURFACE })
        .border(1.0, BORDER)
        .items_center()
        .child(el().size(7.0, 7.0).radius(3.5).fill(dot_color))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(p.name.as_str())
                        .font(row_style())
                        .color(TEXT)
                        .truncate()
                        .help_when_truncated(p.name.as_str()),
                )
                .child(meta),
        )
        .child(
            el().size(50.0, 28.0)
                .radius(8.0)
                .fill(alpha(btn_tone, if pending { 0.08 } else { 0.15 }))
                .border(1.0, alpha(btn_tone, if pending { 0.25 } else { 0.48 }))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.09))
                .press(white(0.16))
                .help(if active {
                    "Pause project"
                } else {
                    "Set project active"
                })
                .child(text(btn_label).font(chip_style()).color(btn_tone))
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    spawn_set_project_status(s, &action_pid, next_status, verb);
                    tx.wake_after(Duration::ZERO);
                }),
        )
        .child(
            el().size(30.0, 28.0)
                .radius(8.0)
                .fill(alpha(SKY, 0.12))
                .border(1.0, alpha(SKY, 0.38))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.14))
                .help("Assign AI agents")
                .child(text("AI").font(chip_style()).color(SKY))
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.route = Route::Manage(manage_pid.clone());
                    s.clear_feedback();
                    if !s.agents_loaded {
                        s.trigger_immediate_refresh();
                    }
                    tx.wake_after(Duration::ZERO);
                }),
        )
}

pub fn empty_row(msg: &str) -> El {
    row()
        .key("empty")
        .w_full()
        .h(EMPTY_H)
        .radius(11.0)
        .fill(SURFACE)
        .border(1.0, BORDER)
        .center()
        .child(text(msg.to_string()).font(small_style()).color(TEXT_SEC))
}

pub fn offline_row(err: &str) -> El {
    let subtitle = short_label(err, 34);
    col()
        .key("offline-box")
        .w_full()
        .h(EMPTY_H)
        .gap(6.0)
        .radius(11.0)
        .fill(alpha(RED, 0.08))
        .border(1.0, alpha(RED, 0.32))
        .center()
        .child(text(subtitle).font(small_style()).color(RED).truncate())
        .child(
            el().px(12.0)
                .h(22.0)
                .radius(6.0)
                .fill(alpha(ACCENT, 0.16))
                .border(1.0, alpha(ACCENT, 0.45))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.14))
                .child(
                    text("Retry connection")
                        .font(chip_style())
                        .color(ACCENT_LIGHT),
                )
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    reset_api_cache();
                    s.status = Status::Loading;
                    s.fail_streak = 0;
                    s.trigger_immediate_refresh();
                    tx.wake_after(Duration::ZERO);
                }),
        )
}

fn agent_roster_row(s: &State, t: &Tool) -> El {
    let usage = agent_usage(s, &t.id);
    let usage_label = if usage > 0 {
        format!("{} proj", usage)
    } else {
        "idle".to_string()
    };

    let mut left = row().grow(1.0).min_w(0.0).gap(6.0).items_center().child(
        text(t.name.as_str())
            .font(agent_style())
            .color(TEXT)
            .truncate()
            .help_when_truncated(t.name.as_str()),
    );
    if !t.provider.is_empty() {
        left = left.child(
            text(short_label(&t.provider, 12))
                .font(chip_style())
                .color(MUTED),
        );
    }

    row()
        .key(format!("a-{}", t.id))
        .w_full()
        .h(AGENT_H)
        .gap(8.0)
        .px(10.0)
        .radius(9.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .items_center()
        .child(el().size(6.0, 6.0).radius(3.0).fill(SKY))
        .child(left)
        .child(
            el().px(7.0)
                .py(2.0)
                .radius(6.0)
                .fill(if usage > 0 { alpha(SKY, 0.14) } else { SURFACE })
                .child(text(usage_label).font(chip_style()).color(if usage > 0 {
                    SKY
                } else {
                    MUTED
                })),
        )
}

pub fn wrap_scrollable_list(s: &State, key: &'static str, list: El, count: usize) -> El {
    if count == 0 {
        return list.key(key);
    }
    let vp_h = list_viewport_h(s, count);
    if list_needs_scroll(s, count) {
        list.key(key)
            .h(vp_h)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(16.0)
    } else {
        list.key(key).h(vp_h)
    }
}

pub fn list_for_tab(s: &State) -> El {
    match s.tab {
        Tab::Active => {
            let mut list = col().w_full().gap(ROW_GAP);
            let count = match &s.status {
                Status::Loading => {
                    list = list.child(empty_row("Connecting to Agent Board…"));
                    0
                }
                Status::Error(err) => {
                    list = list.child(offline_row(err));
                    0
                }
                Status::Ready(_) => {
                    let projects = active_projects(s);
                    if projects.is_empty() {
                        list = list.child(empty_row("No active projects"));
                        0
                    } else {
                        for p in &projects {
                            list = list.child(project_row(s, p, false));
                        }
                        projects.len()
                    }
                }
            };
            wrap_scrollable_list(s, "list-active", list, count)
        }
        Tab::Inactive => {
            let mut list = col().w_full().gap(ROW_GAP);
            let count = match &s.status {
                Status::Loading => {
                    list = list.child(empty_row("Connecting to Agent Board…"));
                    0
                }
                Status::Error(err) => {
                    list = list.child(offline_row(err));
                    0
                }
                Status::Ready(_) => {
                    let projects = inactive_projects(s);
                    if projects.is_empty() {
                        list = list.child(empty_row("Nothing paused or planned"));
                        0
                    } else {
                        for p in &projects {
                            list = list.child(project_row(s, p, true));
                        }
                        projects.len()
                    }
                }
            };
            wrap_scrollable_list(s, "list-inactive", list, count)
        }
        Tab::Agents => {
            let mut list = col().w_full().gap(AGENT_GAP);
            let count = match &s.status {
                Status::Error(err) if !s.agents_loaded => {
                    list = list.child(offline_row(err));
                    0
                }
                _ if !s.agents_loaded => {
                    list = list.child(empty_row("Loading agents…"));
                    0
                }
                _ if s.agents.is_empty() => {
                    list = list.child(empty_row("No agents yet — click ✦ Agent"));
                    0
                }
                _ => {
                    for t in &s.agents {
                        list = list.child(agent_roster_row(s, t));
                    }
                    s.agents.len()
                }
            };
            wrap_scrollable_list(s, "list-agents", list, count)
        }
    }
}

pub fn actions_row(s: &State) -> El {
    let can_start_session = s.active_session.is_none() && active_count(s) > 0;
    let busy = s.session_busy;

    let mut top_row = row().w_full().h(ACTION_PRIMARY_H).gap(6.0).child(
        el().grow(1.0)
            .h(ACTION_PRIMARY_H)
            .radius(10.0)
            .fill(BTN_PRIMARY)
            .center()
            .cursor(Cursor::Pointer)
            .hover(white(0.12))
            .press(white(0.20))
            .child(text("▶ Start Project").font(btn_style()).color(INK))
            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                s.route = Route::Start;
                s.search = TextEdit::new("");
                s.clear_feedback();
                tx.focus_when_shown("start-search", false);
                tx.wake_after(Duration::ZERO);
            }),
    );

    if can_start_session {
        top_row = top_row.child(
            el().w(96.0)
                .h(ACTION_PRIMARY_H)
                .radius(10.0)
                .fill(alpha(GREEN, 0.16))
                .border(1.0, alpha(GREEN, 0.48))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.16))
                .help("Track live work session for active projects")
                .child(
                    text(if busy { "Starting…" } else { "● Session" })
                        .font(btn_style())
                        .color(GREEN),
                )
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    spawn_start_session(s);
                    tx.wake_after(Duration::ZERO);
                }),
        );
    }

    col()
        .w_full()
        .gap(ACTION_GAP)
        .key("actions")
        .child(top_row)
        .child(
            row()
                .w_full()
                .h(ACTION_SECONDARY_H)
                .gap(6.0)
                .child(
                    el().grow(1.0)
                        .h(ACTION_SECONDARY_H)
                        .radius(10.0)
                        .fill(alpha(ACCENT, 0.13))
                        .border(1.0, alpha(ACCENT, 0.36))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.08))
                        .press(white(0.14))
                        .child(text("+ Project").font(btn_style()).color(ACCENT_LIGHT))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.route = Route::CreateProject;
                            s.create_project_name = TextEdit::new("");
                            s.create_project_desc = TextEdit::new("");
                            s.create_project_status = "planned".into();
                            s.clear_feedback();
                            tx.focus_when_shown("project-name", false);
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el().grow(1.0)
                        .h(ACTION_SECONDARY_H)
                        .radius(10.0)
                        .fill(alpha(SKY, 0.12))
                        .border(1.0, alpha(SKY, 0.36))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.08))
                        .press(white(0.14))
                        .child(text("✦ Agent").font(btn_style()).color(SKY))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.route = Route::CreateAgent;
                            s.create_agent_name = TextEdit::new("");
                            s.create_agent_provider = TextEdit::new("");
                            s.clear_feedback();
                            tx.focus_when_shown("agent-name", false);
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}
