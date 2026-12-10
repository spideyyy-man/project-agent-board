import type { ComponentType } from 'react';
import { useEffect } from 'react';
import { Link, NavLink, Route, Routes } from 'react-router-dom';
import { ToastProvider } from './components/Toast';
import { WorkspaceProvider, useWorkspace } from './context/WorkspaceContext';
import EndSessionModal from './components/EndSessionModal';
import LiveTimer from './components/LiveTimer';
import Button from './components/Button';
import {
  IconFolder,
  IconHistory,
  IconOverview,
  IconPlay,
  IconSparkles,
  IconStop,
} from './components/icons';
import Overview from './pages/Overview';
import StartSession from './pages/StartSession';
import Projects from './pages/Projects';
import ProjectDetail from './pages/ProjectDetail';
import Tools from './pages/Tools';
import SessionHistory from './pages/SessionHistory';
import SessionDetail from './pages/SessionDetail';

interface NavItemProps {
  to: string;
  label: string;
  icon: ComponentType<{ size?: number }>;
  badge?: number;
  end?: boolean;
}

function NavItem({ to, label, icon: Icon, badge, end }: NavItemProps) {
  return (
    <NavLink
      to={to}
      end={end}
      className={({ isActive }) => `nav-link ${isActive ? 'active' : ''}`}
    >
      <span className="nav-icon" aria-hidden="true">
        <Icon size={18} />
      </span>
      <span className="nav-label">{label}</span>
      {badge !== undefined && badge > 0 && <span className="nav-badge">{badge}</span>}
    </NavLink>
  );
}

function NotFound() {
  return (
    <div className="page">
      <div className="empty-state">
        <h3>Page not found</h3>
        <p>The page you are looking for does not exist.</p>
        <Link to="/" className="btn btn-secondary btn-md">
          Back to overview
        </Link>
      </div>
    </div>
  );
}

function Shell() {
  const { projects, tools, activeSession, openEndSession } = useWorkspace();

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === '/' && !['INPUT', 'TEXTAREA', 'SELECT'].includes((e.target as HTMLElement).tagName)) {
        e.preventDefault();
        const input = document.querySelector<HTMLInputElement>('.search-input');
        input?.focus();
      }
    }
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  return (
    <div className="app">
      <aside className="sidebar">
        <Link to="/" className="brand">
          <span className="brand-mark" aria-hidden="true">
            ◈
          </span>
          <span className="brand-text">
            Command<span>Center</span>
          </span>
        </Link>

        <nav className="nav-links" aria-label="Primary">
          <NavItem to="/" label="Overview" icon={IconOverview} end />
          <NavItem to="/session/start" label="Start session" icon={IconPlay} />
          <NavItem to="/projects" label="Projects" icon={IconFolder} badge={projects.length} />
          <NavItem to="/tools" label="AI Tools" icon={IconSparkles} badge={tools.length} />
          <NavItem to="/history" label="History" icon={IconHistory} />
        </nav>

        <div className="sidebar-footer">
          {activeSession ? (
            <div className="sidebar-session">
              <span className="live-pill">
                <span className="live-dot" aria-hidden="true" /> Active session
              </span>
              <LiveTimer startedAt={activeSession.startedAt} className="sidebar-session-time" />
              <span className="sidebar-session-meta">
                {activeSession.projects.length}{' '}
                {activeSession.projects.length === 1 ? 'project' : 'projects'} in focus
              </span>
              <Button variant="secondary" size="sm" onClick={openEndSession}>
                <IconStop size={14} /> End session
              </Button>
            </div>
          ) : (
            <div className="sidebar-idle">
              <span className="muted small">No active session</span>
              <Link to="/session/start" className="sidebar-start-link">
                Start one →
              </Link>
            </div>
          )}
        </div>
      </aside>

      <main className="main-content">
        <Routes>
          <Route path="/" element={<Overview />} />
          <Route path="/session/start" element={<StartSession />} />
          <Route path="/projects" element={<Projects />} />
          <Route path="/projects/:id" element={<ProjectDetail />} />
          <Route path="/tools" element={<Tools />} />
          <Route path="/history" element={<SessionHistory />} />
          <Route path="/history/:id" element={<SessionDetail />} />
          <Route path="*" element={<NotFound />} />
        </Routes>
      </main>

      <EndSessionModal />
    </div>
  );
}

export default function App() {
  return (
    <ToastProvider>
      <WorkspaceProvider>
        <Shell />
      </WorkspaceProvider>
    </ToastProvider>
  );
}
