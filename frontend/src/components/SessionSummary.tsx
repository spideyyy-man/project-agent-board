import { Link } from 'react-router-dom';
import ProjectAvatar from './ProjectAvatar';
import { durationBetween, formatDate, formatTime, pluralize } from '../utils/format';
import type { WorkSession } from '../types';

interface SessionSummaryProps {
  session: WorkSession;
}

export default function SessionSummary({ session }: SessionSummaryProps) {
  const active = session.status === 'active';
  const projects = session.projects;
  const completed = projects.filter((project) => project.statusAtEnd === 'completed').length;
  const paused = projects.filter((project) => project.statusAtEnd === 'paused').length;
  const inProgress = projects.filter((project) => project.statusAtEnd === 'active').length;

  const outcome = active
    ? 'In progress'
    : [
        completed ? `${completed} completed` : '',
        paused ? `${paused} paused` : '',
        inProgress ? `${inProgress} in progress` : '',
      ]
        .filter(Boolean)
        .join(' · ') || 'No projects';

  return (
    <Link to={`/history/${session.id}`} className={`session-summary ${active ? 'is-active' : ''}`}>
      <div className="session-date">
        <span className="session-date-day">{formatDate(session.startedAt)}</span>
        <span className="session-date-time">{formatTime(session.startedAt)}</span>
      </div>
      <div className="session-main">
        <div className="session-projects">
          <span className="avatar-stack">
            {projects.slice(0, 4).map((project) => (
              <ProjectAvatar
                key={project.id}
                name={project.name}
                icon={project.icon}
                size="sm"
              />
            ))}
          </span>
          <span className="session-project-names">
            {projects.map((project) => project.name).join(' · ') || 'Empty session'}
          </span>
        </div>
        <div className="session-meta">
          <span>{active ? 'Live now' : durationBetween(session.startedAt, session.endedAt)}</span>
          <span className="dot-separator" aria-hidden="true" />
          <span>
            {projects.length} {pluralize(projects.length, 'project')}
          </span>
          <span className="dot-separator" aria-hidden="true" />
          <span>{outcome}</span>
        </div>
      </div>
      {active && <span className="live-pill">Live</span>}
      <span className="session-arrow">
        →
      </span>
    </Link>
  );
}