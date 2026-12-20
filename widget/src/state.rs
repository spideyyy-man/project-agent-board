use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::{Latest, TextEdit, Waker};

use crate::api::{ApiMsg, PollSnapshot};
use crate::geometry::{Anchor, EXPANDED_MAX_H};

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Tool {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub provider: String,
}

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(default, rename = "aiTools")]
    pub ai_tools: Vec<Tool>,
}

#[derive(serde::Deserialize, Clone, Debug)]
pub struct SessionProject {
    pub id: String,
    pub name: String,
}

#[derive(serde::Deserialize, Clone, Debug)]
pub struct ActiveSession {
    pub id: String,
    #[serde(rename = "startedAt")]
    pub started_at: String,
    #[serde(default)]
    pub projects: Vec<SessionProject>,
}

pub enum Status {
    Loading,
    Ready(Vec<Project>),
    Error(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Active,
    Inactive,
    Agents,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Route {
    Home,
    Start,
    Manage(String),
    CreateProject,
    CreateAgent,
}

#[derive(Clone, Debug)]
pub struct Feedback {
    pub msg: String,
    pub ok: bool,
    pub expires_at: Option<f64>,
}

pub struct State {
    pub latest: Latest<(u64, Result<PollSnapshot, String>)>,
    pub waker: Option<Waker>,
    pub msg_tx: Sender<ApiMsg>,
    pub msg_rx: Receiver<ApiMsg>,

    pub status: Status,
    pub agents: Vec<Tool>,
    pub agents_loaded: bool,
    pub active_session: Option<ActiveSession>,

    pub route: Route,
    pub tab: Tab,
    pub confirm_end_session: bool,

    pub expanded: bool,
    pub pinned: bool,
    pub anim: f32,
    pub icon_pos: (i32, i32),
    pub anchor: Anchor,
    pub scale: f64,
    pub grab: Option<(i32, i32)>,
    pub grab_origin: Option<(i32, i32)>,
    pub dragged: bool,

    pub last_clock: f64,
    pub last_fetch: f64,
    pub fail_streak: u32,
    pub hover_enter_at: Option<f64>,
    pub leave_at: Option<f64>,
    pub feedback: Option<Feedback>,

    pub pending_projects: HashSet<String>,
    pub pending_tool_toggles: HashSet<String>,
    pub submitting_form: bool,
    pub session_busy: bool,
    pub mutation_epoch: u64,

    pub search: TextEdit,
    pub create_project_name: TextEdit,
    pub create_project_desc: TextEdit,
    pub create_project_status: String,
    pub create_agent_name: TextEdit,
    pub create_agent_provider: TextEdit,

    pub need_h: f32,
    pub cur_h: f32,
    pub last_geom: Option<((f32, f32), (i32, i32))>,
}

impl Default for State {
    fn default() -> Self {
        let (msg_tx, msg_rx) = mpsc::channel();
        State {
            latest: Latest::default(),
            waker: None,
            msg_tx,
            msg_rx,
            status: Status::Loading,
            agents: Vec::new(),
            agents_loaded: false,
            active_session: None,
            route: Route::Home,
            tab: Tab::Active,
            confirm_end_session: false,
            expanded: false,
            pinned: false,
            anim: 0.0,
            icon_pos: (0, 0),
            anchor: Anchor::TopLeft,
            scale: 1.0,
            grab: None,
            grab_origin: None,
            dragged: false,
            last_clock: 0.0,
            last_fetch: -100.0,
            fail_streak: 0,
            hover_enter_at: None,
            leave_at: None,
            feedback: None,
            pending_projects: HashSet::new(),
            pending_tool_toggles: HashSet::new(),
            submitting_form: false,
            session_busy: false,
            mutation_epoch: 0,
            search: TextEdit::new(""),
            create_project_name: TextEdit::new(""),
            create_project_desc: TextEdit::new(""),
            create_project_status: "planned".into(),
            create_agent_name: TextEdit::new(""),
            create_agent_provider: TextEdit::new(""),
            need_h: EXPANDED_MAX_H,
            cur_h: EXPANDED_MAX_H,
            last_geom: None,
        }
    }
}

impl State {
    pub fn set_feedback(&mut self, msg: impl Into<String>, ok: bool) {
        self.feedback = Some(Feedback {
            msg: msg.into(),
            ok,
            expires_at: None,
        });
    }

    pub fn clear_feedback(&mut self) {
        self.feedback = None;
    }

    pub fn locked_open(&self) -> bool {
        self.pinned || self.route != Route::Home || self.confirm_end_session
    }

    pub fn bump_mutation_epoch(&mut self) {
        self.mutation_epoch = self.mutation_epoch.wrapping_add(1);
        self.latest.cancel();
    }

    pub fn trigger_immediate_refresh(&mut self) {
        self.last_fetch = -100.0;
    }

    pub fn apply_project(&mut self, project: Project) {
        if let Status::Ready(list) = &mut self.status {
            if let Some(existing) = list.iter_mut().find(|p| p.id == project.id) {
                *existing = project;
                return;
            }
            list.push(project);
        } else {
            self.status = Status::Ready(vec![project]);
        }
    }

    pub fn upsert_agent(&mut self, tool: Tool) {
        if let Some(existing) = self.agents.iter_mut().find(|t| t.id == tool.id) {
            *existing = tool;
        } else {
            self.agents.push(tool);
        }
        self.agents.sort_by_key(|t| t.name.to_lowercase());
        self.agents_loaded = true;
    }
}

pub fn is_active(p: &Project) -> bool {
    p.status == "active"
}

pub fn is_inactive(p: &Project) -> bool {
    matches!(p.status.as_str(), "planned" | "paused")
}

pub fn is_hidden(p: &Project) -> bool {
    matches!(p.status.as_str(), "completed" | "archived")
}

pub fn active_projects(s: &State) -> Vec<&Project> {
    let mut list: Vec<&Project> = match &s.status {
        Status::Ready(projects) => projects.iter().filter(|p| is_active(p)).collect(),
        _ => Vec::new(),
    };
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

pub fn inactive_projects(s: &State) -> Vec<&Project> {
    let mut list: Vec<&Project> = match &s.status {
        Status::Ready(projects) => projects.iter().filter(|p| is_inactive(p)).collect(),
        _ => Vec::new(),
    };
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

pub fn active_count(s: &State) -> usize {
    active_projects(s).len()
}

pub fn start_projects(s: &State) -> Vec<&Project> {
    let query = s.search.text.trim().to_lowercase();
    let mut projects: Vec<&Project> = match &s.status {
        Status::Ready(list) => list.iter().filter(|p| !is_hidden(p)).collect(),
        _ => Vec::new(),
    };
    if !query.is_empty() {
        projects.retain(|p| {
            p.name.to_lowercase().contains(&query)
                || p.ai_tools
                    .iter()
                    .any(|t| t.name.to_lowercase().contains(&query))
        });
    }
    // Show inactive (ready to start) first, then active, sorted alphabetically within each group.
    projects.sort_by(|a, b| {
        is_active(a)
            .cmp(&is_active(b))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    projects
}

pub fn project_by_id<'a>(s: &'a State, id: &str) -> Option<&'a Project> {
    match &s.status {
        Status::Ready(projects) => projects.iter().find(|p| p.id == id),
        _ => None,
    }
}

pub fn agent_usage(s: &State, tool_id: &str) -> usize {
    match &s.status {
        Status::Ready(projects) => projects
            .iter()
            .filter(|p| !is_hidden(p))
            .filter(|p| p.ai_tools.iter().any(|t| t.id == tool_id))
            .count(),
        _ => 0,
    }
}

pub fn short_label(name: &str, max_chars: usize) -> String {
    let mut out: String = name.chars().take(max_chars).collect();
    if name.chars().count() > max_chars {
        out.push('…');
    }
    out
}

/// Converts civil date (Y, M, D) to days since 1970-01-01 (Howard Hinnant algorithm).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}

/// Parses an ISO-8601 timestamp (e.g. `2026-12-19T09:15:23.456Z` or `+05:30`) to Unix seconds.
pub fn parse_iso8601_unix_secs(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    let min: i64 = s.get(14..16)?.parse().ok()?;
    let sec: i64 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&min)
        || !(0..=60).contains(&sec)
    {
        return None;
    }
    let mut rest = &s[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(|b| b.is_ascii_digit()).count();
        rest = &after_dot[digits..];
    }
    let tz_offset_secs: i64 = if rest.is_empty() || rest == "Z" || rest == "z" {
        0
    } else if rest.len() >= 6 && (rest.starts_with('+') || rest.starts_with('-')) {
        let sign = if rest.starts_with('-') { -1 } else { 1 };
        let th: i64 = rest.get(1..3)?.parse().ok()?;
        let tm: i64 = rest.get(4..6)?.parse().ok()?;
        sign * (th * 3600 + tm * 60)
    } else {
        0
    };
    let days = days_from_civil(year, month, day);
    Some(days * 86400 + hour * 3600 + min * 60 + sec - tz_offset_secs)
}

pub fn format_elapsed(started_at: &str) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let Some(start) = parse_iso8601_unix_secs(started_at) else {
        return "00:00".to_string();
    };
    format_duration_secs((now - start).max(0) as u64)
}

pub fn format_duration_secs(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iso8601_utc_and_offset() {
        assert_eq!(parse_iso8601_unix_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_iso8601_unix_secs("2026-12-19T10:00:00.123Z"),
            parse_iso8601_unix_secs("2026-12-19T15:30:00+05:30")
        );
        assert_eq!(parse_iso8601_unix_secs("invalid"), None);
    }

    #[test]
    fn formats_session_durations() {
        assert_eq!(format_duration_secs(0), "00:00");
        assert_eq!(format_duration_secs(65), "01:05");
        assert_eq!(format_duration_secs(3661), "1:01:01");
    }

    #[test]
    fn feedback_resets_expiry_on_new_message() {
        let mut s = State::default();
        s.feedback = Some(Feedback {
            msg: "old".into(),
            ok: true,
            expires_at: Some(12.0),
        });
        s.set_feedback("new", true);
        let fb = s.feedback.as_ref().unwrap();
        assert_eq!(fb.msg, "new");
        assert_eq!(fb.expires_at, None);
    }

    #[test]
    fn locked_open_covers_all_interactive_routes() {
        let mut s = State::default();
        assert!(!s.locked_open());
        s.route = Route::Start;
        assert!(s.locked_open());
        s.route = Route::Manage("p1".into());
        assert!(s.locked_open());
        s.route = Route::Home;
        s.confirm_end_session = true;
        assert!(s.locked_open());
        s.confirm_end_session = false;
        s.pinned = true;
        assert!(s.locked_open());
    }
}
