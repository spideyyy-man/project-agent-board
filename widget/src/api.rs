use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde_json::json;

use crate::state::{
    ActiveSession, Project, Route, State, Status, Tab, Tool, active_projects, project_by_id,
    short_label,
};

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

pub struct PollSnapshot {
    pub projects: Vec<Project>,
    pub tools: Option<Vec<Tool>>,
    pub active_session: Option<Option<ActiveSession>>,
}

pub enum ApiMsg {
    ProjectStatus {
        project_id: String,
        verb: String,
        result: Result<Project, String>,
    },
    ToggleTool {
        key: String,
        was_assigned: bool,
        tool_name: String,
        result: Result<Project, String>,
    },
    ProjectCreated {
        result: Result<Project, String>,
    },
    AgentCreated {
        result: Result<Tool, String>,
    },
    SessionStarted {
        result: Result<ActiveSession, String>,
    },
    SessionEnded {
        outcome: &'static str,
        result: Result<(), String>,
    },
}

static HTTP_AGENT: OnceLock<ureq::Agent> = OnceLock::new();
static API_CACHE: Mutex<Option<String>> = Mutex::new(None);

fn agent() -> &'static ureq::Agent {
    HTTP_AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_millis(800))
            .timeout_read(Duration::from_secs(4))
            .timeout_write(Duration::from_secs(4))
            .build()
    })
}

pub fn reset_api_cache() {
    *API_CACHE.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

fn health_ok(origin: &str) -> bool {
    let url = format!("{}/health", origin.trim_end_matches('/'));
    let Ok(resp) = agent().get(&url).call() else {
        return false;
    };
    resp.status() == 200
}

/// Discovers the backend `/api` base URL. MUST ONLY be called from background worker threads.
fn api_base_bg() -> String {
    if let Ok(env_url) = std::env::var("AGENT_BOARD_API_URL") {
        let trimmed = env_url.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    {
        let guard = API_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(base) = guard.as_ref() {
            return base.clone();
        }
    }
    for origin in ["http://127.0.0.1:3001", "http://127.0.0.1:3002"] {
        if health_ok(origin) {
            let base = format!("{}/api", origin);
            *API_CACHE.lock().unwrap_or_else(|p| p.into_inner()) = Some(base.clone());
            return base;
        }
    }
    "http://127.0.0.1:3001/api".to_string()
}

fn get_string(url: &str) -> Result<String, String> {
    match agent().get(url).call() {
        Ok(r) => r.into_string().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            Err(format!("HTTP {} {}", code, text))
        }
        Err(e) => Err(e.to_string()),
    }
}

fn post_json_bg(path: &str, body: &serde_json::Value) -> Result<String, String> {
    let url = format!("{}{}", api_base_bg(), path);
    match agent()
        .post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
    {
        Ok(r) => r.into_string().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            Err(format!("HTTP {} {}", code, text))
        }
        Err(e) => {
            reset_api_cache();
            Err(e.to_string())
        }
    }
}

fn put_json_bg(path: &str, body: &serde_json::Value) -> Result<String, String> {
    let url = format!("{}{}", api_base_bg(), path);
    match agent()
        .put(&url)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
    {
        Ok(r) => r.into_string().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            Err(format!("HTTP {} {}", code, text))
        }
        Err(e) => {
            reset_api_cache();
            Err(e.to_string())
        }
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

fn parse_session(body: &str) -> Result<ActiveSession, String> {
    let env: DataEnvelope<ActiveSession> = serde_json::from_str(body).map_err(|e| e.to_string())?;
    if !env.success {
        return Err("API returned failure".into());
    }
    Ok(env.data)
}

/// Fetches projects, tools, and active session in one background task.
pub fn fetch_snapshot_bg(epoch: u64) -> (u64, Result<PollSnapshot, String>) {
    let base = api_base_bg();
    let proj_body = match get_string(&format!("{}/projects", base)) {
        Ok(b) => b,
        Err(e) => {
            reset_api_cache();
            return (epoch, Err(e));
        }
    };
    let projects = match serde_json::from_str::<ListEnvelope<Project>>(&proj_body) {
        Ok(env) if env.success => env.data,
        Ok(_) => return (epoch, Err("API returned failure".into())),
        Err(e) => return (epoch, Err(e.to_string())),
    };

    let tools = get_string(&format!("{}/tools", base))
        .ok()
        .and_then(|b| serde_json::from_str::<ListEnvelope<Tool>>(&b).ok())
        .filter(|e| e.success)
        .map(|mut e| {
            e.data.sort_by_key(|t| t.name.to_lowercase());
            e.data
        });

    let active_session = get_string(&format!("{}/sessions/active", base))
        .ok()
        .and_then(|b| serde_json::from_str::<DataEnvelope<Option<ActiveSession>>>(&b).ok())
        .filter(|e| e.success)
        .map(|e| e.data);

    (
        epoch,
        Ok(PollSnapshot {
            projects,
            tools,
            active_session,
        }),
    )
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
    if err.contains("Connection refused") || err.contains("os error 10061") {
        return "Backend offline".into();
    }
    if err.contains("timed out") || err.contains("TimedOut") {
        return "Request timed out".into();
    }
    err.to_string()
}

pub fn short_err(err: &str) -> String {
    let msg = api_msg(err);
    let cut: String = msg.chars().take(42).collect();
    if msg.chars().count() > 42 {
        format!("✗ {}…", cut)
    } else {
        format!("✗ {}", cut)
    }
}

fn spawn_bg(s: &State, work: impl FnOnce() -> ApiMsg + Send + 'static) {
    let ch = s.msg_tx.clone();
    let waker = s.waker.clone();
    std::thread::spawn(move || {
        let msg = work();
        let _ = ch.send(msg);
        if let Some(w) = waker {
            w();
        }
    });
}

pub fn spawn_set_project_status(s: &mut State, id: &str, status: &str, verb: &str) {
    if s.pending_projects.contains(id) {
        return;
    }
    s.pending_projects.insert(id.to_string());
    s.bump_mutation_epoch();

    let pid = id.to_string();
    let status = status.to_string();
    let verb = verb.to_string();
    spawn_bg(s, move || {
        let body = json!({ "status": status });
        let result =
            put_json_bg(&format!("/projects/{}", pid), &body).and_then(|b| parse_project(&b));
        ApiMsg::ProjectStatus {
            project_id: pid,
            verb,
            result,
        }
    });
}

pub fn spawn_toggle_tool(s: &mut State, project_id: &str, tool_id: &str) {
    let toggle_key = format!("{}:{}", project_id, tool_id);
    if s.pending_tool_toggles.contains(&toggle_key) {
        return;
    }
    let Some(project) = project_by_id(s, project_id).cloned() else {
        s.set_feedback("Project no longer available", false);
        return;
    };
    let tool_name = s
        .agents
        .iter()
        .find(|t| t.id == tool_id)
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Agent".into());

    let mut ids: Vec<String> = project.ai_tools.iter().map(|t| t.id.clone()).collect();
    let was_assigned = ids.iter().any(|id| id == tool_id);
    if was_assigned {
        ids.retain(|id| id != tool_id);
    } else {
        ids.push(tool_id.to_string());
    }

    s.pending_tool_toggles.insert(toggle_key.clone());
    s.bump_mutation_epoch();

    let pid = project_id.to_string();
    spawn_bg(s, move || {
        let body = json!({ "toolIds": ids });
        let result =
            put_json_bg(&format!("/projects/{}/tools", pid), &body).and_then(|b| parse_project(&b));
        ApiMsg::ToggleTool {
            key: toggle_key,
            was_assigned,
            tool_name,
            result,
        }
    });
}

pub fn spawn_create_project(s: &mut State) {
    if s.submitting_form {
        return;
    }
    let name = s.create_project_name.text.trim().to_string();
    if name.is_empty() {
        s.set_feedback("Enter a project name", false);
        return;
    }
    let desc = s.create_project_desc.text.trim().to_string();
    let status = s.create_project_status.clone();

    s.submitting_form = true;
    s.bump_mutation_epoch();

    spawn_bg(s, move || {
        let body = json!({
            "name": name,
            "description": desc,
            "status": status,
        });
        let result = post_json_bg("/projects", &body).and_then(|b| parse_project(&b));
        ApiMsg::ProjectCreated { result }
    });
}

pub fn spawn_create_agent(s: &mut State) {
    if s.submitting_form {
        return;
    }
    let name = s.create_agent_name.text.trim().to_string();
    if name.is_empty() {
        s.set_feedback("Enter an agent name", false);
        return;
    }
    let provider = s.create_agent_provider.text.trim().to_string();

    s.submitting_form = true;
    s.bump_mutation_epoch();

    spawn_bg(s, move || {
        let body = json!({
            "name": name,
            "provider": provider,
        });
        let result = post_json_bg("/tools", &body).and_then(|b| parse_tool(&b));
        ApiMsg::AgentCreated { result }
    });
}

pub fn spawn_start_session(s: &mut State) {
    if s.session_busy || s.active_session.is_some() {
        return;
    }
    let projects: Vec<serde_json::Value> = active_projects(s)
        .into_iter()
        .map(|p| {
            let tool_ids: Vec<&str> = p.ai_tools.iter().map(|t| t.id.as_str()).collect();
            json!({
                "projectId": p.id,
                "toolIds": tool_ids,
            })
        })
        .collect();
    if projects.is_empty() {
        s.set_feedback("Activate a project first", false);
        return;
    }

    s.session_busy = true;
    s.bump_mutation_epoch();

    spawn_bg(s, move || {
        let body = json!({ "projects": projects });
        let result = post_json_bg("/sessions", &body).and_then(|b| parse_session(&b));
        ApiMsg::SessionStarted { result }
    });
}

pub fn spawn_end_session(s: &mut State, end_status: &'static str, outcome: &'static str) {
    if s.session_busy {
        return;
    }
    let Some(session) = s.active_session.clone() else {
        s.confirm_end_session = false;
        return;
    };

    s.session_busy = true;
    s.confirm_end_session = false;
    s.bump_mutation_epoch();

    let sid = session.id;
    let projects: Vec<serde_json::Value> = session
        .projects
        .iter()
        .map(|sp| {
            json!({
                "sessionProjectId": sp.id,
                "status": end_status,
            })
        })
        .collect();

    spawn_bg(s, move || {
        let body = json!({ "projects": projects });
        let result = post_json_bg(&format!("/sessions/{}/end", sid), &body).map(|_| ());
        ApiMsg::SessionEnded { outcome, result }
    });
}

pub fn apply_api_msg(s: &mut State, msg: ApiMsg) {
    match msg {
        ApiMsg::ProjectStatus {
            project_id,
            verb,
            result,
        } => {
            s.pending_projects.remove(&project_id);
            match result {
                Ok(project) => {
                    s.set_feedback(
                        format!("✓ {} · {}", verb, short_label(&project.name, 22)),
                        true,
                    );
                    s.apply_project(project);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
        ApiMsg::ToggleTool {
            key,
            was_assigned,
            tool_name,
            result,
        } => {
            s.pending_tool_toggles.remove(&key);
            match result {
                Ok(project) => {
                    let verb = if was_assigned { "Removed" } else { "Assigned" };
                    s.set_feedback(format!("✓ {} {}", verb, short_label(&tool_name, 18)), true);
                    s.apply_project(project);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
        ApiMsg::ProjectCreated { result } => {
            s.submitting_form = false;
            match result {
                Ok(project) => {
                    s.tab = if project.status == "active" {
                        Tab::Active
                    } else {
                        Tab::Inactive
                    };
                    s.set_feedback(
                        format!("✓ Created · {}", short_label(&project.name, 20)),
                        true,
                    );
                    s.route = Route::Home;
                    s.create_project_name = rune::TextEdit::new("");
                    s.create_project_desc = rune::TextEdit::new("");
                    s.create_project_status = "planned".into();
                    s.apply_project(project);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
        ApiMsg::AgentCreated { result } => {
            s.submitting_form = false;
            match result {
                Ok(tool) => {
                    s.set_feedback(format!("✓ Agent · {}", short_label(&tool.name, 20)), true);
                    s.route = Route::Home;
                    s.tab = Tab::Agents;
                    s.create_agent_name = rune::TextEdit::new("");
                    s.create_agent_provider = rune::TextEdit::new("");
                    s.upsert_agent(tool);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
        ApiMsg::SessionStarted { result } => {
            s.session_busy = false;
            match result {
                Ok(session) => {
                    let count = session.projects.len();
                    s.active_session = Some(session);
                    s.set_feedback(format!("✓ Session started ({} proj)", count), true);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
        ApiMsg::SessionEnded { outcome, result } => {
            s.session_busy = false;
            match result {
                Ok(()) => {
                    s.active_session = None;
                    s.set_feedback(format!("✓ Session ended · {}", outcome), true);
                    s.trigger_immediate_refresh();
                }
                Err(err) => s.set_feedback(short_err(&err), false),
            }
        }
    }
}

pub fn apply_poll_snapshot(s: &mut State, epoch: u64, res: Result<PollSnapshot, String>) {
    if epoch != s.mutation_epoch {
        return;
    }
    match res {
        Ok(snap) => {
            s.fail_streak = 0;
            s.status = Status::Ready(snap.projects);
            if let Some(tools) = snap.tools {
                s.agents = tools;
                s.agents_loaded = true;
            }
            if let Some(session_opt) = snap.active_session {
                if session_opt.is_none() {
                    s.confirm_end_session = false;
                }
                s.active_session = session_opt;
            }
        }
        Err(err) => {
            s.fail_streak = s.fail_streak.saturating_add(1);
            s.status = Status::Error(api_msg(&err));
        }
    }
}
