use std::time::Duration;

use rune::{Cursor, El, Tx, col, el, row, text};

use crate::api::spawn_toggle_tool;
use crate::geometry::{AGENT_GAP, AGENT_H, BACK_BAR_H, PANEL_GAP, SECTION_H};
use crate::state::{Project, Route, State, Tool, project_by_id, short_label};
use crate::theme::{
    AMBER, BORDER, CARD, CARD_SOFT, MUTED, SKY, TEXT, TEXT_SEC, agent_style, alpha, chip_style,
    section_style, white,
};
use crate::ui::list::{empty_row, wrap_scrollable_list};

fn agent_toggle_row(s: &State, project: &Project, tool: &Tool) -> El {
    let assigned = project.ai_tools.iter().any(|t| t.id == tool.id);
    let toggle_key = format!("{}:{}", project.id, tool.id);
    let pending = s.pending_tool_toggles.contains(&toggle_key);
    let pid = project.id.clone();
    let tid = tool.id.clone();
    let provider = if tool.provider.is_empty() {
        "—".to_string()
    } else {
        short_label(&tool.provider, 12)
    };

    let indicator = if pending {
        ("…", AMBER)
    } else if assigned {
        ("●", SKY)
    } else {
        ("○", MUTED)
    };

    row()
        .key(format!("m-{}", tool.id))
        .w_full()
        .h(AGENT_H)
        .gap(8.0)
        .px(10.0)
        .radius(9.0)
        .fill(if assigned { alpha(SKY, 0.12) } else { CARD })
        .border(1.0, if assigned { alpha(SKY, 0.36) } else { BORDER })
        .items_center()
        .cursor(Cursor::Pointer)
        .hover(white(0.06))
        .press(white(0.11))
        .child(text(indicator.0).font(chip_style()).color(indicator.1))
        .child(
            text(tool.name.as_str())
                .font(agent_style())
                .color(TEXT)
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .help_when_truncated(tool.name.as_str()),
        )
        .child(
            text(provider)
                .font(chip_style())
                .color(if tool.provider.is_empty() {
                    MUTED
                } else {
                    TEXT_SEC
                }),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            spawn_toggle_tool(s, &pid, &tid);
            tx.wake_after(Duration::ZERO);
        })
}

pub fn manage_view(s: &State, project_id: &str) -> El {
    let project = project_by_id(s, project_id);

    let count_text = match project {
        Some(p) => format!("{}/{}", p.ai_tools.len(), s.agents.len()),
        None => "—".to_string(),
    };

    let back_bar = row()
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
                    tx.wake_after(Duration::ZERO);
                }),
        )
        .child(el().grow(1.0))
        .child(text(count_text).font(chip_style()).color(TEXT_SEC));

    let section_title = match project {
        Some(p) => format!("AGENTS · {}", p.name),
        None => "AGENTS".to_string(),
    };

    let mut rows = col().w_full().gap(AGENT_GAP);
    let count = match project {
        None => {
            rows = rows.child(empty_row("Project no longer available"));
            0
        }
        Some(_) if !s.agents_loaded => {
            rows = rows.child(empty_row("Loading agents…"));
            0
        }
        Some(_) if s.agents.is_empty() => {
            rows = rows.child(empty_row("No agents — create one from ✦ Agent"));
            0
        }
        Some(p) => {
            for t in &s.agents {
                rows = rows.child(agent_toggle_row(s, p, t));
            }
            s.agents.len()
        }
    };

    col()
        .w_full()
        .gap(PANEL_GAP)
        .child(back_bar)
        .child(
            row().w_full().h(SECTION_H).items_center().child(
                text(section_title)
                    .font(section_style())
                    .color(SKY)
                    .truncate(),
            ),
        )
        .child(wrap_scrollable_list(s, "list-manage", rows, count))
}
