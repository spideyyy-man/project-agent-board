import { useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router-dom';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import ProjectAvatar from '../components/ProjectAvatar';
import StatusBadge from '../components/StatusBadge';
import ToolChip from '../components/ToolChip';
import LiveTimer from '../components/LiveTimer';
import { IconArrowLeft, IconCopy, IconStop } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from '../components/Toast';
import { api } from '../services/api';
import { durationBetween, formatDateTime, pluralize } from '../utils/format';
import type { WorkSession } from '../types';

export default function SessionDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { projects, activeSession, openEndSession } = useWorkspace();
  const { notify } = useToast();
  const [session, setSession] = useState<WorkSession | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!id) return;
    let cancelled = false;
    api.sessions
      .get(id)
      .then((data) => {
        if (!cancelled) {
          setSession(data);
          setError(null);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : 'Failed to load session');
        }
      });
    return () => {
      cancelled = true;
    };
  }, [id, activeSession?.id]);

  if (error) {
    return (
      <div className="page">
        <div className="empty-state">
          <h3>Session not found</h3>
          <p>{error}</p>
          <Button variant="secondary" onClick={() => navigate('/history')}>
            Back to history
          </Button>
        </div>
      </div>
    );
  }

  if (!session) {
    return (
      <div className="page">
        <div className="skeleton skeleton-title" />
        <div className="skeleton skeleton-block" />
      </div>
    );
  }

  const isActive = session.status === 'active';
  const totalTools = session.projects.reduce((sum, project) => sum + project.tools.length, 0);

  function copySession() {
    if (!session) return;
    const lines = [
      `Session: ${formatDateTime(session.startedAt)}`,
      `Duration: ${isActive ? 'In progress' : durationBetween(session.startedAt, session.endedAt)}`,
      `Projects: ${session.projects.map((p) => p.name).join(', ') || 'None'}`,
      `Tools: ${session.projects.flatMap((p) => p.tools.map((t) => t.name)).join(', ') || 'None'}`,
      session.notes ? `Notes: ${session.notes}` : '',
    ].filter(Boolean);
    navigator.clipboard.writeText(lines.join('\n')).then(() => {
      notify('Session summary copied', 'success');
    }).catch(() => {
      notify('Could not access the clipboard. Check browser permissions.', 'error');
    });
  }

  return (
    <div className="page">
      <Link to="/history" className="back-link">
        <IconArrowLeft size={15} /> Session history
      </Link>

      <PageHeader
        title={formatDateTime(session.startedAt)}
        subtitle={
          <span className="detail-subtitle">
            <StatusBadge
              status={session.status}
              label={isActive ? 'In progress' : 'Completed'}
            />
            <span className="detail-category">
              {session.projects.length} {pluralize(session.projects.length, 'project')} ·{' '}
              {totalTools} {pluralize(totalTools, 'tool')} used
            </span>
          </span>
        }
        actions={
          <div className="page-header-actions">
            {!isActive && (
              <Button variant="secondary" onClick={copySession} title="Copy session summary">
                <IconCopy size={16} /> Copy
              </Button>
            )}
            {isActive ? (
              <Button variant="primary" onClick={openEndSession}>
                <IconStop size={16} /> End session
              </Button>
            ) : undefined}
          </div>
        }
      />

      <div className="detail-meta-grid">
        <div className="meta-item">
          <span className="meta-label">Started</span>
          <span className="meta-value">{formatDateTime(session.startedAt)}</span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Ended</span>
          <span className="meta-value">
            {session.endedAt ? formatDateTime(session.endedAt) : 'Still running'}
          </span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Duration</span>
          <span className="meta-value">
            {isActive ? (
              <LiveTimer startedAt={session.startedAt} />
            ) : (
              durationBetween(session.startedAt, session.endedAt)
            )}
          </span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Tools used</span>
          <span className="meta-value">{totalTools}</span>
        </div>
      </div>

      {session.notes && (
        <section className="panel">
          <div className="panel-header">
            <h3>Session notes</h3>
          </div>
          <p className="detail-notes">{session.notes}</p>
        </section>
      )}

      <section className="panel">
        <div className="panel-header">
          <h3>Projects in this session</h3>
        </div>
        {session.projects.length === 0 ? (
          <p className="muted panel-empty">This session had no projects.</p>
        ) : (
          <ol className="session-detail-projects">
            {session.projects.map((project, index) => {
              const liveProject = project.projectId
                ? projects.find((item) => item.id === project.projectId)
                : null;
              return (
                <li key={project.id} className="session-detail-project">
                  <span className="session-detail-index">{index + 1}</span>
                  <ProjectAvatar name={project.name} icon={project.icon} />
                  <div className="session-detail-body">
                    <div className="session-detail-top">
                      {project.projectId ? (
                        <Link to={`/projects/${project.projectId}`} className="session-detail-name">
                          {project.name}
                        </Link>
                      ) : (
                        <span className="session-detail-name">
                          {project.name}
                          <span className="muted small"> (deleted project)</span>
                        </span>
                      )}
                      {project.statusAtEnd ? (
                        <StatusBadge status={project.statusAtEnd} />
                      ) : (
                        <StatusBadge status="active" label="In progress" />
                      )}
                      <span className="session-detail-time">
                        {durationBetween(session.startedAt, session.endedAt)}
                      </span>
                    </div>
                    <div className="chip-row">
                      {project.tools.length === 0 ? (
                        <span className="muted small">No tools used</span>
                      ) : (
                        project.tools.map((tool) => (
                          <ToolChip
                            key={tool.id}
                            name={tool.name}
                            provider={tool.provider}
                            icon={tool.icon}
                          />
                        ))
                      )}
                    </div>
                    {liveProject && liveProject.status !== project.statusAtEnd && (
                      <span className="session-detail-current">
                        Current status: {liveProject.status}
                      </span>
                    )}
                  </div>
                </li>
              );
            })}
          </ol>
        )}
      </section>
    </div>
  );
}
