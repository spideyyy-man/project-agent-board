import { useMemo, useState } from 'react';
import PageHeader from '../components/PageHeader';
import Button from '../components/Button';
import EmptyState from '../components/EmptyState';
import ToolFormModal from '../components/ToolFormModal';
import ConfirmDialog from '../components/ConfirmDialog';
import ToolChip from '../components/ToolChip';
import { IconPencil, IconPlus, IconSearch, IconTrash } from '../components/icons';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from '../components/Toast';
import { api } from '../services/api';
import type { AITool } from '../types';

type SortKey = 'name' | 'recent' | 'usage';

export default function Tools() {
  const { tools, projects, loading, refresh } = useWorkspace();
  const { notify } = useToast();
  const [formOpen, setFormOpen] = useState(false);
  const [editing, setEditing] = useState<AITool | null>(null);
  const [deleting, setDeleting] = useState<AITool | null>(null);
  const [pending, setPending] = useState(false);
  const [query, setQuery] = useState('');
  const [sort, setSort] = useState<SortKey>('name');

  const usageMap = useMemo(() => {
    const map = new Map<string, number>();
    for (const project of projects) {
      for (const tool of project.aiTools) {
        map.set(tool.id, (map.get(tool.id) ?? 0) + 1);
      }
    }
    return map;
  }, [projects]);

  const filtered = useMemo(() => {
    const term = query.trim().toLowerCase();
    let result = tools.filter((tool) => {
      if (!term) return true;
      return (
        tool.name.toLowerCase().includes(term) ||
        tool.provider.toLowerCase().includes(term) ||
        tool.category.toLowerCase().includes(term) ||
        (tool.description ?? '').toLowerCase().includes(term)
      );
    });
    result.sort((a, b) => {
      if (sort === 'name') return a.name.localeCompare(b.name);
      if (sort === 'usage') return (usageMap.get(b.id) ?? 0) - (usageMap.get(a.id) ?? 0);
      return 0;
    });
    return result;
  }, [tools, query, sort, usageMap]);

  function usageCount(toolId: string): number {
    return usageMap.get(toolId) ?? 0;
  }

  async function handleDelete() {
    if (!deleting) return;
    setPending(true);
    try {
      await api.tools.delete(deleting.id);
      await refresh();
      notify('Tool removed. Session history keeps its snapshots.', 'success');
      setDeleting(null);
    } catch (error) {
      notify(error instanceof Error ? error.message : 'Failed to delete tool', 'error');
    } finally {
      setPending(false);
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="AI Tools"
        subtitle={`${tools.length} tool${tools.length === 1 ? '' : 's'} registered`}
        actions={
          <Button
            variant="primary"
            onClick={() => {
              setEditing(null);
              setFormOpen(true);
            }}
          >
            <IconPlus size={16} /> Add tool
          </Button>
        }
      />

      <div className="toolbar">
        <div className="search-field">
          <IconSearch size={15} />
          <input
            className="input search-input"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search tools..."
            aria-label="Search tools"
          />
        </div>
        <select
          className="input select sort-select"
          value={sort}
          onChange={(event) => setSort(event.target.value as SortKey)}
          aria-label="Sort tools"
        >
          <option value="name">Name</option>
          <option value="usage">Most used</option>
        </select>
      </div>

      {loading ? (
        <div className="card-grid">
          <div className="skeleton skeleton-card" />
          <div className="skeleton skeleton-card" />
        </div>
      ) : tools.length === 0 ? (
        <EmptyState
          icon="✦"
          title="No tools registered"
          message="Add the AI tools you rely on. Attach them to projects and sessions to see exactly what you used."
          action={
            <Button
              variant="primary"
              onClick={() => {
                setEditing(null);
                setFormOpen(true);
              }}
            >
              Add your first tool
            </Button>
          }
        />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon="✦"
          title="No tools match"
          message="Try a different search term."
          action={
            <Button variant="secondary" size="sm" onClick={() => setQuery('')}>
              Clear search
            </Button>
          }
        />
      ) : (
        <div className="card-grid card-grid-tools">
          {filtered.map((tool) => {
            const usage = usageCount(tool.id);
            return (
              <div key={tool.id} className="tool-card">
                <div className="tool-card-top">
                  <span className="tool-card-icon" aria-hidden="true">
                    {tool.icon || '✦'}
                  </span>
                  <div className="tool-card-actions">
                    <button
                      type="button"
                      className="icon-button"
                      onClick={() => {
                        setEditing(tool);
                        setFormOpen(true);
                      }}
                      aria-label={`Edit ${tool.name}`}
                    >
                      <IconPencil size={15} />
                    </button>
                    <button
                      type="button"
                      className="icon-button icon-button-danger"
                      onClick={() => setDeleting(tool)}
                      aria-label={`Delete ${tool.name}`}
                    >
                      <IconTrash size={15} />
                    </button>
                  </div>
                </div>
                <h3 className="tool-card-name">{tool.name}</h3>
                <span className="tool-card-provider">
                  {[tool.provider, tool.category].filter(Boolean).join(' · ') || 'No details'}
                </span>
                <p className="tool-card-description">{tool.description || 'No description.'}</p>
                <div className="tool-card-footer">
                  <ToolChip name={tool.name} provider={tool.provider} icon={tool.icon} />
                  <span className="muted small">
                    {usage === 0 ? 'Unused' : `Used in ${usage} ${usage === 1 ? 'project' : 'projects'}`}
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      )}

      <ToolFormModal open={formOpen} onClose={() => setFormOpen(false)} tool={editing} />
      <ConfirmDialog
        open={Boolean(deleting)}
        title="Delete tool"
        message={`Remove ${deleting?.name ?? 'this tool'} from your library? Existing session history keeps its name and details.`}
        confirmLabel="Delete tool"
        danger
        loading={pending}
        onConfirm={handleDelete}
        onCancel={() => setDeleting(null)}
      />
    </div>
  );
}
