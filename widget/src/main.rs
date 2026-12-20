#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod geometry;
mod persistence;
mod platform;
mod state;
mod theme;
mod ui;

use std::time::Duration;

use rune::{AppSpec, Tx, WindowOptions, WindowSpec, run_windows};

use crate::api::{apply_api_msg, apply_poll_snapshot, fetch_snapshot_bg};
use crate::geometry::{
    COLLAPSED, ENTER_DELAY_SECS, FEEDBACK_SECS, LEAVE_GRACE_SECS, POLL_SECS, RETRY_FAST_SECS,
    apply_window_geometry, compute_need_h, initial_position, set_expanded, sync_scale,
};
use crate::persistence::save_pos;
use crate::platform::{INITIAL, cursor_over_window, lbutton_down, window_guard};
use crate::state::{ActiveSession, Project, Route, SessionProject, State, Status, Tab, Tool};

const INSTANCE_ID: &str = "dev.spideyy.project-agent-board.widget";

fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    let dt = if s.last_clock > 0.0 {
        (t - s.last_clock).clamp(0.001, 0.1)
    } else {
        1.0 / 60.0
    };
    s.last_clock = t;

    let start_pos = INITIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    if let Some(pos) = start_pos {
        s.icon_pos = pos;
        sync_scale(s);
        s.anim = if s.expanded { 1.0 } else { 0.0 };
        apply_window_geometry(s);
        changed = true;
    }

    // Drain completed background mutations.
    while let Ok(msg) = s.msg_rx.try_recv() {
        apply_api_msg(s, msg);
        changed = true;
    }

    // Drain latest background snapshot poll.
    if let Some((epoch, res)) = s.latest.take() {
        apply_poll_snapshot(s, epoch, res);
        changed = true;
    }

    // Periodic non-blocking snapshot refresh (fast retry while starting up or offline).
    let interval = if matches!(s.status, Status::Loading | Status::Error(_)) && s.fail_streak < 5 {
        RETRY_FAST_SECS
    } else {
        POLL_SECS
    };
    if t - s.last_fetch >= interval && !s.latest.is_pending() {
        let epoch = s.mutation_epoch;
        s.latest.request(epoch, fetch_snapshot_bg);
        s.last_fetch = t;
    }

    // Auto-clear feedback toast cleanly; new toasts arrive with expires_at = None.
    if let Some(fb) = &mut s.feedback {
        match fb.expires_at {
            None => {
                fb.expires_at = Some(t + FEEDBACK_SECS);
            }
            Some(until) if t >= until => {
                s.feedback = None;
                changed = true;
            }
            _ => {}
        }
    }

    // Smooth dt-based height convergence while expanded.
    s.need_h = compute_need_h(s);
    let mut animating = false;
    if !s.expanded {
        s.cur_h = s.need_h;
    } else {
        let hdiff = s.need_h - s.cur_h;
        if hdiff.abs() > 0.5 {
            let alpha = 1.0 - (-20.0 * dt as f32).exp();
            s.cur_h += hdiff * alpha;
            apply_window_geometry(s);
            animating = true;
            changed = true;
        } else if (s.cur_h - s.need_h).abs() > f32::EPSILON {
            s.cur_h = s.need_h;
            apply_window_geometry(s);
            changed = true;
        }
    }

    // Smooth dt-based expand/collapse animation.
    let target = if s.expanded { 1.0_f32 } else { 0.0_f32 };
    let diff = target - s.anim;
    if diff.abs() > 0.004 {
        let alpha = 1.0 - (-18.0 * dt as f32).exp();
        s.anim = (s.anim + diff * alpha).clamp(0.0, 1.0);
        apply_window_geometry(s);
        animating = true;
        changed = true;
    } else if s.anim != target {
        s.anim = target;
        apply_window_geometry(s);
        changed = true;
    }

    // Hover-to-expand (with drag-safe enter delay) and leave-to-collapse (with grace delay).
    let settled = !animating && s.grab.is_none();
    if settled {
        let over = cursor_over_window();
        let held = lbutton_down();
        let locked = s.locked_open() || tx.text_focused();

        if s.expanded {
            s.hover_enter_at = None;
            if over || held || locked {
                s.leave_at = None;
            } else if let Some(since) = s.leave_at {
                if t - since >= LEAVE_GRACE_SECS {
                    set_expanded(s, false, tx);
                    changed = true;
                }
            } else {
                s.leave_at = Some(t);
            }
        } else {
            s.leave_at = None;
            if over && !held {
                if let Some(since) = s.hover_enter_at {
                    if t - since >= ENTER_DELAY_SECS {
                        set_expanded(s, true, tx);
                        changed = true;
                    }
                } else {
                    s.hover_enter_at = Some(t);
                }
            } else {
                s.hover_enter_at = None;
            }
        }
    }

    // Keep live session timer ticking every second while expanded.
    if s.expanded && s.active_session.is_some() {
        changed = true;
    }

    // Smart wakeup cadence: 0ms during animation, fast while hover/leave timing, calm when idle.
    let wake = if animating {
        Duration::ZERO
    } else if s.hover_enter_at.is_some() || s.leave_at.is_some() {
        Duration::from_millis(30)
    } else if s.expanded && !(s.locked_open() || tx.text_focused()) {
        Duration::from_millis(60)
    } else if s.expanded && (s.active_session.is_some() || s.feedback.is_some()) {
        Duration::from_millis(500)
    } else if !s.expanded {
        Duration::from_millis(160)
    } else {
        Duration::from_millis(500)
    };
    tx.wake_after(wake);

    changed
}

fn demo_populate(s: &mut State) {
    s.expanded = true;
    s.anim = 1.0;
    s.agents = vec![
        Tool {
            id: "t1".into(),
            name: "Claude Code".into(),
            provider: "Anthropic".into(),
        },
        Tool {
            id: "t2".into(),
            name: "Codex".into(),
            provider: "OpenAI".into(),
        },
        Tool {
            id: "t3".into(),
            name: "Gemini".into(),
            provider: "Google".into(),
        },
        Tool {
            id: "t4".into(),
            name: "Antigravity".into(),
            provider: "Google".into(),
        },
    ];
    s.agents_loaded = true;
    s.status = Status::Ready(vec![
        Project {
            id: "1".into(),
            name: "Project Agent Board".into(),
            status: "active".into(),
            ai_tools: vec![s.agents[0].clone(), s.agents[3].clone()],
        },
        Project {
            id: "2".into(),
            name: "Quick Launcher Native Desktop Bar".into(),
            status: "active".into(),
            ai_tools: vec![
                s.agents[1].clone(),
                s.agents[2].clone(),
                s.agents[3].clone(),
            ],
        },
        Project {
            id: "3".into(),
            name: "DeviceOS Core".into(),
            status: "paused".into(),
            ai_tools: vec![s.agents[0].clone()],
        },
        Project {
            id: "4".into(),
            name: "Budget App Mobile".into(),
            status: "planned".into(),
            ai_tools: vec![],
        },
        Project {
            id: "5".into(),
            name: "Docs Rewrite".into(),
            status: "completed".into(),
            ai_tools: vec![],
        },
    ]);
}

fn main() {
    if !rune::is_headless() && !rune::single_instance(INSTANCE_ID) {
        return;
    }

    let mut spec = AppSpec::<State> {
        scenes: &[
            ("collapsed", |s: &mut State| {
                demo_populate(s);
                s.expanded = false;
                s.anim = 0.0;
            }),
            ("demo", |s: &mut State| {
                demo_populate(s);
            }),
            ("live-session", |s: &mut State| {
                demo_populate(s);
                s.pinned = true;
                s.active_session = Some(ActiveSession {
                    id: "sess-1".into(),
                    started_at: "2026-12-19T09:10:00Z".into(),
                    projects: vec![
                        SessionProject {
                            id: "sp-1".into(),
                            name: "Project Agent Board".into(),
                        },
                        SessionProject {
                            id: "sp-2".into(),
                            name: "Quick Launcher Native Desktop Bar".into(),
                        },
                    ],
                });
            }),
            ("inactive", |s: &mut State| {
                demo_populate(s);
                s.tab = Tab::Inactive;
            }),
            ("agents", |s: &mut State| {
                demo_populate(s);
                s.tab = Tab::Agents;
            }),
            ("manage", |s: &mut State| {
                demo_populate(s);
                s.route = Route::Manage("1".into());
            }),
            ("start", |s: &mut State| {
                demo_populate(s);
                s.route = Route::Start;
            }),
            ("create-project", |s: &mut State| {
                demo_populate(s);
                s.route = Route::CreateProject;
            }),
            ("offline", |s: &mut State| {
                s.expanded = true;
                s.anim = 1.0;
                s.status = Status::Error("Backend offline".into());
            }),
        ],
        ..AppSpec::new("Agent Board Widget", COLLAPSED, State::default, ui::view)
    };
    spec.setup = Some(|s: &mut State, waker| {
        s.latest.set_waker(waker.clone());
        s.waker = Some(waker);
    });
    spec.poll = Some(poll);
    spec.on_key = Some(ui::handle_key);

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

        vec![
            WindowSpec::new("widget", spec)
                .configured_options(options)
                .on_created(|window| {
                    *window_guard() = Some(window);
                })
                .on_reopen(|s, _, tx| {
                    s.pinned = true;
                    set_expanded(s, true, tx);
                    if let Some(h) = window_guard().as_ref() {
                        h.raise();
                    }
                    true
                })
                .on_quit(|s, _| {
                    save_pos(s.icon_pos);
                }),
        ]
    });
}

#[cfg(test)]
mod visual_qa {
    use super::*;
    use crate::geometry::EXPANDED_W;
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
    use rune::{Env, Runtime};

    fn render_scene(
        gpu: &Gpu,
        renderer: &mut Renderer,
        shots_dir: Option<&std::path::Path>,
        name: &str,
        mut state: State,
    ) {
        let scale = 2.0_f32;
        let (w, h) = if state.expanded {
            state.anim = 1.0;
            let h = compute_need_h(&state);
            state.need_h = h;
            state.cur_h = h;
            (EXPANDED_W, h)
        } else {
            state.anim = 0.0;
            COLLAPSED
        };

        let mut rt = Runtime::new(state, ui::view, (w, h), Env::new(true, scale));
        rt.transparent = true;
        rt.frame(0.0);

        if let Some(dir) = shots_dir {
            let wp = (w * scale).round() as u32;
            let hp = (h * scale).round() as u32;
            let target = Offscreen::new(&gpu.device, wp, hp);
            renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
            let rgba = target.read(&gpu.device);
            assert_eq!(rgba.len(), (wp * hp * 4) as usize);
            write_png(&dir.join(format!("{}.png", name)), wp, hp, &rgba).expect("write scene png");
        }
    }

    #[test]
    fn renders_all_widget_scenes_cleanly() {
        let shots_dir = std::env::var_os("WIDGET_SHOTS_DIR").map(std::path::PathBuf::from);
        let gpu = Gpu::headless();
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);

        let scenes: Vec<(&str, Box<dyn FnOnce(&mut State)>)> = vec![
            (
                "01-collapsed",
                Box::new(|s| {
                    demo_populate(s);
                    s.expanded = false;
                }),
            ),
            ("02-home-active", Box::new(demo_populate)),
            (
                "03-live-session",
                Box::new(|s| {
                    demo_populate(s);
                    s.pinned = true;
                    s.active_session = Some(ActiveSession {
                        id: "sess-1".into(),
                        started_at: "2026-12-19T09:10:00Z".into(),
                        projects: vec![
                            SessionProject {
                                id: "sp-1".into(),
                                name: "Project Agent Board".into(),
                            },
                            SessionProject {
                                id: "sp-2".into(),
                                name: "Quick Launcher Native Desktop Bar".into(),
                            },
                        ],
                    });
                    s.set_feedback("✓ Started · Project Agent Board", true);
                }),
            ),
            (
                "04-session-end-confirm",
                Box::new(|s| {
                    demo_populate(s);
                    s.pinned = true;
                    s.confirm_end_session = true;
                    s.active_session = Some(ActiveSession {
                        id: "sess-1".into(),
                        started_at: "2026-12-19T09:10:00Z".into(),
                        projects: vec![SessionProject {
                            id: "sp-1".into(),
                            name: "Project Agent Board".into(),
                        }],
                    });
                }),
            ),
            (
                "05-inactive",
                Box::new(|s| {
                    demo_populate(s);
                    s.tab = Tab::Inactive;
                }),
            ),
            (
                "06-agents",
                Box::new(|s| {
                    demo_populate(s);
                    s.tab = Tab::Agents;
                }),
            ),
            (
                "07-manage",
                Box::new(|s| {
                    demo_populate(s);
                    s.route = Route::Manage("1".into());
                }),
            ),
            (
                "08-manage-missing",
                Box::new(|s| {
                    demo_populate(s);
                    s.route = Route::Manage("deleted-id".into());
                }),
            ),
            (
                "09-start-search",
                Box::new(|s| {
                    demo_populate(s);
                    s.route = Route::Start;
                }),
            ),
            (
                "10-create-project",
                Box::new(|s| {
                    demo_populate(s);
                    s.route = Route::CreateProject;
                }),
            ),
            (
                "11-create-agent",
                Box::new(|s| {
                    demo_populate(s);
                    s.route = Route::CreateAgent;
                }),
            ),
            (
                "12-offline",
                Box::new(|s| {
                    s.expanded = true;
                    s.status = Status::Error("Backend offline".into());
                }),
            ),
            (
                "13-scrollable-long-list",
                Box::new(|s| {
                    demo_populate(s);
                    if let Status::Ready(list) = &mut s.status {
                        for i in 6..=11 {
                            list.push(Project {
                                id: i.to_string(),
                                name: format!("Active Initiative #{} — Platform Core", i),
                                status: "active".into(),
                                ai_tools: vec![s.agents[i % s.agents.len()].clone()],
                            });
                        }
                    }
                }),
            ),
            (
                "14-collapsed-live",
                Box::new(|s| {
                    demo_populate(s);
                    s.expanded = false;
                    s.active_session = Some(ActiveSession {
                        id: "sess-1".into(),
                        started_at: "2026-12-19T09:10:00Z".into(),
                        projects: vec![SessionProject {
                            id: "sp-1".into(),
                            name: "Project Agent Board".into(),
                        }],
                    });
                }),
            ),
        ];

        for (name, setup) in scenes {
            let mut state = State::default();
            setup(&mut state);
            render_scene(&gpu, &mut renderer, shots_dir.as_deref(), name, state);
        }
    }
}
