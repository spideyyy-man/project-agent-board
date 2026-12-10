import { useEffect, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import ProjectAvatar from '../components/ProjectAvatar';
import SessionSummary from '../components/SessionSummary';
import LiveTimer from '../components/LiveTimer';
import EmptyState from '../components/EmptyState';
import ProjectFormModal from '../components/ProjectFormModal';
import { IconClock, IconPlay, IconStop } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { api } from '../services/api';
import { greeting, pluralize, relativeTime } from '../utils/format';
import type { OverviewData } from '../types';

export default function Overview() {
  const { projects, activeSession, loading, error, refresh, openEndSession } = useWorkspace();
  const [overview, setOverview] = useState<OverviewData | null>(null);
  const [overviewError, setOverviewError] = useState<string | null>(null);
  const [projectModalOpen, setProjectModalOpen] = useState(false);
  const navigate = useNavigate();

  useEffect(() => {
    let cancelled = false;
    api.overview
      .get()
      .then((data) => {
        if (!cancelled) {
          setOverview(data);
          setOverviewError(null);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setOverviewError(err instanceof Error ? err.message : 'Failed to load overview');
        }
      });
    return () => {
      cancelled = true;
    };
  }, [projects.length, activeSession?.id]);

  const stats = overview?.stats ?? {
    total: projects.length,
    planned: projects.filter((project) => project.status === 'planned').length,
    active: projects.filter((project) => project.status === 'active').length,
    paused: projects.filter((project) => project.status === 'paused').length,
    completed: projects.filter((project) => project.status === 'completed').length,
    archived: projects.filter((project) => project.status === 'archived').length,
  };
  const resumeProjects = overview?.resumeProjects ?? [];
  const recentSessions = overview?.recentSessions ?? [];
  const totalHours = recentSessions.reduce((sum, s) => {
    const start = new Date(s.startedAt).getTime();
    const end = s.endedAt ? new Date(s.endedAt).getTime() : Date.now();
    return sum + (end - start);
  }, 0);
  const totalHoursNum = Math.round(totalHours / 3600000);

  if (loading) {
    return (
      <div className="page">
        <div className="skeleton skeleton-title" />
        <div className="skeleton-row">
          <div className="skeleton skeleton-card" />
          <div className="skeleton skeleton-card" />
          <div className="skeleton skeleton-card" />
        </div>
      </div>
    );
  }

  return (
    <div className="page">
      <PageHeader
        title={`${greeting()}.`}
        subtitle={new Date().toLocaleDateString([], {
          weekday: 'long',
          month: 'long',
          day: 'numeric',
        })}
        actions={
          activeSession ? (
            <Button variant="secondary" onClick={openEndSession}>
              <IconStop size={16} /> End session
            </Button>
          ) : (
            <Button variant="primary" onClick={() => navigate('/session/start')}>
              <IconPlay size={16} /> Start a session
            </Button>
          )
        }
      />

      {(error || overviewError) && (
        <div className="banner banner-error">
          <span>{error || overviewError}</span>
          <button className="link-button" onClick={() => void refresh()}>
            Retry
          </button>
        </div>
      )}

      {activeSession && (
        <section className="active-session-card">
          <div className="active-session-top">
            <span className="live-pill">
              <span className="live-dot" aria-hidden="true" /> Session in progress
            </span>
            <span className="active-session-timer">
              <IconClock size={15} />
              <LiveTimer startedAt={activeSession.startedAt} />
            </span>
          </div>
          <div className="active-session-body">
            <div>
              <h3 className="active-session-title">
                You are working on {activeSession.projects.length}{' '}
                {pluralize(activeSession.projects.length, 'project')}
              </h3>
              <div className="active-session-projects">
                {activeSession.projects.map((project) => {
                  const liveProject = projects.find((item) => item.id === project.projectId);
                  const defaultAgents = liveProject?.aiTools?.map((tool) => tool.name) ?? [];
                  return (
                    <span key={project.id} className="active-project-pill">
                      <ProjectAvatar name={project.name} icon={project.icon} size="sm" />
                      {project.name}{defaultAgents.length > 0 && ` · ${defaultAgents.join(', ')}`}
                    </span>
                  );
                })}
              </div>
            </div>
            <div className="active-session-actions">
              <Button variant="secondary" onClick={() => navigate(`/history/${activeSession.id}`)}>
                View details
              </Button>
              <Button variant="primary" onClick={openEndSession}>
                End session
              </Button>
            </div>
          </div>
        </section>
      )}

      <section className="stats-grid">
        <div className="stat-card stat-card-total">
          <span className="stat-label">Total projects</span>
          <span className="stat-value">{stats.total}</span>
        </div>
        <div className="stat-card stat-card-planned">
          <span className="stat-label">Planned</span>
          <span className="stat-value">{stats.planned}</span>
        </div>
        <div className="stat-card stat-card-active">
          <span className="stat-label">Active</span>
          <span className="stat-value">{stats.active}</span>
        </div>
        <div className="stat-card stat-card-paused">
          <span className="stat-label">Paused</span>
          <span className="stat-value">{stats.paused}</span>
        </div>
        <div className="stat-card stat-card-completed">
          <span className="stat-label">Completed</span>
          <span className="stat-value">{stats.completed}</span>
        </div>
        <div className="stat-card stat-card-hours">
          <span className="stat-label">Hours (recent)</span>
          <span className="stat-value">{totalHoursNum}h</span>
        </div>
      </section>

      {stats.total === 0 ? (
        <EmptyState
          icon="◈"
          title="Your command center is empty"
          message="Create your first project, register the AI tools you use, then start a work session."
          action={
            <div className="inline-actions">
              <Button variant="primary" onClick={() => setProjectModalOpen(true)}>
                Create a project
              </Button>
              <Button variant="secondary" onClick={() => navigate('/tools')}>
                Add an AI tool
              </Button>
            </div>
          }
        />
      ) : (
        <div className="overview-columns">
          <section className="panel">
            <div className="panel-header">
              <h3>Pick up where you left off</h3>
              <Link to="/projects" className="link-button">
                All projects
              </Link>
            </div>
            {resumeProjects.length === 0 ? (
              <p className="muted panel-empty">
                No paused projects. Start a session to move something forward.
              </p>
            ) : (
              <ul className="resume-list">
                {resumeProjects.map((project) => {
                  const defaultAgents = project.aiTools?.map((tool) => tool.name) ?? [];
                  return (
                    <li key={project.id} className="resume-item">
                      <Link to={`/projects/${project.id}`} className="resume-link">
                        <ProjectAvatar name={project.name} icon={project.icon} />
                        <span className="resume-text">
                          <span className="resume-name">{project.name}</span>
                          <span className="resume-meta">
                            {project.category || 'Uncategorized'} · paused{' '}
                            {relativeTime(project.lastWorkedAt || project.updatedAt)}
                          </span>
                          {defaultAgents.length > 0 && (
                            <span className="resume-agents">Agents: {defaultAgents.join(', ')}</span>
                          )}
                        </span>
                      </Link>
                      <Button
                        variant="secondary"
                        size="sm"
                        onClick={() =>
                          navigate('/session/start', { state: { prefill: [project.id] } })
                        }
                      >
                        Resume
                      </Button>
                    </li>
                  );
                })}
              </ul>
            )}
          </section>

          <section className="panel">
            <div className="panel-header">
              <h3>Recent sessions</h3>
              <Link to="/history" className="link-button">
                Full history
              </Link>
            </div>
            {recentSessions.length === 0 ? (
              <p className="muted panel-empty">
                No sessions yet. Your work history will show up here.
              </p>
            ) : (
              <div className="session-list compact">
                {recentSessions.map((session) => (
                  <SessionSummary key={session.id} session={session} />
                ))}
              </div>
            )}
          </section>
        </div>
      )}

      <ProjectFormModal open={projectModalOpen} onClose={() => setProjectModalOpen(false)} />
    </div>
  );
}
