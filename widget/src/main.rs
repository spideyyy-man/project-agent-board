use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use rune::{
    AppSpec, Color, Cursor, Cx, Drag, El, Latest, Phase, TextEdit, TextStyle, Tx, WindowHandle,
    WindowOptions, WindowSpec, col, el, row, run_windows, text, text_input,
};

#[cfg(windows)]
mod win32 {
    #[repr(C)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetCursorPos(point: *mut Point) -> i32;
        pub fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        pub fn GetAsyncKeyState(vkey: i32) -> i16;
        pub fn EnumWindows(
            callback: unsafe extern "system" fn(isize, isize) -> i32,
            lparam: isize,
        ) -> i32;
        pub fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        pub fn IsWindowVisible(hwnd: isize) -> i32;
    }
}

#[cfg(windows)]
static WIDGET_HWND: AtomicIsize = AtomicIsize::new(0);

#[cfg(windows)]
unsafe extern "system" fn find_widget_window(hwnd: isize, _lparam: isize) -> i32 {
    let mut pid = 0u32;
    unsafe { win32::GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid != std::process::id() || unsafe { win32::IsWindowVisible(hwnd) } == 0 {
        return 1;
    }
    let mut rect = win32::Rect { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { win32::GetWindowRect(hwnd, &mut rect) };
    if rect.right > rect.left && rect.bottom > rect.top {
        WIDGET_HWND.store(hwnd, Ordering::Relaxed);
        return 0;
    }
    1
}

#[cfg(windows)]
fn cursor_over_window() -> bool {
    let mut hwnd = WIDGET_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        unsafe { win32::EnumWindows(find_widget_window, 0) };
        hwnd = WIDGET_HWND.load(Ordering::Relaxed);
        if hwnd == 0 {
            return false;
        }
    }
    let mut point = win32::Point { x: 0, y: 0 };
    let mut rect = win32::Rect { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe {
        if win32::GetCursorPos(&mut point) == 0 {
            return false;
        }
        if win32::GetWindowRect(hwnd, &mut rect) == 0 {
            WIDGET_HWND.store(0, Ordering::Relaxed);
            return false;
        }
    }
    let over = point.x >= rect.left
        && point.x < rect.right
        && point.y >= rect.top
        && point.y < rect.bottom;
    over
}

#[cfg(not(windows))]
fn cursor_over_window() -> bool {
    false
}

#[cfg(windows)]
fn lbutton_down() -> bool {
    unsafe { win32::GetAsyncKeyState(0x01) < 0 }
}

#[cfg(not(windows))]
fn lbutton_down() -> bool {
    false
}

const COLLAPSED: (f32, f32) = (48.0, 48.0);
const EXPANDED: (f32, f32) = (280.0, 340.0);
const POLL_SECS: f64 = 5.0;

const PANEL_FIXED_H: f32 = 76.0;
const FEEDBACK_H: f32 = 28.0;
const TAB_H: f32 = 24.0;
const ACTIONS_H: f32 = 64.0;
const BODY_FIXED_H: f32 = TAB_H + ACTIONS_H + 12.0;
const MANAGE_FIXED_H: f32 = 24.0 + 12.0 + 16.0;
const START_FIXED_H: f32 = 24.0 + 30.0 + 12.0 + 24.0;
const EMPTY_H: f32 = 30.0;
const PROJECT_FORM_H: f32 = 170.0;
const AGENT_FORM_H: f32 = 140.0;
const ROW_H: f32 = 38.0;
const ROW_GAP: f32 = 6.0;
const AGENT_H: f32 = 30.0;
const AGENT_GAP: f32 = 4.0;
const ARROW_H: f32 = 24.0;

// Shared graphite + cool-blue palette. Low-chroma surfaces keep status colors meaningful.
const BG: Color = Color { r: 0.035, g: 0.043, b: 0.059, a: 0.985 };
const CARD: Color = Color { r: 0.071, g: 0.086, b: 0.110, a: 1.0 };
const CARD_SOFT: Color = Color { r: 0.105, g: 0.129, b: 0.165, a: 1.0 };
const VIOLET: Color = Color { r: 0.478, g: 0.655, b: 1.0, a: 1.0 };
const VIOLET_LIGHT: Color = Color { r: 0.655, g: 0.780, b: 1.0, a: 1.0 };
const CYAN: Color = Color { r: 0.506, g: 0.788, b: 0.961, a: 1.0 };
const GOLD: Color = Color { r: 0.910, g: 0.741, b: 0.447, a: 1.0 };
const DANGER: Color = Color { r: 0.945, g: 0.545, b: 0.569, a: 1.0 };
const TEXT: Color = Color { r: 0.949, g: 0.961, b: 0.980, a: 1.0 };
const MUTED: Color = Color { r: 0.580, g: 0.635, b: 0.714, a: 1.0 };
const INK: Color = Color { r: 0.035, g: 0.055, b: 0.090, a: 1.0 };

fn title_style() -> TextStyle {
    TextStyle::new(15.5, 750.0)
}
fn sub_style() -> TextStyle {
    TextStyle::new(9.5, 500.0)
}
fn section_style() -> TextStyle {
    TextStyle::new(8.5, 800.0)
}
fn row_style() -> TextStyle {
    TextStyle::new(12.0, 620.0)
}
fn agent_style() -> TextStyle {
    TextStyle::new(10.5, 620.0)
}
fn small_style() -> TextStyle {
    TextStyle::new(9.5, 500.0)
}
fn chip_style() -> TextStyle {
    TextStyle::new(9.0, 650.0)
}
fn btn_style() -> TextStyle {
    TextStyle::new(11.0, 750.0)
}
fn input_style() -> TextStyle {
    TextStyle::new(12.0, 450.0)
}
fn badge_style() -> TextStyle {
    TextStyle::new(15.0, 800.0)
}

fn accent(color: Color, a: f32) -> Color {
    Color { r: color.r, g: color.g, b: color.b, a }
}

fn white(a: f32) -> Color {
    Color { r: 1.0, g: 1.0, b: 1.0, a }
}

#[derive(serde::Deserialize, Clone)]
struct Tool {
    id: String,
    name: String,
    #[serde(default)]
    provider: String,
}

#[derive(serde::Deserialize, Clone)]
struct Project {
    id: String,
    name: String,
    status: String,
    #[serde(default, rename = "aiTools")]
    ai_tools: Vec<Tool>,
}

#[derive(serde::Deserialize)]
struct ListEnvelope<T> {
    success: bool,
    data: Vec<T>,
}

#[derive(serde::Deserialize)]
struct DataEnvelope<T> {
    success: bool,
    data: T,
}

enum Status {
    Loading,
    Ready(Vec<Project>),
    Error(()),
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Active,
    Inactive,
    Agents,
}

struct State {
    latest: Latest<Result<Vec<Project>, String>>,
    status: Status,
    agents: Vec<Tool>,
    agents_loaded: bool,
    expanded: bool,
    anim: f32,
    icon_pos: (i32, i32),
    anchor: Anchor,
    scale: f64,
    grab: Option<(i32, i32)>,
    last_fetch: f64,
    feedback_msg: Option<String>,
    feedback_ok: bool,
    tab: Tab,
    manage_project_id: Option<String>,
    start_view: bool,
    search: TextEdit,
    show_create_project: bool,
    create_project_name: TextEdit,
    create_project_desc: TextEdit,
    create_project_status: String,
    show_create_agent: bool,
    create_agent_name: TextEdit,
    create_agent_provider: TextEdit,
    full_open: bool,
    need_h: f32,
    cur_h: f32,
    settle: u8,
}

impl Default for State {
    fn default() -> Self {
        State {
            latest: Latest::default(),
            status: Status::Loading,
            agents: Vec::new(),
            agents_loaded: false,
            expanded: false,
            anim: 0.0,
            icon_pos: (0, 0),
            anchor: Anchor::TopLeft,
            scale: 1.0,
            grab: None,
            last_fetch: -100.0,
            feedback_msg: None,
            feedback_ok: true,
            tab: Tab::Active,
            manage_project_id: None,
            start_view: false,
            search: TextEdit::new(""),
            show_create_project: false,
            create_project_name: TextEdit::new(""),
            create_project_desc: TextEdit::new(""),
            create_project_status: "paused".into(),
            show_create_agent: false,
            create_agent_name: TextEdit::new(""),
            create_agent_provider: TextEdit::new(""),
            full_open: false,
            need_h: EXPANDED.1,
            cur_h: EXPANDED.1,
            settle: 0,
        }
    }
}

static WINDOW: Mutex<Option<WindowHandle>> = Mutex::new(None);
static INITIAL: Mutex<Option<(i32, i32)>> = Mutex::new(None);

fn window_guard() -> MutexGuard<'static, Option<WindowHandle>> {
    WINDOW.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Clone, Copy, PartialEq)]
enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Anchor {
    fn header_top(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::TopRight)
    }
}

static API_CACHE: Mutex<Option<String>> = Mutex::new(None);

fn api_probe(base: &str) -> bool {
    let Ok(resp) = ureq::get(&format!("{}/projects", base)).call() else {
        return false;
    };
    let Ok(body) = resp.into_string() else {
        return false;
    };
    serde_json::from_str::<ListEnvelope<Project>>(&body)
        .map(|e| e.success)
        .unwrap_or(false)
}

fn api_base() -> String {
    {
        let guard = API_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(base) = guard.as_ref() {
            return base.clone();
        }
    }
    for cand in ["http://127.0.0.1:3001/api", "http://127.0.0.1:3002/api"] {
        if api_probe(cand) {
            *API_CACHE.lock().unwrap_or_else(|p| p.into_inner()) = Some(cand.to_string());
            return cand.to_string();
        }
    }
    "http://127.0.0.1:3001/api".to_string()
}

fn reset_api_cache() {
    *API_CACHE.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

fn fetch_projects(_url: String) -> Result<Vec<Project>, String> {
    let resp = ureq::get(&_url).call().map_err(|e| e.to_string())?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let env: ListEnvelope<Project> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if !env.success {
        return Err("API returned failure".into());
    }
    Ok(env.data)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn is_active(p: &Project) -> bool {
    p.status == "active"
}

fn is_inactive(p: &Project) -> bool {
    matches!(p.status.as_str(), "planned" | "paused")
}

fn is_hidden(p: &Project) -> bool {
    matches!(p.status.as_str(), "completed" | "archived")
}

fn active_projects(s: &State) -> Vec<&Project> {
    let mut list: Vec<&Project> = match &s.status {
        Status::Ready(projects) => projects.iter().filter(|p| is_active(p)).collect(),
        _ => Vec::new(),
    };
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

fn inactive_projects(s: &State) -> Vec<&Project> {
    let mut list: Vec<&Project> = match &s.status {
        Status::Ready(projects) => projects.iter().filter(|p| is_inactive(p)).collect(),
        _ => Vec::new(),
    };
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

fn active_count(s: &State) -> usize {
    active_projects(s).len()
}

fn start_projects(s: &State) -> Vec<&Project> {
    let query = s.search.text.trim().to_lowercase();
    let mut projects: Vec<&Project> = match &s.status {
        Status::Ready(list) => list.iter().filter(|p| !is_hidden(p)).collect(),
        _ => Vec::new(),
    };
    if !query.is_empty() {
        projects.retain(|p| p.name.to_lowercase().contains(&query));
    }
    projects.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    projects
}

fn project_by_id<'a>(s: &'a State, id: &str) -> Option<&'a Project> {
    match &s.status {
        Status::Ready(projects) => projects.iter().find(|p| p.id == id),
        _ => None,
    }
}

fn agent_usage(s: &State, tool_id: &str) -> usize {
    match &s.status {
        Status::Ready(projects) => projects
            .iter()
            .filter(|p| !is_hidden(p))
            .filter(|p| p.ai_tools.iter().any(|t| t.id == tool_id))
            .count(),
        _ => 0,
    }
}

fn short_name(name: &str) -> String {
    let mut out: String = name.chars().take(18).collect();
    if name.chars().count() > 18 {
        out.push('…');
    }
    out
}

fn short_chip(text: &str) -> String {
    let mut out: String = text.chars().take(9).collect();
    if text.chars().count() > 9 {
        out.push('…');
    }
    out
}

fn is_agent_view(s: &State) -> bool {
    s.manage_project_id.is_some() || (s.tab == Tab::Agents && !s.start_view)
}

fn row_metrics(s: &State) -> (f32, f32) {
    if is_agent_view(s) {
        (AGENT_H, AGENT_GAP)
    } else {
        (ROW_H, ROW_GAP)
    }
}

fn rows_h(n: usize, h: f32, gap: f32) -> f32 {
    if n == 0 {
        EMPTY_H
    } else {
        n as f32 * h + (n as f32 - 1.0) * gap
    }
}

fn form_h(s: &State) -> f32 {
    if s.show_create_project {
        PROJECT_FORM_H
    } else if s.show_create_agent {
        AGENT_FORM_H
    } else {
        0.0
    }
}

fn body_fixed_h(s: &State) -> f32 {
    if form_h(s) > 0.0 {
        form_h(s)
    } else if s.manage_project_id.is_some() {
        MANAGE_FIXED_H
    } else if s.start_view {
        START_FIXED_H
    } else {
        BODY_FIXED_H
    }
}

fn list_count(s: &State) -> usize {
    if form_h(s) > 0.0 {
        return 0;
    }
    if s.manage_project_id.is_some() {
        return s.agents.len();
    }
    if s.start_view {
        return start_projects(s).len();
    }
    match s.tab {
        Tab::Active => active_projects(s).len(),
        Tab::Inactive => inactive_projects(s).len(),
        Tab::Agents => {
            if s.agents_loaded {
                s.agents.len()
            } else {
                1
            }
        }
    }
}

fn panel_fixed_h(s: &State) -> f32 {
    PANEL_FIXED_H + if s.feedback_msg.is_some() { FEEDBACK_H } else { 0.0 }
}

fn screen_max_h() -> f32 {
    if let Some(h) = window_guard().as_ref() {
        if let Some(d) = h.display() {
            let scale = d.scale as f32;
            let (_, (_, wh)) = d.work_area();
            return (wh as f32 / scale) - 40.0;
        }
    }
    760.0
}

fn screen_max_w() -> f32 {
    if let Some(h) = window_guard().as_ref() {
        if let Some(d) = h.display() {
            let scale = d.scale as f32;
            let ((_, _), (ww, _)) = d.work_area();
            return (ww as f32 / scale - 40.0).max(280.0);
        }
    }
    EXPANDED.0
}

fn expanded_width() -> f32 {
    EXPANDED.0.min(screen_max_w())
}

fn expanded_limit_h(s: &State) -> f32 {
    if s.full_open {
        screen_max_h()
    } else {
        EXPANDED.1.min(screen_max_h())
    }
}

fn row_fit(s: &State, count: usize) -> (usize, bool) {
    if count == 0 {
        return (0, false);
    }
    let (rh, rg) = row_metrics(s);
    let budget = expanded_limit_h(s) - panel_fixed_h(s) - body_fixed_h(s);
    let mut n = count;
    loop {
        let more = n < count;
        let h = rows_h(n, rh, rg) + if more { ARROW_H } else { 0.0 };
        if h <= budget || n <= 1 {
            return (n, more);
        }
        n -= 1;
    }
}

fn compute_need_h(s: &State) -> f32 {
    let (rh, rg) = row_metrics(s);
    let (n, more) = row_fit(s, list_count(s));
    let rows = if form_h(s) > 0.0 {
        0.0
    } else {
        rows_h(n, rh, rg) + if more { ARROW_H } else { 0.0 }
    };
    panel_fixed_h(s) + body_fixed_h(s) + rows
}

fn compute_anchor(icon_pos: (i32, i32), exp_h: f32) -> Anchor {
    let guard = window_guard();
    let Some(h) = guard.as_ref() else { return Anchor::TopLeft };
    let Some(d) = h.display() else { return Anchor::TopLeft };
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

fn apply_window_geometry(s: &State) {
    let t = ease(s.anim);
    let exp_h = s.cur_h.max(COLLAPSED.1);
    let ex = expanded_width() - COLLAPSED.0;
    let ey = exp_h - COLLAPSED.1;
    let off = match s.anchor {
        Anchor::TopLeft => (0.0, 0.0),
        Anchor::TopRight => (ex, 0.0),
        Anchor::BottomLeft => (0.0, ey),
        Anchor::BottomRight => (ex, ey),
    };
    let size = (lerp(COLLAPSED.0, expanded_width(), t), lerp(COLLAPSED.1, exp_h, t));
    let pos = (
        s.icon_pos.0 - (off.0 * s.scale as f32 * t) as i32,
        s.icon_pos.1 - (off.1 * s.scale as f32 * t) as i32,
    );
    if let Some(h) = window_guard().as_ref() {
        h.resize_instant(size);
        h.set_position(pos);
    }
}

fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let mut changed = false;

    let start_pos = INITIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    if let Some(pos) = start_pos {
        s.icon_pos = pos;
        s.anim = if s.expanded { 1.0 } else { 0.0 };
        apply_window_geometry(s);
        changed = true;
    }

    if let Some(res) = s.latest.take() {
        s.status = match res {
            Ok(projects) => Status::Ready(projects),
            Err(_) => {
                reset_api_cache();
                Status::Error(())
            }
        };
        changed = true;
    }
    if t - s.last_fetch >= POLL_SECS {
        s.latest
            .request(format!("{}/projects", api_base()), fetch_projects);
        s.last_fetch = t;
        changed = true;
    }

    s.need_h = compute_need_h(s);
    if !s.expanded {
        s.cur_h = s.need_h;
    } else {
        let hdiff = s.need_h - s.cur_h;
        if hdiff.abs() > 0.5 {
            s.cur_h += hdiff * 0.25;
            apply_window_geometry(s);
            s.settle = 2;
            changed = true;
            tx.wake_after(Duration::ZERO);
        } else if s.cur_h != s.need_h {
            s.cur_h = s.need_h;
            apply_window_geometry(s);
            s.settle = 2;
            changed = true;
            tx.wake_after(Duration::ZERO);
        }
    }
    let settled = s.settle == 0
        && (s.cur_h - s.need_h).abs() < 0.5
        && ((if s.expanded { 1.0 } else { 0.0 }) - f64::from(s.anim)).abs() < 0.01;
    if settled {
        let over = cursor_over_window();
        let held = lbutton_down();
        if s.expanded && !over && !held {
            set_expanded(s, false, tx);
            changed = true;
        } else if !s.expanded && over && !held {
            set_expanded(s, true, tx);
            s.need_h = compute_need_h(s);
            changed = true;
        }
    }

    if s.settle > 0 {
        s.settle -= 1;
        changed = true;
        tx.wake_after(Duration::from_millis(120));
    }

    let target = if s.expanded { 1.0 } else { 0.0 };
    let diff = target - f64::from(s.anim);
    if diff.abs() > 0.0015 {
        s.anim = (s.anim + diff as f32 * 0.16).clamp(0.0, 1.0);
        apply_window_geometry(s);
        s.settle = 2;
        changed = true;
        tx.wake_after(Duration::ZERO);
    } else if s.anim != target as f32 {
        s.anim = target as f32;
        apply_window_geometry(s);
    }
    // Reduce idle wakeups while keeping hover response responsive.
    tx.wake_after(Duration::from_millis(120));
    changed
}

fn clamp_icon(s: &mut State) {
    let guard = window_guard();
    let Some(h) = guard.as_ref() else { return };
    let Some(d) = h.display() else { return };
    let scale = d.scale as f32;
    let ((wx, wy), (ww, wh)) = d.work_area();
    let iw = (COLLAPSED.0 * scale).round() as i32;
    let ih = (COLLAPSED.1 * scale).round() as i32;
    let max_x = wx + ww as i32 - iw;
    let max_y = wy + wh as i32 - ih;
    s.icon_pos.0 = s.icon_pos.0.clamp(wx, max_x.max(wx));
    s.icon_pos.1 = s.icon_pos.1.clamp(wy, max_y.max(wy));
}

fn drag_window(s: &mut State, d: &mut Drag, _tx: &mut Tx) {
    match d.phase {
        Phase::Down => {
            if let Some(sp) = d.screen_point() {
                s.grab = Some((s.icon_pos.0 - sp.0, s.icon_pos.1 - sp.1));
            }
        }
        Phase::Move => {
            if let (Some(sp), Some((gx, gy))) = (d.screen_point(), s.grab) {
                s.icon_pos = (sp.0 + gx, sp.1 + gy);
                clamp_icon(s);
                if s.expanded {
                    s.anchor = compute_anchor(s.icon_pos, s.cur_h);
                }
                apply_window_geometry(s);
            }
        }
        Phase::Up => {
            s.grab = None;
            clamp_icon(s);
            apply_window_geometry(s);
        }
    }
}

fn set_expanded(s: &mut State, inside: bool, _tx: &mut Tx) {
    if s.expanded == inside {
        return;
    }
    s.expanded = inside;
    if inside {
        s.need_h = compute_need_h(s);
        s.cur_h = s.need_h;
        s.anchor = compute_anchor(s.icon_pos, s.cur_h);
        if let Some(h) = window_guard().as_ref() {
            s.scale = h.placement().map(|p| p.scale).unwrap_or(1.0);
        }
    }
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn api_msg(err: &str) -> String {
    if let Some(idx) = err.find('{') {
        #[derive(serde::Deserialize)]
        struct ApiErr {
            error: String,
        }
        if let Ok(e) = serde_json::from_str::<ApiErr>(&err[idx..]) {
            return e.error;
        }
    }
    err.to_string()
}

fn short_err(err: &str) -> String {
    let msg = api_msg(err);
    let cut: String = msg.chars().take(46).collect();
    if msg.chars().count() > 46 {
        format!("✗ {}…", cut)
    } else {
        format!("✗ {}", cut)
    }
}

fn post_json(path: &str, body: &str) -> Result<String, String> {
    match ureq::post(&format!("{}{}", api_base(), path))
        .set("Content-Type", "application/json")
        .send_string(body)
    {
        Ok(r) => r.into_string().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            Err(format!("HTTP {} {}", code, text))
        }
        Err(e) => Err(e.to_string()),
    }
}

fn put_json(path: &str, body: &str) -> Result<String, String> {
    match ureq::put(&format!("{}{}", api_base(), path))
        .set("Content-Type", "application/json")
        .send_string(body)
    {
        Ok(r) => r.into_string().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            Err(format!("HTTP {} {}", code, text))
        }
        Err(e) => Err(e.to_string()),
    }
}

fn parse_project(body: &str) -> Result<Project, String> {
    let env: DataEnvelope<Project> = serde_json::from_str(body).map_err(|e| e.to_string())?;
    if !env.success {
        return Err("API returned failure".into());
    }
    Ok(env.data)
}

fn parse_tool(body: &str) -> Result<Tool, String> {
    let env: DataEnvelope<Tool> = serde_json::from_str(body).map_err(|e| e.to_string())?;
    if !env.success {
        return Err("API returned failure".into());
    }
    Ok(env.data)
}

fn apply_project(s: &mut State, project: Project) {
    if let Status::Ready(list) = &mut s.status {
        if let Some(existing) = list.iter_mut().find(|p| p.id == project.id) {
            *existing = project;
            return;
        }
        list.push(project);
    } else {
        s.status = Status::Ready(vec![project]);
    }
}

fn upsert_agent(s: &mut State, tool: Tool) {
    if let Some(existing) = s.agents.iter_mut().find(|t| t.id == tool.id) {
        *existing = tool;
    } else {
        s.agents.push(tool);
    }
    s.agents.sort_by_key(|t| t.name.to_lowercase());
}

fn set_project_status(s: &mut State, id: &str, status: &str, verb: &str) {
    let body = format!(r#"{{"status":"{}"}}"#, json_escape(status));
    match put_json(&format!("/projects/{}", id), &body).and_then(|b| parse_project(&b)) {
        Ok(project) => {
            s.feedback_msg = Some(format!("✓ {} · {}", verb, short_name(&project.name)));
            s.feedback_ok = true;
            apply_project(s, project);
            s.last_fetch = -100.0;
        }
        Err(err) => {
            s.feedback_msg = Some(short_err(&err));
            s.feedback_ok = false;
        }
    }
}

fn open_manage(s: &mut State, id: &str) {
    s.manage_project_id = Some(id.to_string());
    s.show_create_project = false;
    s.show_create_agent = false;
    s.feedback_msg = None;
    s.full_open = false;
    refresh_agents(s);
}

fn toggle_agent(s: &mut State, project_id: &str, tool_id: &str) {
    let Some(project) = project_by_id(s, project_id).cloned() else {
        s.feedback_msg = Some("Project no longer available".into());
        s.feedback_ok = false;
        return;
    };
    let mut ids: Vec<String> = project.ai_tools.iter().map(|t| t.id.clone()).collect();
    let was_assigned = ids.iter().any(|id| id == tool_id);
    if was_assigned {
        ids.retain(|id| id != tool_id);
    } else {
        ids.push(tool_id.to_string());
    }
    let payload: Vec<String> = ids
        .iter()
        .map(|id| format!(r#""{}""#, json_escape(id)))
        .collect();
    let body = format!(r#"{{"toolIds":[{}]}}"#, payload.join(","));
    let updated = match put_json(&format!("/projects/{}/tools", project_id), &body)
        .and_then(|b| parse_project(&b))
    {
        Ok(project) => project,
        Err(err) => {
            s.feedback_msg = Some(short_err(&err));
            s.feedback_ok = false;
            return;
        }
    };
    let mut final_project = updated;
    let mut activation_failed = false;
    if !was_assigned && final_project.status != "active" {
        let act = r#"{"status":"active"}"#;
        match put_json(&format!("/projects/{}", project_id), act)
            .and_then(|b| parse_project(&b))
        {
            Ok(project) => final_project = project,
            Err(_) => activation_failed = true,
        }
    }
    let label = short_name(&final_project.name);
    if was_assigned {
        s.feedback_msg = Some(format!("✓ Unassigned · {}", label));
        s.feedback_ok = true;
    } else if activation_failed {
        s.feedback_msg = Some(format!("✗ {}: activation failed", label));
        s.feedback_ok = false;
    } else {
        s.feedback_msg = Some(format!("✓ Assigned · {} active", label));
        s.feedback_ok = true;
    }
    apply_project(s, final_project);
    s.last_fetch = -100.0;
}

fn submit_project(s: &mut State) {
    let name = s.create_project_name.text.trim().to_string();
    if name.is_empty() {
        s.feedback_msg = Some("Enter a project name".into());
        s.feedback_ok = false;
        return;
    }
    let desc = s.create_project_desc.text.trim().to_string();
    let status = s.create_project_status.clone();
    let body = format!(
        r#"{{"name":"{}","description":"{}","status":"{}"}}"#,
        json_escape(&name),
        json_escape(&desc),
        json_escape(&status)
    );
    match post_json("/projects", &body).and_then(|b| parse_project(&b)) {
        Ok(project) => {
            s.tab = if project.status == "active" {
                Tab::Active
            } else {
                Tab::Inactive
            };
            s.feedback_msg = Some(format!("✓ Created · {}", short_name(&project.name)));
            s.feedback_ok = true;
            s.show_create_project = false;
            s.full_open = false;
            s.create_project_name = TextEdit::new("");
            s.create_project_desc = TextEdit::new("");
            s.create_project_status = "paused".into();
            apply_project(s, project);
            s.last_fetch = -100.0;
        }
        Err(err) => {
            s.feedback_msg = Some(short_err(&err));
            s.feedback_ok = false;
        }
    }
}

fn submit_agent(s: &mut State) {
    let name = s.create_agent_name.text.trim().to_string();
    if name.is_empty() {
        s.feedback_msg = Some("Enter an agent name".into());
        s.feedback_ok = false;
        return;
    }
    let provider = s.create_agent_provider.text.trim().to_string();
    let body = format!(
        r#"{{"name":"{}","provider":"{}"}}"#,
        json_escape(&name),
        json_escape(&provider)
    );
    match post_json("/tools", &body).and_then(|b| parse_tool(&b)) {
        Ok(tool) => {
            s.feedback_msg = Some(format!("✓ Agent · {}", short_name(&tool.name)));
            s.feedback_ok = true;
            s.show_create_agent = false;
            s.full_open = false;
            s.create_agent_name = TextEdit::new("");
            s.create_agent_provider = TextEdit::new("");
            s.agents_loaded = true;
            upsert_agent(s, tool);
        }
        Err(err) => {
            s.feedback_msg = Some(short_err(&err));
            s.feedback_ok = false;
        }
    }
}

fn fetch_tools_sync() -> Result<Vec<Tool>, String> {
    let resp = ureq::get(&format!("{}/tools", api_base()))
        .call()
        .map_err(|e| e.to_string())?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let env: ListEnvelope<Tool> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if !env.success {
        return Err("API returned failure".into());
    }
    Ok(env.data)
}

fn refresh_agents(s: &mut State) {
    match fetch_tools_sync() {
        Ok(mut tools) => {
            tools.sort_by_key(|t| t.name.to_lowercase());
            s.agents = tools;
            s.agents_loaded = true;
        }
        Err(err) => {
            if !s.agents_loaded {
                s.feedback_msg = Some(short_err(&err));
                s.feedback_ok = false;
            }
        }
    }
}

fn sync_label(s: &State) -> (&'static str, Color) {
    match &s.status {
        Status::Loading => ("syncing", GOLD),
        Status::Error(_) => ("offline", DANGER),
        Status::Ready(_) => ("synced", CYAN),
    }
}

fn orb(size: f32, draggable: bool) -> El {
    let mut o = el()
        .size(size, size)
        .radius(size / 2.0)
        .gradient(VIOLET, CYAN)
        .border(1.0, white(0.20))
        .center();
    if draggable {
        o = o.cursor(Cursor::Grab).on_drag(drag_window);
    }
    o
}

fn header(s: &State) -> El {
    let (label, tone) = sync_label(s);
    row()
        .w_full()
        .gap(9.0)
        .child(orb(26.0, true))
        .child(
            col()
                .grow(1.0)
                .gap(1.0)
                .child(text("Project Command").font(title_style()).color(TEXT))
                .child(
                    row()
                        .gap(5.0)
                        .center()
                        .child(el().size(5.0, 5.0).radius(2.5).fill(tone))
                        .child(
                            text(format!("{} active · {}", active_count(s), label))
                                .font(sub_style())
                                .color(MUTED),
                        ),
                ),
        )
}

fn tab_pill(label: String, selected: bool, tone: Color, tab: Tab) -> El {
    el()
        .grow(1.0)
        .h(TAB_H)
        .radius(8.0)
        .fill(if selected { accent(tone, 0.16) } else { CARD })
        .border(
            1.0,
            if selected { accent(tone, 0.55) } else { white(0.04) },
        )
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.05))
        .press(white(0.09))
        .child(
            text(label)
                .font(chip_style())
                .color(if selected { tone } else { MUTED }),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            s.feedback_msg = None;
            s.manage_project_id = None;
            s.start_view = false;
            s.show_create_project = false;
            s.show_create_agent = false;
            s.full_open = false;
            s.tab = tab;
            if tab == Tab::Agents {
                refresh_agents(s);
            }
            tx.wake_after(Duration::ZERO);
        })
}

fn tab_row(s: &State) -> El {
    let agents_label = if s.agents_loaded {
        format!("Agents · {}", s.agents.len())
    } else {
        "Agents".to_string()
    };
    row()
        .w_full()
        .gap(5.0)
        .key("tabs")
        .child(tab_pill(
            format!("Active · {}", active_projects(s).len()),
            s.tab == Tab::Active,
            VIOLET,
            Tab::Active,
        ))
        .child(tab_pill(
            format!("Inactive · {}", inactive_projects(s).len()),
            s.tab == Tab::Inactive,
            GOLD,
            Tab::Inactive,
        ))
        .child(tab_pill(agents_label, s.tab == Tab::Agents, CYAN, Tab::Agents))
}

fn project_row(p: &Project) -> El {
    let active = p.status == "active";
    let tone = if active { VIOLET } else { GOLD };
    let label = if active { "Stop" } else { "Start" };
    let next_status = if active { "paused" } else { "active" };
    let verb = if active { "Stopped" } else { "Started" };
    let action_pid = p.id.clone();
    let manage_pid = p.id.clone();

    let mut chips = row().gap(4.0).center();
    if p.ai_tools.is_empty() {
        chips = chips.child(text("no agents").font(small_style()).color(MUTED));
    } else {
        for t in p.ai_tools.iter().take(2) {
            chips = chips.child(
                el()
                    .px(5.0)
                    .py(1.0)
                    .radius(6.0)
                    .fill(accent(CYAN, 0.14))
                    .child(text(short_chip(&t.name)).font(chip_style()).color(CYAN)),
            );
        }
        if p.ai_tools.len() > 2 {
            chips = chips.child(
                text(format!("+{}", p.ai_tools.len() - 2))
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
        .radius(12.0)
        .fill(if active { CARD_SOFT } else { CARD })
        .center()
        .child(
            el()
                .size(7.0, 7.0)
                .radius(3.5)
                .fill(if active { VIOLET } else { MUTED }),
        )
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text(short_name(&p.name)).font(row_style()).color(TEXT))
                .child(chips),
        )
        .child(
            el()
                .size(40.0, 26.0)
                .radius(8.0)
                .fill(accent(tone, 0.16))
                .border(1.0, accent(tone, 0.50))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.10))
                .press(white(0.18))
                .child(
                    text(label)
                        .font(TextStyle::new(8.5, 750.0))
                        .color(tone),
                )
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    set_project_status(s, &action_pid, next_status, verb);
                    tx.wake_after(Duration::ZERO);
                }),
        )
        .child(
            el()
                .size(26.0, 26.0)
                .radius(8.0)
                .fill(accent(CYAN, 0.12))
                .border(1.0, accent(CYAN, 0.40))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.08))
                .press(white(0.14))
                .child(text("AI").font(chip_style()).color(CYAN))
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    open_manage(s, &manage_pid);
                    tx.wake_after(Duration::ZERO);
                }),
        )
}

fn empty_row(msg: &str) -> El {
    row()
        .key("empty")
        .w_full()
        .h(EMPTY_H)
        .center()
        .child(text(msg.to_string()).font(small_style()).color(MUTED))
}

fn empty_message(s: &State) -> &'static str {
    match &s.status {
        Status::Loading => "Loading…",
        Status::Error(_) => "Offline — retrying…",
        Status::Ready(_) => {
            if s.tab == Tab::Active {
                "No active projects"
            } else {
                "Nothing waiting"
            }
        }
    }
}

fn agent_roster_row(s: &State, t: &Tool) -> El {
    let usage = agent_usage(s, &t.id);
    let mut right = text(if usage > 0 {
        format!("{} proj", usage)
    } else {
        "unassigned".to_string()
    })
    .font(chip_style());
    right = right.color(if usage > 0 { CYAN } else { MUTED });

    row()
        .key(format!("a-{}", t.id))
        .w_full()
        .h(AGENT_H)
        .gap(8.0)
        .px(9.0)
        .radius(9.0)
        .fill(CARD)
        .center()
        .child(el().size(7.0, 7.0).radius(3.5).fill(CYAN))
        .child(text(short_name(&t.name)).font(agent_style()).color(TEXT))
        .child(el().grow(1.0))
        .child(right)
}

fn agent_toggle_row(project: &Project, tool: &Tool) -> El {
    let assigned = project.ai_tools.iter().any(|t| t.id == tool.id);
    let pid = project.id.clone();
    let tid = tool.id.clone();
    let provider = if tool.provider.is_empty() {
        "—".to_string()
    } else {
        short_chip(&tool.provider)
    };

    row()
        .key(format!("m-{}", tool.id))
        .w_full()
        .h(AGENT_H)
        .gap(8.0)
        .px(9.0)
        .radius(9.0)
        .fill(if assigned { accent(CYAN, 0.10) } else { CARD })
        .border(
            1.0,
            if assigned { accent(CYAN, 0.30) } else { white(0.03) },
        )
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.04))
        .press(white(0.08))
        .child(
            text(if assigned { "●" } else { "○" })
                .font(chip_style())
                .color(if assigned { CYAN } else { MUTED }),
        )
        .child(text(short_name(&tool.name)).font(agent_style()).color(TEXT))
        .child(el().grow(1.0))
        .child(
            text(provider)
                .font(chip_style())
                .color(if tool.provider.is_empty() { MUTED } else { CYAN }),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            toggle_agent(s, &pid, &tid);
            s.full_open = false;
            tx.wake_after(Duration::ZERO);
        })
}

fn more_arrow(full: bool) -> El {
    row()
        .key("more")
        .w_full()
        .center()
        .child(
            el()
                .px(26.0)
                .py(1.0)
                .radius(8.0)
                .fill(CARD_SOFT)
                .border(1.0, accent(VIOLET, 0.30))
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.06))
                .press(white(0.10))
                .child(
                    text(if full { "▴" } else { "▾" })
                        .font(chip_style())
                        .color(MUTED),
                )
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    s.full_open = !s.full_open;
                    tx.wake_after(Duration::ZERO);
                }),
        )
}

fn list_for_tab(s: &State) -> El {
    let (_, rg) = row_metrics(s);
    let mut list = col().w_full().gap(rg);
    match s.tab {
        Tab::Active | Tab::Inactive => {
            let projects = if s.tab == Tab::Active {
                active_projects(s)
            } else {
                inactive_projects(s)
            };
            if projects.is_empty() {
                list = list.child(empty_row(empty_message(s)));
            } else {
                let (shown, more) = row_fit(s, projects.len());
                for p in projects.iter().take(shown) {
                    list = list.child(project_row(p));
                }
                if more {
                    list = list.child(more_arrow(s.full_open));
                }
            }
        }
        Tab::Agents => {
            if !s.agents_loaded {
                list = list.child(empty_row("Loading agents…"));
            } else if s.agents.is_empty() {
                list = list.child(empty_row("No agents yet"));
            } else {
                let (shown, more) = row_fit(s, s.agents.len());
                for t in s.agents.iter().take(shown) {
                    list = list.child(agent_roster_row(s, t));
                }
                if more {
                    list = list.child(more_arrow(s.full_open));
                }
            }
        }
    }
    list.key("list")
}

fn manage_view(s: &State) -> El {
    let Some(project) = s
        .manage_project_id
        .as_ref()
        .and_then(|id| project_by_id(s, id))
    else {
        return col()
            .w_full()
            .gap(8.0)
            .child(empty_row("Project no longer available"));
    };

    let count = format!("{}/{}", project.ai_tools.len(), s.agents.len());
    let mut rows = col().w_full().gap(AGENT_GAP);
    if !s.agents_loaded {
        rows = rows.child(empty_row("Loading agents…"));
    } else if s.agents.is_empty() {
        rows = rows.child(empty_row("No agents — create one from the Agents tab"));
    } else {
        let (shown, more) = row_fit(s, s.agents.len());
        for t in s.agents.iter().take(shown) {
            rows = rows.child(agent_toggle_row(project, t));
        }
        if more {
            rows = rows.child(more_arrow(s.full_open));
        }
    }

    col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(6.0)
                .center()
                .child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .radius(8.0)
                        .fill(CARD_SOFT)
                        .border(1.0, white(0.06))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.06))
                        .press(white(0.10))
                        .child(text("← Back").font(chip_style()).color(MUTED))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.manage_project_id = None;
                            s.feedback_msg = None;
                            s.full_open = false;
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(el().grow(1.0))
                .child(text(count).font(chip_style()).color(MUTED)),
        )
        .child(
            text(format!("AGENTS · {}", short_name(&project.name)))
                .font(section_style())
                .color(CYAN),
        )
        .child(rows)
}

fn start_view(s: &State) -> El {
    let all = match &s.status {
        Status::Ready(list) => list.iter().filter(|p| !is_hidden(p)).count(),
        _ => 0,
    };
    let projects = start_projects(s);
    let count = if s.search.text.trim().is_empty() {
        format!("{}", all)
    } else {
        format!("{}/{}", projects.len(), all)
    };
    let empty = if all == 0 {
        "No projects to start"
    } else {
        "No matches"
    };

    let mut rows = col().w_full().gap(ROW_GAP);
    if projects.is_empty() {
        rows = rows.child(empty_row(empty));
    } else {
        let (shown, more) = row_fit(s, projects.len());
        for p in projects.iter().take(shown) {
            rows = rows.child(project_row(p));
        }
        if more {
            rows = rows.child(more_arrow(s.full_open));
        }
    }

    col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(6.0)
                .center()
                .child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .radius(8.0)
                        .fill(CARD_SOFT)
                        .border(1.0, white(0.06))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.06))
                        .press(white(0.10))
                        .child(text("← Back").font(chip_style()).color(MUTED))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.start_view = false;
                            s.feedback_msg = None;
                            s.full_open = false;
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(el().grow(1.0))
                .child(text(count).font(chip_style()).color(MUTED)),
        )
        .child(
            text_input(&s.search, input_style())
                .key("start-search")
                .single_line()
                .w_full()
                .px(10.0)
                .py(6.0)
                .radius(10.0)
                .fill(CARD)
                .border(1.0, accent(VIOLET, 0.45))
                .placeholder("Search projects…", accent(MUTED, 0.85))
                .on_edit(|s: &mut State| &mut s.search),
        )
        .child(
            text("START PROJECT · pick one")
                .font(section_style())
                .color(VIOLET_LIGHT),
        )
        .child(rows)
}

fn actions_row() -> El {
    col()
        .w_full()
        .gap(6.0)
        .key("actions")
        .child(
            el()
                .w_full()
                .py(9.0)
                .radius(12.0)
                .gradient(VIOLET, CYAN)
                .center()
                .cursor(Cursor::Pointer)
                .hover(white(0.12))
                .press(white(0.22))
                .child(text("▶ Start Project").font(btn_style()).color(INK))
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    s.start_view = true;
                    s.show_create_project = false;
                    s.show_create_agent = false;
                    s.manage_project_id = None;
                    s.search = TextEdit::new("");
                    s.feedback_msg = None;
                    s.full_open = false;
                    tx.wake_after(Duration::ZERO);
                }),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    el()
                        .grow(1.0)
                        .py(8.0)
                        .radius(12.0)
                        .fill(accent(VIOLET, 0.14))
                        .border(1.0, accent(VIOLET, 0.45))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.07))
                        .press(white(0.12))
                        .child(text("+ Project").font(btn_style()).color(VIOLET_LIGHT))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.start_view = false;
                            s.show_create_project = true;
                            s.show_create_agent = false;
                            s.manage_project_id = None;
                            s.create_project_name = TextEdit::new("");
                            s.create_project_desc = TextEdit::new("");
                            s.create_project_status = "paused".into();
                            s.feedback_msg = None;
                            s.full_open = false;
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el()
                        .grow(1.0)
                        .py(8.0)
                        .radius(12.0)
                        .fill(accent(CYAN, 0.12))
                        .border(1.0, accent(CYAN, 0.40))
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.07))
                        .press(white(0.12))
                        .child(text("✦ Agent").font(btn_style()).color(CYAN))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.start_view = false;
                            s.show_create_agent = true;
                            s.show_create_project = false;
                            s.manage_project_id = None;
                            s.create_agent_name = TextEdit::new("");
                            s.create_agent_provider = TextEdit::new("");
                            s.feedback_msg = None;
                            s.full_open = false;
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}

fn status_chip(label: &'static str, status: &'static str, selected: bool, tone: Color) -> El {
    el()
        .px(10.0)
        .py(4.0)
        .radius(8.0)
        .fill(if selected { accent(tone, 0.18) } else { CARD })
        .border(
            1.0,
            if selected { accent(tone, 0.55) } else { white(0.04) },
        )
        .center()
        .cursor(Cursor::Pointer)
        .hover(white(0.05))
        .press(white(0.09))
        .child(
            text(label)
                .font(chip_style())
                .color(if selected { tone } else { MUTED }),
        )
        .on_press_tx(move |s: &mut State, _tx: &mut Tx| {
            s.create_project_status = status.to_string();
        })
}

fn create_project_form(s: &State) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(text("NEW PROJECT").font(section_style()).color(VIOLET_LIGHT))
        .child(
            text_input(&s.create_project_name, input_style())
                .key("project-name")
                .single_line()
                .w_full()
                .px(10.0)
                .py(8.0)
                .radius(10.0)
                .fill(CARD)
                .border(1.5, accent(VIOLET, 0.80))
                .on_edit(|s: &mut State| &mut s.create_project_name),
        )
        .child(
            text("Description · optional")
                .font(small_style())
                .color(MUTED),
        )
        .child(
            text_input(&s.create_project_desc, input_style())
                .key("project-desc")
                .single_line()
                .w_full()
                .px(10.0)
                .py(8.0)
                .radius(10.0)
                .fill(CARD)
                .border(1.0, accent(VIOLET, 0.35))
                .on_edit(|s: &mut State| &mut s.create_project_desc),
        )
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(status_chip(
                    "Inactive",
                    "paused",
                    s.create_project_status == "paused",
                    GOLD,
                ))
                .child(status_chip(
                    "Active",
                    "active",
                    s.create_project_status == "active",
                    VIOLET,
                )),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    el()
                        .grow(1.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(VIOLET)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.12))
                        .press(white(0.20))
                        .child(text("Create Project").font(btn_style()).color(INK))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            submit_project(s);
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el()
                        .px(14.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(CARD_SOFT)
                        .center()
                        .cursor(Cursor::Pointer)
                        .child(text("Cancel").font(btn_style()).color(MUTED))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.show_create_project = false;
                            s.feedback_msg = None;
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}

fn create_agent_form(s: &State) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(text("NEW AGENT").font(section_style()).color(CYAN))
        .child(
            text_input(&s.create_agent_name, input_style())
                .key("agent-name")
                .single_line()
                .w_full()
                .px(10.0)
                .py(8.0)
                .radius(10.0)
                .fill(CARD)
                .border(1.5, accent(CYAN, 0.80))
                .on_edit(|s: &mut State| &mut s.create_agent_name),
        )
        .child(
            text("Provider · optional")
                .font(small_style())
                .color(MUTED),
        )
        .child(
            text_input(&s.create_agent_provider, input_style())
                .key("agent-provider")
                .single_line()
                .w_full()
                .px(10.0)
                .py(8.0)
                .radius(10.0)
                .fill(CARD)
                .border(1.0, accent(CYAN, 0.35))
                .on_edit(|s: &mut State| &mut s.create_agent_provider),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    el()
                        .grow(1.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(CYAN)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover(white(0.12))
                        .press(white(0.20))
                        .child(text("Create Agent").font(btn_style()).color(INK))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            submit_agent(s);
                            tx.wake_after(Duration::ZERO);
                        }),
                )
                .child(
                    el()
                        .px(14.0)
                        .py(9.0)
                        .radius(12.0)
                        .fill(CARD_SOFT)
                        .center()
                        .cursor(Cursor::Pointer)
                        .child(text("Cancel").font(btn_style()).color(MUTED))
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            s.show_create_agent = false;
                            s.feedback_msg = None;
                            tx.wake_after(Duration::ZERO);
                        }),
                ),
        )
}

fn divider() -> El {
    el()
        .w_full()
        .h(1.0)
        .fill(white(0.06))
}

fn expanded_view(s: &State) -> El {
    let header_top = s.anchor.header_top();

    let feedback = match (&s.feedback_msg, s.feedback_ok) {
        (Some(msg), ok) => {
            let c = if ok { CYAN } else { DANGER };
            row()
                .w_full()
                .py(7.0)
                .radius(10.0)
                .fill(accent(c, 0.12))
                .border(1.0, accent(c, 0.45))
                .center()
                .child(text(msg.as_str()).font(small_style()).color(c))
        }
        _ => row().h(0.0),
    };

    let body = if s.show_create_project {
        create_project_form(s)
    } else if s.show_create_agent {
        create_agent_form(s)
    } else if s.manage_project_id.is_some() {
        manage_view(s)
    } else if s.start_view {
        start_view(s)
    } else {
        col()
            .w_full()
            .gap(8.0)
            .child(tab_row(s))
            .child(list_for_tab(s))
            .child(actions_row())
    };

    let panel = col()
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .radius(18.0)
        .fill(BG)
        .border(1.0, accent(VIOLET, 0.35));

    if header_top {
        panel
            .child(header(s).key("header"))
            .child(divider().key("divider"))
            .child(body.key("body"))
            .child(feedback.key("feedback"))
    } else {
        panel
            .child(feedback.key("feedback"))
            .child(body.key("body"))
            .child(divider().key("divider"))
            .child(header(s).key("header"))
    }
}

fn collapsed_view(s: &State) -> El {
    let count = active_count(s);
    col()
        .w_full()
        .h_full()
        .center()
        .child(
            orb(40.0, true)
                .child(text(count.to_string()).font(badge_style()).color(Color::WHITE)),
        )
}

fn view(s: &State, _cx: &mut Cx<State>) -> El {
    if s.expanded {
        expanded_view(s)
    } else {
        collapsed_view(s)
    }
}

fn initial_position(displays: &[rune::Display]) -> Option<(i32, i32)> {
    let d = displays.iter().find(|d| d.primary).or_else(|| displays.first())?;
    let ((x, y), (w, _h)) = d.work_area();
    let size = COLLAPSED.0 * d.scale as f32;
    Some((x + w as i32 - size as i32 - 24, y + 24))
}

fn main() {
    let mut spec = AppSpec::<State> {
        scenes: &[
            ("expanded", |s: &mut State| s.expanded = true),
            ("demo", |s: &mut State| {
                s.expanded = true;
                s.agents = vec![
                    Tool {
                        id: "t1".into(),
                        name: "Claude".into(),
                        provider: "Anthropic".into(),
                    },
                    Tool {
                        id: "t2".into(),
                        name: "GPT".into(),
                        provider: "OpenAI".into(),
                    },
                    Tool {
                        id: "t3".into(),
                        name: "Gemini".into(),
                        provider: "Google".into(),
                    },
                ];
                s.agents_loaded = true;
                s.status = Status::Ready(vec![
                    Project {
                        id: "1".into(),
                        name: "Payment Migration".into(),
                        status: "active".into(),
                        ai_tools: vec![Tool {
                            id: "t1".into(),
                            name: "Claude".into(),
                            provider: "Anthropic".into(),
                        }],
                    },
                    Project {
                        id: "2".into(),
                        name: "Atlas Redesign".into(),
                        status: "active".into(),
                        ai_tools: vec![
                            Tool {
                                id: "t2".into(),
                                name: "GPT".into(),
                                provider: "OpenAI".into(),
                            },
                            Tool {
                                id: "t3".into(),
                                name: "Gemini".into(),
                                provider: "Google".into(),
                            },
                        ],
                    },
                    Project {
                        id: "3".into(),
                        name: "Docs Rewrite".into(),
                        status: "completed".into(),
                        ai_tools: vec![],
                    },
                    Project {
                        id: "4".into(),
                        name: "QA Automation".into(),
                        status: "paused".into(),
                        ai_tools: vec![Tool {
                            id: "t1".into(),
                            name: "Claude".into(),
                            provider: "Anthropic".into(),
                        }],
                    },
                    Project {
                        id: "5".into(),
                        name: "Beta Site Refresh".into(),
                        status: "planned".into(),
                        ai_tools: vec![],
                    },
                ]);
            }),
        ],
        ..AppSpec::new("Command Center Widget", COLLAPSED, State::default, view)
    };
    spec.setup = Some(|s: &mut State, waker| s.latest.set_waker(waker));
    spec.poll = Some(poll);

    run_windows(move |displays| {
        let start = initial_position(displays);
        if let Some(pos) = start {
            *INITIAL
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(pos);
        }
        let options = WindowOptions {
            transparent: true,
            borderless: true,
            click_through: false,
            always_on_top: true,
            visible: true,
            position: start,
            physical_size: None,
            min_size: Some((0.0, 0.0)),
            max_size: None,
            resizable: false,
        }
        .windows(
            rune::WindowsWindowOptions::default()
                .tool_window(true)
                .skip_taskbar(true),
        );

        vec![WindowSpec::new("widget", spec)
            .configured_options(options)
            .on_created(|window| {
                *window_guard() = Some(window);
            })]
    });
}
