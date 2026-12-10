import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import Modal from './Modal';
import Button from './Button';
import ProjectAvatar from './ProjectAvatar';
import LiveTimer from './LiveTimer';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from './Toast';
import { api } from '../services/api';
import type { EndProjectStatus } from '../types';

const STATUS_OPTIONS: { value: EndProjectStatus; label: string; hint: string }[] = [
  { value: 'active', label: 'In progress', hint: 'Keep it active' },
  { value: 'paused', label: 'Pause', hint: 'Pick it up later' },
  { value: 'completed', label: 'Complete', hint: 'Mark it done' },
];

export default function EndSessionModal() {
  const { activeSession, endSessionOpen, closeEndSession, refresh } = useWorkspace();
  const { notify } = useToast();
  const navigate = useNavigate();
  const [statuses, setStatuses] = useState<Record<string, EndProjectStatus>>({});
  const [notes, setNotes] = useState('');
  const [pending, setPending] = useState(false);

  useEffect(() => {
    if (!endSessionOpen || !activeSession) return;
    const initial: Record<string, EndProjectStatus> = {};
    for (const project of activeSession.projects) {
      initial[project.id] = 'active';
    }
    setStatuses(initial);
    setNotes(activeSession.notes ?? '');
  }, [endSessionOpen, activeSession]);

  async function handleEnd() {
    if (!activeSession) return;
    setPending(true);
    try {
      await api.sessions.end(activeSession.id, {
        notes: notes.trim(),
        projects: activeSession.projects.map((project) => ({
          sessionProjectId: project.id,
          status: statuses[project.id] ?? 'active',
        })),
      });
      await refresh();
      closeEndSession();
      notify('Session ended and saved to history', 'success');
      navigate(`/history/${activeSession.id}`);
    } catch (error) {
      notify(error instanceof Error ? error.message : 'Failed to end session', 'error');
    } finally {
      setPending(false);
    }
  }

  return (
    <Modal
      open={endSessionOpen && Boolean(activeSession)}
      title="End session"
      onClose={closeEndSession}
      width={620}
      footer={
        <>
          <Button variant="secondary" onClick={closeEndSession}>
            Keep working
          </Button>
          <Button variant="primary" onClick={handleEnd} loading={pending}>
            End session
          </Button>
        </>
      }
    >
      {activeSession && (
        <div className="end-session">
          <div className="end-session-live">
            <span className="muted">Session duration:</span>
            <LiveTimer startedAt={activeSession.startedAt} />
          </div>
          <p className="muted end-session-intro">
            Choose what happens to each project. Your session and tool usage are saved to history.
          </p>
          <div className="end-session-list">
            {activeSession.projects.map((project) => (
              <div key={project.id} className="end-session-row">
                <div className="end-session-project">
                  <ProjectAvatar name={project.name} icon={project.icon} size="sm" />
                  <div>
                    <div className="end-session-name">{project.name}</div>
                    <div className="end-session-tools">
                      {project.tools.length > 0
                        ? project.tools.map((tool) => tool.name).join(', ')
                        : 'No tools attached'}
                    </div>
                  </div>
                </div>
                <div className="status-choice-group" role="group" aria-label={`Outcome for ${project.name}`}>
                  {STATUS_OPTIONS.map((option) => {
                    const active = (statuses[project.id] ?? 'active') === option.value;
                    return (
                      <button
                        key={option.value}
                        type="button"
                        className={`status-choice status-choice-${option.value} ${active ? 'selected' : ''}`}
                        onClick={() =>
                          setStatuses((prev) => ({ ...prev, [project.id]: option.value }))
                        }
                        aria-pressed={active}
                        title={option.hint}
                      >
                        {option.label}
                      </button>
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
          <div className="field">
            <label htmlFor="end-session-notes">Session notes (optional)</label>
            <textarea
              id="end-session-notes"
              className="input textarea"
              rows={3}
              value={notes}
              onChange={(event) => setNotes(event.target.value)}
              placeholder="What did you get done? Anything to remember next time?"
            />
          </div>
        </div>
      )}
    </Modal>
  );
}
