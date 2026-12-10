# Personal Work Command Center

A single-user workspace for tracking the projects you are actively working on, the AI tools you use, and focused work sessions. Everything is manual by design: no agents, orchestration, monitoring, or automatic detection.

## Features

- **Overview** - greeting, live active-session card with timer, project stats, resume list, recent sessions
- **Start Session** - drag projects into a workspace, reorder them, drag AI tools onto project cards, add notes, start
- **Projects** - status filters, search, per-project tools, directory, notes, session history, archive/delete
- **AI Tools** - manual library with provider, category, description, usage counts
- **History** - completed sessions with per-project outcomes and immutable tool/name snapshots
- **End Session** - choose In progress / Pause / Complete per project, add wrap-up notes

One active session at a time. History survives tool renames/deletions and project archives/deletions.

## Stack

- Backend: Node.js, Express, TypeScript, Sequelize, PostgreSQL
- Frontend: React, TypeScript, Vite, React Router, dnd-kit
- No authentication; intended for local single-user use

## Project structure

```
backend/
  src/
    index.ts          # Express entry, /health, /api routes
    config/           # env configuration
    db/               # Sequelize models + ensureIndexes
    routes/           # projects, tools, sessions, overview
    services/         # DTO serialization with snapshots
    types/            # enums and shared types
    utils/            # HttpError + sendError
  sql/001-workcenter.sql
frontend/
  src/
    App.tsx           # sidebar shell + routes
    pages/            # Overview, StartSession, Projects, ProjectDetail,
                      # Tools, SessionHistory, SessionDetail
    components/       # modals, badges, chips, toasts, drag cards
    context/          # WorkspaceProvider
    services/api.ts   # typed API client
    types/
    utils/
docs/PROGRESS.md
```

## Running

Requirements: Node.js 20+, PostgreSQL running locally.

Database defaults (override with env): `project_agent_board` on `localhost:5432`, user/password `postgres`/`postgres`.

```bash
# backend
cd backend
npm install
npm run dev          # http://localhost:3001

# frontend (separate terminal)
cd frontend
npm install
npm run dev          # http://localhost:3000
```

The frontend dev server proxies `/api` to `http://localhost:3001`.

If the database schema is not yet applied:

```bash
psql -h localhost -U postgres -d project_agent_board -f backend/sql/001-workcenter.sql
```

Production build:

```bash
cd backend && npm run build
cd frontend && npm run build
```

## API

Base: `http://localhost:3001/api`

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/overview` | stats, resume projects, recent sessions |
| GET/POST | `/projects` | list / create |
| GET/PATCH/DELETE | `/projects/:id` | detail / update / delete (blocked if in history) |
| PUT | `/projects/:id/tools` | replace attached tools |
| GET/POST | `/tools` | list / create |
| PATCH/DELETE | `/tools/:id` | update / delete |
| POST | `/sessions` | start session `{ notes?, projects: [{ projectId, toolIds }] }` |
| GET | `/sessions` | history |
| GET | `/sessions/active` | active session or `null` |
| GET | `/sessions/:id` | session detail |
| POST | `/sessions/:id/end` | end session `{ notes?, projects: [{ sessionProjectId, status }] }` |

Responses use `{ success: true, data }`; errors use `{ success: false, error, code? }`.

## Verification

See `docs/PROGRESS.md` for the full acceptance run (23 browser checks, 0 failures) and known limitations.
