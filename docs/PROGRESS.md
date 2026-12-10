# Personal Work Command Center - Progress Report

## Build Date: 2026-12-04
## Last Verified: 2026-12-10

## What this is

A single-user workspace for tracking active projects, manually registered AI tools, and focused work sessions. No AI orchestration, agents, monitoring, or automatic detection. AI tools are labels only.

## Architecture

```
Project Agent Board/
├── backend/                    # Node.js + Express + TypeScript + PostgreSQL
│   ├── src/
│   │   ├── index.ts            # Server entry (REST only, /health)
│   │   ├── config/             # Environment config
│   │   ├── db/                 # Sequelize connection + models + ensureIndexes
│   │   ├── routes/             # projects, tools, sessions, overview
│   │   ├── services/           # DTO serialization (snapshots)
│   │   ├── types/              # Enums and shared types
│   │   └── utils/http.ts       # HttpError + sendError
│   ├── sql/001-workcenter.sql  # Applied migration
│   └── package.json
├── frontend/                   # React + TypeScript + Vite
│   ├── src/
│   │   ├── App.tsx             # Sidebar shell + routes
│   │   ├── pages/              # Overview, StartSession, Projects, ProjectDetail,
│   │   │                       # Tools, SessionHistory, SessionDetail
│   │   ├── components/         # Modals, badges, chips, toasts, DnD cards
│   │   ├── context/            # WorkspaceProvider (projects/tools/active session)
│   │   ├── services/api.ts     # Typed API client + ApiError
│   │   ├── types/              # Domain types
│   │   └── utils/format.ts     # Date/duration/pluralize helpers
│   └── package.json
└── docs/                       # Documentation
```

## Data model

- `projects` - name, description, icon, category, directory, status (planned/active/paused/completed/archived), notes, lastWorkedAt
- `ai_tools` - name, provider, icon, category, description
- `project_ai_tools` - project ↔ tool attachments (unique pair)
- `work_sessions` - status (active/completed), notes, startedAt, endedAt; partial unique index `work_sessions_single_active` guarantees one active session
- `session_projects` - ordered lineup, projectNameSnapshot, projectIconSnapshot, statusAtEnd (active/paused/completed), FK project SET NULL
- `session_project_ai_tools` - toolNameSnapshot, toolProviderSnapshot, toolIconSnapshot, FK tool SET NULL

History survives tool renames/deletions and project archives/deletions via snapshots.

## API

Base: `http://localhost:3001/api`

- `GET /overview`
- `GET/POST /projects`, `GET/PATCH/DELETE /projects/:id`, `PUT /projects/:id/tools`
- `GET/POST /tools`, `PATCH/DELETE /tools/:id`
- `POST /sessions` `{ notes?, projects: [{ projectId, toolIds }] }`
- `GET /sessions`, `GET /sessions/active`, `GET /sessions/:id`, `POST /sessions/:id/end`

Envelope: `{ success: true, data }` or `{ success: false, error, code? }`.

Rules: one active session (409 `ACTIVE_SESSION_EXISTS`); archived projects cannot start sessions; a project that appears in any session cannot be deleted (archive instead); tool deletion never breaks history.

## Frontend

- Dark-first design system (violet accent, status colors, system fonts, responsive down to 390px, reduced-motion support)
- Overview: greeting, active session card with live timer, stats, resume list, recent sessions
- Start Session: drag projects from library into workspace, reorder by grip, drag tools onto project cards, per-project tool picker fallback, notes, empty/duplicate/locked states
- Projects: status filters, search, cards; detail with tools, notes, session history, edit/archive/delete
- Tools: CRUD with usage counts and snapshot-safe delete messaging
- History: completed/active sessions; detail shows per-project outcomes and tool snapshots
- Global end-session modal with per-project outcome selection and notes

## Verification (2026-12-04)

- Backend `npx tsc --noEmit`: clean
- Frontend `npm run build` (`tsc && vite build`): clean
- Automated browser acceptance run (Playwright + real Chrome, 23 checks, 0 failures):
  - A: create projects through UI
  - B: create tools, attach tool to project through UI
  - C: drag project into workspace, drag second, reject duplicate drop, drag reorder, drag tool onto card, start session with correct order/tools/notes
  - D: end session with per-project statuses + notes, history detail renders snapshots, project statuses updated
  - E: history unchanged after tool rename and project archive
  - F: empty start disabled, refresh keeps active session, second session blocked, tool deletion keeps history, project with history cannot be deleted, keyboard-focusable grips, mobile top-bar layout, no uncaught page errors
- Bugs found and fixed during acceptance: project form `directory: null` rejected by API; workspace droppable registered outside DndContext; missing counts in pluralized labels; toast notification called inside state updater

## Running

```
# backend
cd backend
npm run dev        # http://localhost:3001

# frontend
cd frontend
npm run dev        # http://localhost:3000 (proxies /api to 3001)
```

Database: PostgreSQL `project_agent_board` on localhost (postgres/postgres). Migration applied via `backend/sql/001-workcenter.sql`.

## Known limitations (by design)

- Single user, no authentication
- AI tools are manual labels only; nothing is detected or executed
- Session history is immutable in the UI (no edit/delete of past sessions)
- No pagination (fine for personal scale)
- Frontend still proxies `/ws` in `vite.config.ts` although the server is REST-only (harmless; can be removed)

## Desktop widget (widget/, verified 2026-12-10)

Floating always-on-top orb that shows active project count and expands on hover into a quick panel (tabs: Active / Inactive / Agents; per-project Stop + AI buttons; + Project / + Agent actions; polls the API every 5s and shows "synced" status).

- Stack: Rust + rune (single `src/main.rs`, no Electron/browser); talks to the backend REST API from the API server config.
- Geometry: 46x46 orb (62x85 with rune shadow padding) anchored top-right; expands to 280x380 (296x343 actual). Expand/collapse animate ~360ms; idle CPU ~1s/20s, ~73MB RAM.
- Drag: orb is draggable in both states. Expanded panel drags via the header orb (verified exact cursor tracking). Hover expand/collapse is suppressed while the mouse button is held (`GetAsyncKeyState` guard), so the collapsed badge can be pressed/grab-dragged without the ~80ms hover-expand tick stealing the press.
- Known quirk: if the press lands >~130ms after the cursor enters the collapsed badge, hover-expand wins and the panel opens; drag from the expanded header orb always works. This is the intended trade-off of hover-to-open.
- Release build: `cargo build --release --target-dir target2` (first full build ~57m on this machine due to Defender throttling rustc; incremental rebuild ~1m). Binary: `widget/target2/release/command-center-widget.exe` (~28.7MB). Launch via `widget/run-widget.cmd`.
- Debug instrumentation was fully removed from shipping source; release build compiles warning-free (only pre-existing accesskit patch warnings from cargo).

## Widget redesign (widget/, verified 2026-12-10)

Visual redesign (futuristic premium palette from nodlume.dev/palettes/futuristic: navy `#0B0F1A` background, violet `#8B5CF6` accent, cyan `#22D3EE` info, gold `#F5C76B` secondary, rose `#FB7185` danger) plus a new Start Project flow. All hover/press states now use the rune 0.16+ interaction API (`.hover`/`.press` fills, borders, press_scale).

- Header: "Project Command" title + live status line "● 3 active · synced" (cyan, pulsing dot).
- Tabs: Active · n / Inactive · n / Agents with count badges.
- New "Start Project" view: Back chip + live count (n or filtered/total), search input (case-insensitive name filter, placeholder "Search projects…"), alphabetically sorted Ready projects with gold "Start" and cyan "AI" buttons, empty states ("No projects to start" / "No matches"). Panel height adapts to result count.
- Actions row: full-width gradient "▶ Start Project" CTA; "+ Project" (violet) and "✦ Agent" (cyan) ghost buttons below.
- Agents (manage) view: cyan "AGENTS · project" label, all agent rows with stop buttons and provider badges (e.g. "Anthropic" cyan chip), more-arrow (▼) expands the panel to show all agents up to screen height − 40 (full_open mode).
- Collapsed orb unchanged (46×46, "3" badge), still draggable; expanded panel drag via header orb.

Verification (screenshots + debug-instrumented build, then clean release):

- Expansion: park cursor over orb → rect grows to (1062,24,1358,408); move away → clean collapse. Root cause hunt for an earlier "expansion not working" scare concluded no bug: a human was concurrently using the mouse (log showed cursor positions away from the parked spot, `held` toggling), which also explains collapses during scripted tests.
- Start view: CTA click opens it; typing "wid" filtered 41 projects → 1 ("Widget Flow Verify"), count "1/41", panel shrank to fit; Back chip returned to default view (need_h 219→345).
- AI button opened manage view for Alpha App: "AGENTS · Alpha App", "0/10" running, 10 agent rows (ah777-*, hamza-*, Hyatt claude, open-code, Spideyy claude, Widget Test) with stop buttons and Anthropic badges.
- More-arrow (▼) expanded the panel to 512px tall showing all 10 agents (no arrow when complete).
- API liveness: backend serves on `http://127.0.0.1:3002/api/projects` (3001 down); widget probes both 3001 and 3002 with the `/api` prefix and renders 3 active projects (Alpha App, Atlas Redesign, Payment Migration) out of 45 total.
- Final clean build: `cargo build --release --target-dir target2` 1m07s incremental, instrumentation removed, smoke-tested hover-expand + full panel render.
- Interactions tested via scripted SetCursorPos/mouse_event require tight bursts (user mouse activity can steal the pointer and auto-collapse the panel — by design).
