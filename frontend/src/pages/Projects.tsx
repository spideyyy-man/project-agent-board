import { useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import ProjectAvatar from '../components/ProjectAvatar';
import StatusBadge from '../components/StatusBadge';
import EmptyState from '../components/EmptyState';
import ProjectFormModal from '../components/ProjectFormModal';
import { IconPlus, IconSearch } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { relativeTime, truncate } from '../utils/format';
import type { ProjectStatus } from '../types';

const FILTERS: { value: 'all' | ProjectStatus; label: string }[] = [
  { value: 'all', label: 'All' },
  { value: 'planned', label: 'Planned' },
  { value: 'active', label: 'Active' },
  { value: 'paused', label: 'Paused' },
  { value: 'completed', label: 'Completed' },
  { value: 'archived', label: 'Archived' },
];

type SortKey = 'name' | 'lastWorked' | 'created';

export default function Projects() {
  const { projects, loading } = useWorkspace();
  const [filter, setFilter] = useState<'all' | ProjectStatus>('all');
  const [query, setQuery] = useState('');
  const [createOpen, setCreateOpen] = useState(false);
  const [sort, setSort] = useState<SortKey>('lastWorked');

  const counts = useMemo(() => {
    const result: Record<string, number> = { all: projects.length };
    for (const project of projects) {
      result[project.status] = (result[project.status] ?? 0) + 1;
    }
    return result;
  }, [projects]);

  const activeCount = counts['active'] ?? 0;

  const visible = useMemo(() => {
    const term = query.trim().toLowerCase();
    let result = projects.filter((project) => {
      if (filter !== 'all' && project.status !== filter) return false;
      if (!term) return true;
      return (
        project.name.toLowerCase().includes(term) ||
        project.category.toLowerCase().includes(term) ||
        project.description.toLowerCase().includes(term)
      );
    });
    result.sort((a, b) => {
      if (sort === 'name') return a.name.localeCompare(b.name);
      if (sort === 'created') return new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime();
      const aTime = a.lastWorkedAt ? new Date(a.lastWorkedAt).getTime() : 0;
      const bTime = b.lastWorkedAt ? new Date(b.lastWorkedAt).getTime() : 0;
      return bTime - aTime;
    });
    return result;
  }, [projects, filter, query, sort]);

  return (
    <div className="page">
      <PageHeader
        title="Projects"
        subtitle={`${projects.length} project${projects.length === 1 ? '' : 's'} · ${activeCount} active`}
        actions={
          <Button variant="primary" onClick={() => setCreateOpen(true)}>
            <IconPlus size={16} /> New project
          </Button>
        }
      />

      <div className="toolbar">
        <div className="filter-chips" role="tablist" aria-label="Filter projects by status">
          {FILTERS.map((option) => (
            <button
              key={option.value}
              role="tab"
              aria-selected={filter === option.value}
              className={`filter-chip ${filter === option.value ? 'active' : ''}`}
              onClick={() => setFilter(option.value)}
            >
              {option.label}
              {counts[option.value] ? <span className="filter-count">{counts[option.value]}</span> : null}
            </button>
          ))}
        </div>
        <div className="toolbar-right">
          <div className="search-field">
            <IconSearch size={15} />
            <input
              className="input search-input"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Search projects..."
              aria-label="Search projects"
            />
          </div>
          <select
            className="input select sort-select"
            value={sort}
            onChange={(event) => setSort(event.target.value as SortKey)}
            aria-label="Sort projects"
          >
            <option value="lastWorked">Last worked</option>
            <option value="name">Name</option>
            <option value="created">Created</option>
          </select>
        </div>
      </div>

      {loading ? (
        <div className="card-grid">
          <div className="skeleton skeleton-card" />
          <div className="skeleton skeleton-card" />
          <div className="skeleton skeleton-card" />
        </div>
      ) : visible.length === 0 ? (
        <EmptyState
          icon="◇"
          title={projects.length === 0 ? 'No projects yet' : 'Nothing matches'}
          message={
            projects.length === 0
              ? 'Add the projects you are actively working on to organize your sessions.'
              : 'Try a different filter or search term.'
          }
          action={
            projects.length === 0 ? (
              <Button variant="primary" onClick={() => setCreateOpen(true)}>
                Create your first project
              </Button>
            ) : undefined
          }
        />
      ) : (
        <div className="card-grid">
          {visible.map((project) => (
            <Link key={project.id} to={`/projects/${project.id}`} className="project-card">
              <div className="project-card-top">
                <ProjectAvatar name={project.name} icon={project.icon} size="lg" />
                <StatusBadge status={project.status} />
              </div>
              <div className="project-card-body">
                <h3 className="project-card-name">{project.name}</h3>
                <span className="project-card-category">{project.category || 'Uncategorized'}</span>
                <p className="project-card-description">
                  {truncate(project.description, 110) || 'No description yet.'}
                </p>
              </div>
              <div className="project-card-footer">
                <div className="project-card-tools">
                  {project.aiTools.length === 0 ? (
                    <span className="muted small">No tools</span>
                  ) : (
                    project.aiTools.slice(0, 4).map((tool) => (
                      <span key={tool.id} className="tool-dot" title={tool.name}>
                        {tool.icon || '✦'}
                      </span>
                    ))
                  )}
                  {project.aiTools.length > 4 && (
                    <span className="muted small">+{project.aiTools.length - 4}</span>
                  )}
                </div>
                <span className="project-card-time">
                  {project.lastWorkedAt
                    ? `Worked ${relativeTime(project.lastWorkedAt)}`
                    : `Added ${relativeTime(project.createdAt)}`}
                </span>
              </div>
            </Link>
          ))}
        </div>
      )}

      <ProjectFormModal open={createOpen} onClose={() => setCreateOpen(false)} />
    </div>
  );
}
