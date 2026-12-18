import { useCallback, useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router-dom';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import ProjectAvatar from '../components/ProjectAvatar';
import StatusBadge from '../components/StatusBadge';
import ToolChip from '../components/ToolChip';
import ProjectFormModal from '../components/ProjectFormModal';
import ToolPickerModal from '../components/ToolPickerModal';
import ConfirmDialog from '../components/ConfirmDialog';
import { IconArrowLeft, IconPencil, IconPlay, IconTrash, IconLayers } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from '../components/Toast';
import { api, ApiError } from '../services/api';
import { durationBetween, formatDateTime, relativeTime, statusLabel } from '../utils/format';
import type { ProjectDetailData } from '../types';

export default function ProjectDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { projects, tools, loading, refresh } = useWorkspace();
  const { notify } = useToast();
  const [detail, setDetail] = useState<ProjectDetailData | null>(null);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [editOpen, setEditOpen] = useState(false);
  const [toolsOpen, setToolsOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);

  const load = useCallback(async () => {
    if (!id) return;
    try {
      const data = await api.projects.get(id);
      setDetail(data);
      setDetailError(null);
    } catch (error) {
      setDetailError(error instanceof Error ? error.message : 'Failed to load project');
    }
  }, [id]);

  useEffect(() => {
    void load();
  }, [load, projects]);

  const project = detail ?? projects.find((item) => item.id === id) ?? null;

  async function handleDelete() {
    if (!project) return;
    setDeleting(true);
    try {
      await api.projects.delete(project.id);
      await refresh();
      notify('Project deleted', 'success');
      navigate('/projects');
    } catch (error) {
      const message =
        error instanceof ApiError
          ? error.message
          : error instanceof Error
            ? error.message
            : 'Failed to delete project';
      notify(message, 'error');
      setDeleteOpen(false);
    } finally {
      setDeleting(false);
    }
  }

  if (loading && !project) {
    return (
      <div className="page">
        <div className="skeleton skeleton-title" />
        <div className="skeleton skeleton-block" />
      </div>
    );
  }

  if (!project) {
    return (
      <div className="page">
        <div className="empty-state">
          <h3>Project not found</h3>
          <p>{detailError || 'This project may have been deleted.'}</p>
          <Button variant="secondary" onClick={() => navigate('/projects')}>
            Back to projects
          </Button>
        </div>
      </div>
    );
  }

  const sessions = detail?.sessions ?? [];

  return (
    <div className="page">
      <Link to="/projects" className="back-link">
        <IconArrowLeft size={15} /> All projects
      </Link>

      <PageHeader
        left={<ProjectAvatar name={project.name} icon={project.icon} size="lg" />}
        title={project.name}
        subtitle={
          <span className="detail-subtitle">
            <StatusBadge status={project.status} />
            {project.category && <span className="detail-category">{project.category}</span>}
          </span>
        }
        actions={
          <>
            {project.status !== 'archived' && (
              <Button
                variant="primary"
                onClick={() => navigate('/session/start', { state: { prefill: [project.id] } })}
              >
                <IconPlay size={16} /> Start session
              </Button>
            )}
            <Button variant="secondary" onClick={() => setToolsOpen(true)}>
              <IconLayers size={16} /> Tools
            </Button>
            <Button variant="secondary" onClick={() => setEditOpen(true)}>
              <IconPencil size={16} /> Edit
            </Button>
            <Button variant="ghost" onClick={() => setDeleteOpen(true)} aria-label="Delete project">
              <IconTrash size={16} />
            </Button>
          </>
        }
      />

      {project.description && <p className="detail-description">{project.description}</p>}

      <div className="detail-meta-grid">
        <div className="meta-item">
          <span className="meta-label">Directory</span>
          <span className="meta-value mono">{project.directory || 'Not set'}</span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Last worked</span>
          <span className="meta-value">
            {project.lastWorkedAt ? relativeTime(project.lastWorkedAt) : 'Never'}
          </span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Created</span>
          <span className="meta-value">{formatDateTime(project.createdAt)}</span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Sessions</span>
          <span className="meta-value">{sessions.length}</span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Completed sessions</span>
          <span className="meta-value">
            {sessions.filter((s) => s.statusAtEnd === 'completed').length}
          </span>
        </div>
        <div className="meta-item">
          <span className="meta-label">Days since creation</span>
          <span className="meta-value">
            {Math.floor((Date.now() - new Date(project.createdAt).getTime()) / 86400000)}d
          </span>
        </div>
      </div>

      <div className="detail-columns">
        <section className="panel">
          <div className="panel-header">
            <h3>AI Agents & Tools</h3>
            <button className="link-button" onClick={() => setToolsOpen(true)}>
              Manage
            </button>
          </div>
          {project.aiTools.length === 0 ? (
            <p className="muted panel-empty">
              No permanent AI agents assigned. Assign default agents for this project.
            </p>
          ) : (
            <div className="chip-row">
              {project.aiTools.map((tool) => (
                <ToolChip key={tool.id} name={tool.name} provider={tool.provider} icon={tool.icon} />
              ))}
            </div>
          )}
          {project.aiTools.length === 0 && (
            <button
              type="button"
              className="link-button"
              style={{ marginTop: '8px' }}
              onClick={() => setToolsOpen(true)}
            >
              + Add AI Agent
            </button>
          )}
        </section>

        <section className="panel">
          <div className="panel-header">
            <h3>Session history</h3>
            <Link to="/history" className="link-button">
              All sessions
            </Link>
          </div>
          {sessions.length === 0 ? (
            <p className="muted panel-empty">
              This project has not been part of a session yet.
            </p>
          ) : (
            <ul className="history-list">
              {sessions.map((session) => (
                <li key={session.sessionId} className="history-item">
                  <Link to={`/history/${session.sessionId}`} className="history-link">
                    <div className="history-top">
                      <span className="history-date">{formatDateTime(session.startedAt)}</span>
                      {session.statusAtEnd ? (
                        <StatusBadge status={session.statusAtEnd} />
                      ) : (
                        <StatusBadge status={session.status} />
                      )}
                    </div>
                    <div className="history-meta">
                      <span>{durationBetween(session.startedAt, session.endedAt)}</span>
                      {session.tools.length > 0 && (
                        <>
                          <span className="dot-separator" aria-hidden="true" />
                          <span>{session.tools.map((tool) => tool.name).join(', ')}</span>
                        </>
                      )}
                    </div>
                    {session.notes && <p className="history-notes">{session.notes}</p>}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </section>
      </div>

      <p className="muted small detail-footer">
        Status shown as {statusLabel(project.status)}. Archived projects stay available in history.
      </p>

      <ProjectFormModal
        open={editOpen}
        onClose={() => setEditOpen(false)}
        project={project}
        onSaved={() => void load()}
      />
      <ToolPickerModal
        open={toolsOpen}
        title={`Tools for ${project.name}`}
        tools={tools}
        selectedIds={project.aiTools.map((tool) => tool.id)}
        onClose={() => setToolsOpen(false)}
        onApply={async (toolIds) => {
          await api.projects.setTools(project.id, toolIds);
          await refresh();
          await load();
          notify('Project tools updated', 'success');
        }}
      />
      <ConfirmDialog
        open={deleteOpen}
        title="Delete project"
        message={`Delete "${project.name}"? If it appears in session history it cannot be deleted — archive it instead.`}
        confirmLabel="Delete project"
        danger
        loading={deleting}
        onConfirm={handleDelete}
        onCancel={() => setDeleteOpen(false)}
      />
    </div>
  );
}
