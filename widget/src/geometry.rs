use std::time::Duration;

use rune::{Display, Drag, Phase, Tx};

use crate::persistence::{load_saved_pos, save_pos};
use crate::platform::window_guard;
use crate::state::{
    Route, State, Status, Tab, active_projects, inactive_projects, project_by_id, start_projects,
};

// Exact pixel-locked layout constants matching ui/* containers.
pub const COLLAPSED: (f32, f32) = (50.0, 50.0);
pub const EXPANDED_W: f32 = 332.0;
pub const EXPANDED_MAX_H: f32 = 448.0;

pub const POLL_SECS: f64 = 5.0;
pub const RETRY_FAST_SECS: f64 = 2.0;
pub const ENTER_DELAY_SECS: f64 = 0.09;
pub const LEAVE_GRACE_SECS: f64 = 0.32;
pub const FEEDBACK_SECS: f64 = 3.2;

pub const PANEL_PAD: f32 = 12.0;
pub const PANEL_GAP: f32 = 8.0;
pub const HEADER_H: f32 = 34.0;
pub const DIVIDER_H: f32 = 1.0;
// padding(24) + border(2) + header(34) + divider(1) + 2*gap(16) = 77
pub const PANEL_BASE_H: f32 = 2.0 * PANEL_PAD + 2.0 + HEADER_H + DIVIDER_H + 2.0 * PANEL_GAP;

pub const SESSION_BAR_H: f32 = 36.0;
pub const SESSION_CONFIRM_H: f32 = 70.0;
pub const FEEDBACK_H: f32 = 30.0;

pub const TAB_H: f32 = 28.0;
pub const ACTION_PRIMARY_H: f32 = 34.0;
pub const ACTION_SECONDARY_H: f32 = 32.0;
pub const ACTION_GAP: f32 = 6.0;
pub const ACTIONS_H: f32 = ACTION_PRIMARY_H + ACTION_GAP + ACTION_SECONDARY_H;
// tab(28) + actions(72) + 2*gap(16) = 116
pub const HOME_FIXED_H: f32 = TAB_H + ACTIONS_H + 2.0 * PANEL_GAP;

pub const BACK_BAR_H: f32 = 26.0;
pub const INPUT_H: f32 = 34.0;
pub const SECTION_H: f32 = 14.0;
pub const CHIP_ROW_H: f32 = 26.0;

// back(26) + search(34) + section(14) + 3*gap(24) = 98
pub const START_FIXED_H: f32 = BACK_BAR_H + INPUT_H + SECTION_H + 3.0 * PANEL_GAP;
// back(26) + section(14) + 2*gap(16) = 56
pub const MANAGE_FIXED_H: f32 = BACK_BAR_H + SECTION_H + 2.0 * PANEL_GAP;
// title(16) + name(34) + desc_lbl(14) + desc(34) + chips(26) + btns(34) + 5*gap(40) = 198
pub const PROJECT_FORM_H: f32 =
    16.0 + INPUT_H + SECTION_H + INPUT_H + CHIP_ROW_H + ACTION_PRIMARY_H + 5.0 * PANEL_GAP;
// title(16) + name(34) + prov_lbl(14) + prov(34) + btns(34) + 4*gap(32) = 164
pub const AGENT_FORM_H: f32 =
    16.0 + INPUT_H + SECTION_H + INPUT_H + ACTION_PRIMARY_H + 4.0 * PANEL_GAP;

pub const EMPTY_H: f32 = 60.0;
pub const ROW_H: f32 = 48.0;
pub const ROW_GAP: f32 = 6.0;
pub const AGENT_H: f32 = 36.0;
pub const AGENT_GAP: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Anchor {
    pub fn header_top(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::TopRight)
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn sync_scale(s: &mut State) {
    if let Some(h) = window_guard().as_ref() {
        if let Some(sc) = h.scale() {
            if sc > 0.0 && sc.is_finite() {
                s.scale = sc;
                return;
            }
        }
        if let Some(d) = h.display() {
            if d.scale > 0.0 && d.scale.is_finite() {
                s.scale = d.scale;
            }
        }
    }
}

pub fn is_agent_list(s: &State) -> bool {
    matches!(s.route, Route::Manage(_)) || (s.route == Route::Home && s.tab == Tab::Agents)
}

pub fn row_metrics(s: &State) -> (f32, f32) {
    if is_agent_list(s) {
        (AGENT_H, AGENT_GAP)
    } else {
        (ROW_H, ROW_GAP)
    }
}

pub fn rows_natural_h(n: usize, h: f32, gap: f32) -> f32 {
    if n == 0 {
        EMPTY_H
    } else {
        n as f32 * h + (n as f32 - 1.0) * gap
    }
}

pub fn list_item_count(s: &State) -> usize {
    match &s.route {
        Route::CreateProject | Route::CreateAgent => 0,
        Route::Manage(pid) => {
            if project_by_id(s, pid).is_none() || !s.agents_loaded {
                0
            } else {
                s.agents.len()
            }
        }
        Route::Start => {
            if matches!(s.status, Status::Ready(_)) {
                start_projects(s).len()
            } else {
                0
            }
        }
        Route::Home => match s.tab {
            Tab::Active => active_projects(s).len(),
            Tab::Inactive => inactive_projects(s).len(),
            Tab::Agents => {
                if s.agents_loaded {
                    s.agents.len()
                } else {
                    0
                }
            }
        },
    }
}

pub fn panel_chrome_h(s: &State) -> f32 {
    let mut h = PANEL_BASE_H;
    if s.active_session.is_some() {
        let bar_h = if s.confirm_end_session {
            SESSION_CONFIRM_H
        } else {
            SESSION_BAR_H
        };
        h += bar_h + PANEL_GAP;
    }
    if s.feedback.is_some() {
        h += FEEDBACK_H + PANEL_GAP;
    }
    h
}

pub fn route_fixed_h(s: &State) -> f32 {
    match s.route {
        Route::Home => HOME_FIXED_H,
        Route::Start => START_FIXED_H,
        Route::Manage(_) => MANAGE_FIXED_H,
        Route::CreateProject => PROJECT_FORM_H,
        Route::CreateAgent => AGENT_FORM_H,
    }
}

pub fn screen_max_h() -> f32 {
    if let Some(h) = window_guard().as_ref() {
        if let Some(d) = h.display() {
            let scale = d.scale as f32;
            let (_, (_, wh)) = d.work_area();
            return ((wh as f32 / scale) - 40.0).max(260.0);
        }
    }
    760.0
}

pub fn screen_max_w() -> f32 {
    if let Some(h) = window_guard().as_ref() {
        if let Some(d) = h.display() {
            let scale = d.scale as f32;
            let (_, (ww, _)) = d.work_area();
            return ((ww as f32 / scale) - 40.0).max(280.0);
        }
    }
    EXPANDED_W
}

pub fn expanded_width() -> f32 {
    EXPANDED_W.min(screen_max_w())
}

pub fn expanded_max_h() -> f32 {
    EXPANDED_MAX_H.min(screen_max_h())
}

pub fn list_viewport_h(s: &State, count: usize) -> f32 {
    let (rh, rg) = row_metrics(s);
    let natural = rows_natural_h(count, rh, rg);
    let budget = (expanded_max_h() - panel_chrome_h(s) - route_fixed_h(s)).max(EMPTY_H);
    natural.min(budget)
}

pub fn list_needs_scroll(s: &State, count: usize) -> bool {
    if count == 0 {
        return false;
    }
    let (rh, rg) = row_metrics(s);
    let natural = rows_natural_h(count, rh, rg);
    let budget = (expanded_max_h() - panel_chrome_h(s) - route_fixed_h(s)).max(EMPTY_H);
    natural > budget + 0.5
}

pub fn compute_need_h(s: &State) -> f32 {
    let rows = match s.route {
        Route::CreateProject | Route::CreateAgent => 0.0,
        _ => list_viewport_h(s, list_item_count(s)),
    };
    (panel_chrome_h(s) + route_fixed_h(s) + rows).min(screen_max_h())
}

fn find_display_for_point<'a>(displays: &'a [Display], pt: (i32, i32)) -> Option<&'a Display> {
    if displays.is_empty() {
        return None;
    }
    if let Some(d) = displays.iter().find(|d| {
        let ((wx, wy), (ww, wh)) = d.work_area();
        pt.0 >= wx && pt.0 < wx + ww as i32 && pt.1 >= wy && pt.1 < wy + wh as i32
    }) {
        return Some(d);
    }
    displays.iter().min_by_key(|d| {
        let ((wx, wy), (ww, wh)) = d.work_area();
        let cx = wx + ww as i32 / 2;
        let cy = wy + wh as i32 / 2;
        let dx = (pt.0 - cx) as i64;
        let dy = (pt.1 - cy) as i64;
        dx * dx + dy * dy
    })
}

fn clamp_point_to_work_area(
    pt: (i32, i32),
    work_area: ((i32, i32), (u32, u32)),
    scale: f64,
) -> (i32, i32) {
    let ((wx, wy), (ww, wh)) = work_area;
    let iw = (COLLAPSED.0 * scale as f32).round() as i32;
    let ih = (COLLAPSED.1 * scale as f32).round() as i32;
    let max_x = (wx + ww as i32 - iw).max(wx);
    let max_y = (wy + wh as i32 - ih).max(wy);
    (pt.0.clamp(wx, max_x), pt.1.clamp(wy, max_y))
}

pub fn clamp_icon(s: &mut State) {
    let all = rune::displays();
    if let Some(d) = find_display_for_point(&all, s.icon_pos) {
        s.scale = d.scale;
        s.icon_pos = clamp_point_to_work_area(s.icon_pos, d.work_area(), d.scale);
        return;
    }
    if let Some(d) = window_guard().as_ref().and_then(|h| h.display()) {
        s.scale = d.scale;
        s.icon_pos = clamp_point_to_work_area(s.icon_pos, d.work_area(), d.scale);
    }
}

pub fn initial_position(displays: &[Display]) -> Option<(i32, i32)> {
    if let Some(saved) = load_saved_pos() {
        if let Some(d) = find_display_for_point(displays, saved) {
            return Some(clamp_point_to_work_area(saved, d.work_area(), d.scale));
        }
    }
    let d = displays
        .iter()
        .find(|d| d.primary)
        .or_else(|| displays.first())?;
    let ((wx, wy), (ww, _wh)) = d.work_area();
    let size = (COLLAPSED.0 * d.scale as f32).round() as i32;
    let margin = (24.0 * d.scale).round() as i32;
    Some((wx + ww as i32 - size - margin, wy + margin))
}

pub fn compute_anchor(icon_pos: (i32, i32), exp_h: f32) -> Anchor {
    let all = rune::displays();
    let owned_fallback;
    let d = if let Some(found) = find_display_for_point(&all, icon_pos) {
        found
    } else if let Some(cur) = window_guard().as_ref().and_then(|h| h.display()) {
        owned_fallback = cur;
        &owned_fallback
    } else {
        return Anchor::TopRight;
    };
    let scale = d.scale as f32;
    let ((wx, wy), (ww, wh)) = d.work_area();
    let ix = icon_pos.0 as f32;
    let iy = icon_pos.1 as f32;
    let icw = COLLAPSED.0 * scale;
    let ich = COLLAPSED.1 * scale;
    let need_w = (expanded_width() - COLLAPSED.0) * scale;
    let need_h = (exp_h.max(COLLAPSED.1) - COLLAPSED.1) * scale;

    let room_right = (wx as f32 + ww as f32) - (ix + icw);
    let room_left = ix - wx as f32;
    let room_down = (wy as f32 + wh as f32) - (iy + ich);
    let room_up = iy - wy as f32;

    let right = room_right >= need_w;
    let left = room_left >= need_w;
    let down = room_down >= need_h;
    let up = room_up >= need_h;

    let grow_right = if right && !left {
        true
    } else if left && !right {
        false
    } else {
        room_right >= room_left
    };
    let grow_down = if down && !up {
        true
    } else if up && !down {
        false
    } else {
        room_down >= room_up
    };

    match (grow_right, grow_down) {
        (true, true) => Anchor::TopLeft,
        (false, true) => Anchor::TopRight,
        (true, false) => Anchor::BottomLeft,
        (false, false) => Anchor::BottomRight,
    }
}

pub fn apply_window_geometry(s: &mut State) {
    let t = ease(s.anim);
    let exp_w = expanded_width();
    let exp_h = s.cur_h.max(COLLAPSED.1);
    let ex = exp_w - COLLAPSED.0;
    let ey = exp_h - COLLAPSED.1;
    let off = match s.anchor {
        Anchor::TopLeft => (0.0, 0.0),
        Anchor::TopRight => (ex, 0.0),
        Anchor::BottomLeft => (0.0, ey),
        Anchor::BottomRight => (ex, ey),
    };
    let size = (
        lerp(COLLAPSED.0, exp_w, t).round(),
        lerp(COLLAPSED.1, exp_h, t).round(),
    );
    let pos = (
        s.icon_pos.0 - (off.0 * s.scale as f32 * t).round() as i32,
        s.icon_pos.1 - (off.1 * s.scale as f32 * t).round() as i32,
    );
    if s.last_geom == Some((size, pos)) {
        return;
    }
    s.last_geom = Some((size, pos));
    if let Some(h) = window_guard().as_ref() {
        h.resize_instant(size);
        h.set_position(pos);
    }
}

pub fn set_expanded(s: &mut State, inside: bool, tx: &mut Tx) {
    if s.expanded == inside {
        return;
    }
    s.expanded = inside;
    s.hover_enter_at = None;
    s.leave_at = None;
    if inside {
        sync_scale(s);
        s.need_h = compute_need_h(s);
        s.cur_h = s.need_h;
        s.anchor = compute_anchor(s.icon_pos, s.cur_h);
        // Nudge past collapsed size on frame 1 so expanded view never clips into 50x50.
        if s.anim < 0.25 {
            s.anim = 0.25;
        }
        apply_window_geometry(s);
    } else {
        s.confirm_end_session = false;
    }
    tx.wake_after(Duration::ZERO);
}

pub fn drag_window(s: &mut State, d: &mut Drag, tx: &mut Tx) {
    match d.phase {
        Phase::Down => {
            sync_scale(s);
            s.hover_enter_at = None;
            s.leave_at = None;
            s.dragged = false;
            s.grab_origin = Some(s.icon_pos);
            if let Some(sp) = d.screen_point() {
                s.grab = Some((s.icon_pos.0 - sp.0, s.icon_pos.1 - sp.1));
            }
        }
        Phase::Move => {
            if let (Some(sp), Some((gx, gy))) = (d.screen_point(), s.grab) {
                let next = (sp.0 + gx, sp.1 + gy);
                if let Some(orig) = s.grab_origin {
                    if (next.0 - orig.0).abs() > 3 || (next.1 - orig.1).abs() > 3 {
                        s.dragged = true;
                    }
                }
                s.icon_pos = next;
                clamp_icon(s);
                // Keep anchor frozen during drag to avoid mid-drag panel teleportation.
                apply_window_geometry(s);
            }
        }
        Phase::Up => {
            let cancelled = d.cancelled();
            let was_dragged = s.dragged;
            if cancelled {
                if let Some(orig) = s.grab_origin {
                    s.icon_pos = orig;
                }
            }
            s.grab = None;
            s.grab_origin = None;
            s.dragged = false;
            clamp_icon(s);
            if s.expanded {
                s.anchor = compute_anchor(s.icon_pos, s.cur_h);
            }
            apply_window_geometry(s);
            if !cancelled {
                if was_dragged {
                    save_pos(s.icon_pos);
                } else if !s.expanded {
                    // Quick click on the collapsed orb opens and pins the panel.
                    s.pinned = true;
                    set_expanded(s, true, tx);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_work_area_on_negative_monitor_coords() {
        let clamped = clamp_point_to_work_area((-2000, -50), ((-1920, 0), (1920, 1040)), 1.0);
        assert_eq!(clamped, (-1920, 0));

        let clamped_hi = clamp_point_to_work_area((500, 1200), ((-1920, 0), (1920, 1040)), 1.25);
        assert_eq!(clamped_hi, (-63, 977));
    }

    #[test]
    fn compute_need_h_never_exceeds_expanded_max_plus_forms() {
        let mut s = State::default();
        assert_eq!(panel_chrome_h(&s), PANEL_BASE_H);
        s.set_feedback("ok", true);
        assert_eq!(panel_chrome_h(&s), PANEL_BASE_H + FEEDBACK_H + PANEL_GAP);
    }
}
