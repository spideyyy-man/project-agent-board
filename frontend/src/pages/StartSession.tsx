import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useLocation, useNavigate } from 'react-router-dom';
import {
  DndContext,
  DragOverlay,
  KeyboardSensor,
  PointerSensor,
  closestCenter,
  useDraggable,
  useDroppable,
  useSensor,
  useSensors,
  type DragCancelEvent,
  type DragEndEvent,
  type DragOverEvent,
  type DragStartEvent,
} from '@dnd-kit/core';
import {
  SortableContext,
  arrayMove,
  sortableKeyboardCoordinates,
  useSortable,
  verticalListSortingStrategy,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import ProjectAvatar from '../components/ProjectAvatar';
import ToolChip from '../components/ToolChip';
import ToolPickerModal from '../components/ToolPickerModal';
import EmptyState from '../components/EmptyState';
import LiveTimer from '../components/LiveTimer';
import {
  IconCheck,
  IconGrip,
  IconPlay,
  IconPlus,
  IconSearch,
  IconStop,
  IconTrash,
  IconX,
} from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from '../components/Toast';
import { api, ApiError } from '../services/api';
import { pluralize } from '../utils/format';
import type { AITool, Project } from '../types';

interface SessionItem {
  projectId: string;
  toolIds: string[];
}

interface LibraryCardProps {
  project: Project;
  added: boolean;
  onAdd: () => void;
}

function LibraryCard({ project, added, onAdd }: LibraryCardProps) {
  const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({
    id: `lib:${project.id}`,
    data: { type: 'library-project', projectId: project.id },
  });

  return (
    <div
      ref={setNodeRef}
      className={`library-card ${added ? 'is-added' : ''} ${isDragging ? 'is-dragging' : ''}`}
      style={transform ? { transform: CSS.Translate.toString(transform) } : undefined}
    >
      <button
        type="button"
        className="drag-handle"
        {...listeners}
        {...attributes}
        aria-label={`Drag ${project.name} into the session`}
      >
        <IconGrip size={14} />
      </button>
      <ProjectAvatar name={project.name} icon={project.icon} size="sm" />
      <div className="library-card-info">
        <span className="library-card-name">{project.name}</span>
        <span className="library-card-meta">
          {project.category || 'Uncategorized'} ·{' '}
          {project.aiTools.length > 0 ? `${project.aiTools.length} tools` : 'no tools'}
        </span>
      </div>
      <button
        type="button"
        className={`icon-button ${added ? 'is-added' : ''}`}
        onClick={onAdd}
        disabled={added}
        aria-label={added ? `${project.name} already added` : `Add ${project.name} to session`}
      >
        {added ? <IconCheck size={15} /> : <IconPlus size={15} />}
      </button>
    </div>
  );
}

interface TrayToolProps {
  tool: AITool;
}

function TrayTool({ tool }: TrayToolProps) {
  const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({
    id: `tool:${tool.id}`,
    data: { type: 'tool', toolId: tool.id },
  });

  return (
    <div
      ref={setNodeRef}
      className={`tray-tool ${isDragging ? 'is-dragging' : ''}`}
      style={transform ? { transform: CSS.Translate.toString(transform) } : undefined}
      {...listeners}
      {...attributes}
      aria-label="Drag onto a project card"
    >
      <span className="tray-tool-icon" aria-hidden="true">
        {tool.icon || '✦'}
      </span>
      <span className="tray-tool-name">{tool.name}</span>
      {tool.provider && <span className="tray-tool-provider">{tool.provider}</span>}
    </div>
  );
}

interface SessionCardProps {
  project: Project;
  toolIds: string[];
  toolsById: Map<string, AITool>;
  onRemoveProject: () => void;
  onRemoveTool: (toolId: string) => void;
  onPickTools: () => void;
}

function SessionCard({
  project,
  toolIds,
  toolsById,
  onRemoveProject,
  onRemoveTool,
  onPickTools,
}: SessionCardProps) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging, isOver } = useSortable({
    id: `sp:${project.id}`,
    data: { type: 'session-project', projectId: project.id },
  });

  const attached = toolIds
    .map((toolId) => toolsById.get(toolId))
    .filter((tool): tool is AITool => Boolean(tool));

  return (
    <div
      ref={setNodeRef}
      className={`session-project-card ${isDragging ? 'is-dragging' : ''} ${
        isOver ? 'drop-target' : ''
      }`}
      style={{ transform: CSS.Transform.toString(transform), transition }}
    >
      <button
        type="button"
        className="drag-handle"
        {...listeners}
        {...attributes}
        aria-label={`Reorder ${project.name}`}
      >
        <IconGrip size={14} />
      </button>
      <ProjectAvatar name={project.name} icon={project.icon} />
      <div className="session-card-body">
        <div className="session-card-top">
          <span className="session-card-name">{project.name}</span>
          <span className="session-card-category">{project.category || 'Uncategorized'}</span>
          <button
            type="button"
            className="icon-button"
            onClick={onRemoveProject}
            aria-label={`Remove ${project.name} from session`}
          >
            <IconX size={15} />
          </button>
        </div>
        <div className="chip-row">
          {attached.map((tool) => (
            <ToolChip
              key={tool.id}
              name={tool.name}
              provider={tool.provider}
              icon={tool.icon}
              onRemove={() => onRemoveTool(tool.id)}
            />
          ))}
          <button type="button" className="add-tool-button" onClick={onPickTools} aria-label="Add tool to session">
            <IconPlus size={12} /> Tool
          </button>
        </div>
      </div>
    </div>
  );
}

function WorkspacePanel({ children }: { children: ReactNode }) {
  const { setNodeRef, isOver } = useDroppable({ id: 'workspace' });
  return (
    <section
      ref={setNodeRef}
      className={`builder-panel builder-workspace ${isOver ? 'is-over' : ''}`}
    >
      {children}
    </section>
  );
}

export default function StartSession() {
  const {
    projects,
    tools,
    activeSession,
    loading,
    refresh,
    openEndSession,
  } = useWorkspace();
  const { notify } = useToast();
  const navigate = useNavigate();
  const location = useLocation();

  const [items, setItems] = useState<SessionItem[]>([]);
  const [notes, setNotes] = useState('');
  const [libraryQuery, setLibraryQuery] = useState('');
  const [toolQuery, setToolQuery] = useState('');
  const [activeDragId, setActiveDragId] = useState<string | null>(null);
  const [dragOverProjectId, setDragOverProjectId] = useState<string | null>(null);
  const [pickerFor, setPickerFor] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const prefillAppliedForLocation = useRef<string | null>(null);
  const hasUnsavedWorkRef = useRef(false);
  hasUnsavedWorkRef.current = items.length > 0 || notes.trim().length > 0;

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates })
  );

  useEffect(() => {
    const handler = (e: BeforeUnloadEvent) => {
      if (!hasUnsavedWorkRef.current) return;
      e.preventDefault();
      e.returnValue = '';
    };
    window.addEventListener('beforeunload', handler);
    return () => window.removeEventListener('beforeunload', handler);
  }, []);

  const projectById = useMemo(() => new Map(projects.map((project) => [project.id, project])), [projects]);
  const toolById = useMemo(() => new Map(tools.map((tool) => [tool.id, tool])), [tools]);
  const availableProjects = useMemo(
    () => projects.filter((project) => project.status !== 'archived'),
    [projects]
  );

  useEffect(() => {
    if (loading || prefillAppliedForLocation.current === location.key) return;
    const state = location.state as { prefill?: string[] } | null;
    const prefill = state?.prefill ?? [];
    if (prefill.length === 0) return;
    prefillAppliedForLocation.current = location.key;
    setItems((prev) => {
      const next = [...prev];
      for (const projectId of prefill) {
        const project = projectById.get(projectId);
        if (!project || project.status === 'archived') continue;
        if (next.some((item) => item.projectId === projectId)) continue;
        next.push({ projectId, toolIds: project.aiTools.map((tool) => tool.id) });
      }
      return next;
    });
  }, [loading, location.state, projectById]);

  const filteredProjects = useMemo(() => {
    const term = libraryQuery.trim().toLowerCase();
    if (!term) return availableProjects;
    return availableProjects.filter(
      (project) =>
        project.name.toLowerCase().includes(term) ||
        project.category.toLowerCase().includes(term)
    );
  }, [availableProjects, libraryQuery]);

  const filteredTools = useMemo(() => {
    const term = toolQuery.trim().toLowerCase();
    if (!term) return tools;
    return tools.filter(
      (tool) =>
        tool.name.toLowerCase().includes(term) ||
        tool.provider.toLowerCase().includes(term) ||
        tool.category.toLowerCase().includes(term)
    );
  }, [tools, toolQuery]);

  function addProject(projectId: string) {
    const project = projectById.get(projectId);
    if (!project) return;
    if (project.status === 'archived') {
      notify('Archived projects cannot be added', 'error');
      return;
    }
    if (items.some((item) => item.projectId === projectId)) {
      notify('Already in this session', 'info');
      return;
    }
    // Use project's permanent AI tool defaults as initial assignment
    const defaultToolIds = project.aiTools?.map((tool) => tool.id) ?? [];
    setItems((prev) => {
      if (prev.some((item) => item.projectId === projectId)) return prev;
      return [...prev, { projectId, toolIds: defaultToolIds }];
    });
  }

  function attachTool(projectId: string, toolId: string) {
    const item = items.find((entry) => entry.projectId === projectId);
    if (item?.toolIds.includes(toolId)) {
      notify('Tool already attached', 'info');
      return;
    }
    setItems((prev) =>
      prev.map((entry) => {
        if (entry.projectId !== projectId) return entry;
        if (entry.toolIds.includes(toolId)) return entry;
        return { ...entry, toolIds: [...entry.toolIds, toolId] };
      })
    );
  }

  function removeTool(projectId: string, toolId: string) {
    setItems((prev) =>
      prev.map((item) =>
        item.projectId === projectId
          ? { ...item, toolIds: item.toolIds.filter((id) => id !== toolId) }
          : item
      )
    );
  }

  function removeProject(projectId: string) {
    setItems((prev) => prev.filter((item) => item.projectId !== projectId));
  }

  function removeAllProjects() {
    if (items.length === 0) return;
    if (!confirm('Clear all projects from this session?')) return;
    setItems([]);
    notify('Workspace cleared', 'info');
  }

  function handleDragStart(event: DragStartEvent) {
    setActiveDragId(String(event.active.id));
  }

  function handleDragOver(event: DragOverEvent) {
    const { over } = event;
    if (!over) {
      setDragOverProjectId(null);
      return;
    }
    const overId = String(over.id);
    if (overId.startsWith('sp:')) {
      setDragOverProjectId(overId.slice(3));
    } else {
      setDragOverProjectId(null);
    }
  }

  function handleDragCancel(_event: DragCancelEvent) {
    setActiveDragId(null);
    setDragOverProjectId(null);
  }

  function handleDragEnd(event: DragEndEvent) {
    const { active, over } = event;
    const activeId = String(active.id);
    setActiveDragId(null);
    setDragOverProjectId(null);
    if (!over) return;
    const overId = String(over.id);

    if (activeId.startsWith('lib:')) {
      if (overId === 'workspace' || overId.startsWith('sp:')) {
        addProject(activeId.slice(4));
      }
      return;
    }

    if (activeId.startsWith('tool:')) {
      if (overId.startsWith('sp:')) {
        attachTool(overId.slice(3), activeId.slice(5));
      } else if (overId === 'workspace' && items.length === 1) {
        attachTool(items[0].projectId, activeId.slice(5));
      } else if (overId === 'workspace') {
        notify('Drop the tool onto a project card', 'info');
      }
      return;
    }

    if (activeId.startsWith('sp:')) {
      const from = items.findIndex((item) => `sp:${item.projectId}` === activeId);
      if (from < 0) return;
      if (overId === 'workspace') {
        setItems((prev) => {
          const moved = prev[from];
          const rest = prev.filter((_, index) => index !== from);
          return [...rest, moved];
        });
        return;
      }
      if (overId.startsWith('sp:')) {
        const to = items.findIndex((item) => `sp:${item.projectId}` === overId);
        if (to >= 0 && to !== from) {
          setItems((prev) => arrayMove(prev, from, to));
        }
      }
    }
  }

  async function handleStart() {
    if (items.length === 0) {
      notify('Add at least one project to start', 'error');
      return;
    }
    setPending(true);
    try {
      await api.sessions.start({
        notes: notes.trim(),
        projects: items.map((item) => ({ projectId: item.projectId, toolIds: item.toolIds })),
      });
      await refresh();
      notify('Session started', 'success');
      navigate('/');
    } catch (error) {
      if (error instanceof ApiError && error.code === 'ACTIVE_SESSION_EXISTS') {
        await refresh();
      }
      notify(error instanceof Error ? error.message : 'Failed to start session', 'error');
    } finally {
      setPending(false);
    }
  }

  const draggingProject = activeDragId?.startsWith('lib:')
    ? projectById.get(activeDragId.slice(4))
    : activeDragId?.startsWith('sp:')
      ? projectById.get(activeDragId.slice(3))
      : null;
  const draggingTool = activeDragId?.startsWith('tool:')
    ? toolById.get(activeDragId.slice(5))
    : null;
  const pickerProject = pickerFor ? projectById.get(pickerFor) : null;
  const pickerItem = items.find((item) => item.projectId === pickerFor);
  const totalTools = items.reduce((sum, item) => sum + item.toolIds.length, 0);

  if (activeSession) {
    return (
      <div className="page">
        <PageHeader
          title="Start a session"
          subtitle="Build a focused lineup of projects and tools"
        />
        <div className="panel session-lock">
          <span className="live-pill">
            <span className="live-dot" aria-hidden="true" /> Session in progress
          </span>
          <h3>You already have an active session</h3>
          <p className="muted">
            Started <LiveTimer startedAt={activeSession.startedAt} /> ago with{' '}
            {activeSession.projects.length} {pluralize(activeSession.projects.length, 'project')}. End
            it before starting a new one.
          </p>
          <div className="inline-actions">
            <Button variant="secondary" onClick={() => navigate(`/history/${activeSession.id}`)}>
              View session
            </Button>
            <Button variant="primary" onClick={openEndSession}>
              <IconStop size={16} /> End session
            </Button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="page page-builder">
      <PageHeader
        title="Start a session"
        subtitle="Drag projects into the workspace, attach tools, then begin."
        actions={
          <Button variant="secondary" onClick={() => navigate('/projects')}>
            Manage projects
          </Button>
        }
      />

        <DndContext
        sensors={sensors}
        collisionDetection={closestCenter}
        onDragStart={handleDragStart}
        onDragOver={handleDragOver}
        onDragEnd={handleDragEnd}
        onDragCancel={handleDragCancel}
      >
        <div className="builder">
          <aside className="builder-panel">
            <div className="builder-panel-header">
              <h3>Your projects</h3>
              <span className="count-badge">{availableProjects.length}</span>
            </div>
            <div className="search-field">
              <IconSearch size={15} />
              <input
                className="input search-input"
                value={libraryQuery}
                onChange={(event) => setLibraryQuery(event.target.value)}
                placeholder="Search projects..."
                aria-label="Search projects"
              />
            </div>
            {loading ? (
              <div className="skeleton skeleton-row" />
            ) : availableProjects.length === 0 ? (
              <EmptyState
                icon="◇"
                message="No projects available. Create one first."
                action={
                  <Button variant="secondary" size="sm" onClick={() => navigate('/projects')}>
                    Go to projects
                  </Button>
                }
              />
            ) : (
              <div className="library-list">
                {filteredProjects.map((project) => (
                  <LibraryCard
                    key={project.id}
                    project={project}
                    added={items.some((item) => item.projectId === project.id)}
                    onAdd={() => addProject(project.id)}
                  />
                ))}
                {filteredProjects.length === 0 && (
                  <p className="muted small">No projects match.</p>
                )}
              </div>
            )}
          </aside>

          <WorkspacePanel>
            <div className="builder-panel-header">
              <h3>Session workspace</h3>
              <span className="builder-panel-actions">
                {items.length > 0 && (
                  <button
                    type="button"
                    className="link-button"
                    onClick={removeAllProjects}
                    title="Clear all projects"
                  >
                    <IconTrash size={13} /> Clear all
                  </button>
                )}
                <span className="count-badge">
                  {items.length} {items.length === 1 ? 'project' : 'projects'} · {totalTools} tools
                </span>
              </span>
            </div>

            {items.length === 0 ? (
              <div className="workspace-empty">
                <div className="workspace-empty-icon" aria-hidden="true">
                  ⤓
                </div>
                <h4>Drop projects here</h4>
                <p className="muted">
                  Drag a project from the left, or press its + button. Then drag tools onto the
                  project cards.
                </p>
              </div>
            ) : (
              <SortableContext
                items={items.map((item) => `sp:${item.projectId}`)}
                strategy={verticalListSortingStrategy}
              >
                <div className="session-project-list">
                  {items.map((item) => {
                    const project = projectById.get(item.projectId);
                    if (!project) return null;
                    return (
                      <SessionCard
                        key={project.id}
                        project={project}
                        toolIds={item.toolIds}
                        toolsById={toolById}
                      onRemoveProject={() => removeProject(project.id)}
                      onRemoveTool={(toolId) => removeTool(project.id, toolId)}
                      onPickTools={() => setPickerFor(project.id)}
                      />
                    );
                  })}
                </div>
              </SortableContext>
            )}

            <div className="builder-notes">
              <label htmlFor="session-notes">Session notes (optional)</label>
              <textarea
                id="session-notes"
                className="input textarea"
                rows={2}
                value={notes}
                onChange={(event) => setNotes(event.target.value)}
                placeholder="What do you plan to focus on?"
              />
            </div>

            <div className="builder-footer">
              <span className="muted small builder-hint">
                Press Tab to focus a grip, Arrow keys to move, Space to drop.
              </span>
              <Button
                variant="primary"
                onClick={handleStart}
                loading={pending}
                disabled={items.length === 0}
              >
                <IconPlay size={16} /> Start session
              </Button>
            </div>
          </WorkspacePanel>

          <aside className="builder-panel">
            <div className="builder-panel-header">
              <h3>AI tools</h3>
              <span className="count-badge">{tools.length}</span>
            </div>
            <div className="search-field">
              <IconSearch size={15} />
              <input
                className="input search-input"
                value={toolQuery}
                onChange={(event) => setToolQuery(event.target.value)}
                placeholder="Search tools..."
                aria-label="Search tools"
              />
            </div>
            {tools.length === 0 ? (
              <EmptyState
                icon="✦"
                message="No tools yet. Register the AI tools you use."
                action={
                  <Button variant="secondary" size="sm" onClick={() => navigate('/tools')}>
                    Add tools
                  </Button>
                }
              />
            ) : (
              <div className="tray-list">
                {filteredTools.map((tool) => (
                  <TrayTool key={tool.id} tool={tool} />
                ))}
                {filteredTools.length === 0 && <p className="muted small">No tools match.</p>}
              </div>
            )}
            <p className="muted small builder-tray-hint">
              Drag a tool onto a project card, or use + Tool on the card.
            </p>
          </aside>
        </div>

        <DragOverlay>
          {draggingProject && (
            <div className="drag-preview">
              <ProjectAvatar name={draggingProject.name} icon={draggingProject.icon} />
              <div>
                <div className="drag-preview-name">{draggingProject.name}</div>
                <div className="drag-preview-meta">
                  {draggingProject.category || 'Uncategorized'}
                </div>
              </div>
            </div>
          )}
          {draggingTool && (
            <div className="drag-preview drag-preview-tool">
              <span aria-hidden="true">{draggingTool.icon || '✦'}</span>
              {draggingTool.name}
              {dragOverProjectId && (
                <span className="drag-preview-target">
                  → {projectById.get(dragOverProjectId)?.name}
                </span>
              )}
            </div>
          )}
        </DragOverlay>
      </DndContext>

      {pickerProject && pickerItem && (
        <ToolPickerModal
          open
          title={`Tools for ${pickerProject.name}`}
          tools={tools}
          selectedIds={pickerItem.toolIds}
          onClose={() => setPickerFor(null)}
          onApply={(toolIds) => {
            setItems((prev) =>
              prev.map((item) =>
                item.projectId === pickerProject.id ? { ...item, toolIds } : item
              )
            );
          }}
        />
      )}
    </div>
  );
}
