import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import EmptyState from '../components/EmptyState';
import SessionSummary from '../components/SessionSummary';
import { IconStop } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { api } from '../services/api';
import type { WorkSession } from '../types';

type FilterKey = 'all' | 'active' | 'completed';

export default function SessionHistory() {
  const { activeSession, openEndSession, loading } = useWorkspace();
  const [sessions, setSessions] = useState<WorkSession[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loadingSessions, setLoadingSessions] = useState(true);
  const [filter, setFilter] = useState<FilterKey>('all');
  const navigate = useNavigate();

  useEffect(() => {
    let cancelled = false;
    setLoadingSessions(true);
    api.sessions
      .list({ limit: 200 })
      .then((data) => {
        if (!cancelled) {
          setSessions(data);
          setError(null);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : 'Failed to load sessions');
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingSessions(false);
      });
    return () => {
      cancelled = true;
    };
  }, [activeSession?.id]);

  const active = activeSession ?? sessions.find((session) => session.status === 'active') ?? null;
  const completed = sessions.filter((session) => session.status === 'completed');

  const counts = useMemo(() => {
    const activeIsInList = active ? sessions.some((session) => session.id === active.id) : false;
    return {
      all: sessions.length + (active && !activeIsInList ? 1 : 0),
      active: active ? 1 : sessions.filter((session) => session.status === 'active').length,
      completed: completed.length,
    };
  }, [sessions, completed, active]);

  const showActive = filter === 'all' || filter === 'active';
  const showCompleted = filter === 'all' || filter === 'completed';

  return (
    <div className="page">
      <PageHeader
        title="Session history"
        subtitle={`${counts.all} session${counts.all === 1 ? '' : 's'}`}
        actions={
          active ? (
            <Button variant="primary" onClick={openEndSession}>
              <IconStop size={16} /> End active session
            </Button>
          ) : (
            <Button variant="primary" onClick={() => navigate('/session/start')}>
              Start a session
            </Button>
          )
        }
      />

      {error && (
        <div className="banner banner-error">
          <span>{error}</span>
          <button className="link-button" onClick={() => navigate(0)}>
            Retry
          </button>
        </div>
      )}

      {loading || loadingSessions ? (
        <div className="session-list">
          <div className="skeleton skeleton-row" />
          <div className="skeleton skeleton-row" />
          <div className="skeleton skeleton-row" />
        </div>
      ) : sessions.length === 0 && !active ? (
        <EmptyState
          icon="◷"
          title="No sessions yet"
          message="Start a session from the command center and your work history will build up here."
          action={
            <Button variant="primary" onClick={() => navigate('/session/start')}>
              Start your first session
            </Button>
          }
        />
      ) : (
        <>
          <div className="filter-chips" role="tablist" aria-label="Filter sessions" style={{ marginBottom: 18 }}>
            {(['all', 'active', 'completed'] as FilterKey[]).map((key) => (
              <button
                key={key}
                role="tab"
                aria-selected={filter === key}
                className={`filter-chip ${filter === key ? 'active' : ''}`}
                onClick={() => setFilter(key)}
              >
                {key.charAt(0).toUpperCase() + key.slice(1)}
                {counts[key] > 0 && <span className="filter-count">{counts[key]}</span>}
              </button>
            ))}
          </div>
          <div className="session-list">
            {showActive && active && (
              <div className="history-section">
                <h3 className="history-section-title">Live session</h3>
                <SessionSummary session={active} />
              </div>
            )}
            {showCompleted && completed.length > 0 && (
              <div className="history-section">
                <h3 className="history-section-title">Completed</h3>
                {completed.map((session) => (
                  <SessionSummary key={session.id} session={session} />
                ))}
              </div>
            )}
            {!(showActive && active) && !(showCompleted && completed.length > 0) && (
              <EmptyState
                icon="◷"
                title={filter === 'active' ? 'No active session' : 'No completed sessions'}
                message={filter === 'active'
                  ? 'Start a session when you are ready to work.'
                  : 'Completed sessions will appear here.'}
                action={filter === 'active' ? (
                  <Button variant="primary" onClick={() => navigate('/session/start')}>
                    Start a session
                  </Button>
                ) : undefined}
              />
            )}
          </div>
        </>
      )}
    </div>
  );
}
