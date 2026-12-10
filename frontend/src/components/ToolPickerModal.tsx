import { useEffect, useMemo, useState } from 'react';
import Modal from './Modal';
import Button from './Button';
import { useToast } from './Toast';
import type { AITool } from '../types';

interface ToolPickerModalProps {
  open: boolean;
  title: string;
  tools: AITool[];
  selectedIds: string[];
  onClose: () => void;
  onApply: (toolIds: string[]) => Promise<void> | void;
}

export default function ToolPickerModal({
  open,
  title,
  tools,
  selectedIds,
  onClose,
  onApply,
}: ToolPickerModalProps) {
  const { notify } = useToast();
  const [selected, setSelected] = useState<string[]>([]);
  const [query, setQuery] = useState('');
  const [pending, setPending] = useState(false);

  useEffect(() => {
    if (!open) return;
    setSelected(selectedIds);
    setQuery('');
  }, [open, selectedIds]);

  const filtered = useMemo(() => {
    const term = query.trim().toLowerCase();
    if (!term) return tools;
    return tools.filter(
      (tool) =>
        tool.name.toLowerCase().includes(term) ||
        tool.provider.toLowerCase().includes(term) ||
        tool.category.toLowerCase().includes(term)
    );
  }, [tools, query]);

  function toggle(toolId: string) {
    setSelected((prev) =>
      prev.includes(toolId) ? prev.filter((id) => id !== toolId) : [...prev, toolId]
    );
  }

  async function handleApply() {
    setPending(true);
    try {
      await onApply(selected);
      onClose();
    } catch (error) {
      notify(error instanceof Error ? error.message : 'Failed to update tools', 'error');
    } finally {
      setPending(false);
    }
  }

  return (
    <Modal
      open={open}
      title={title}
      onClose={onClose}
      width={520}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" onClick={handleApply} loading={pending}>
            Apply ({selected.length})
          </Button>
        </>
      }
    >
      <div className="tool-picker">
        {tools.length > 0 && (
          <input
            className="input"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search tools..."
            aria-label="Search tools"
          />
        )}
        {tools.length === 0 ? (
          <p className="muted tool-picker-empty">
            No AI tools registered yet. Add tools in the AI Tools library first.
          </p>
        ) : (
          <div className="tool-picker-list">
            {filtered.map((tool) => {
              const checked = selected.includes(tool.id);
              return (
                <label key={tool.id} className={`tool-picker-item ${checked ? 'checked' : ''}`}>
                  <input type="checkbox" checked={checked} onChange={() => toggle(tool.id)} />
                  <span className="tool-picker-icon" aria-hidden="true">
                    {tool.icon || '✦'}
                  </span>
                  <span className="tool-picker-text">
                    <span className="tool-picker-name">{tool.name}</span>
                    <span className="tool-picker-meta">
                      {[tool.provider, tool.category].filter(Boolean).join(' · ') || 'No details'}
                    </span>
                  </span>
                </label>
              );
            })}
            {filtered.length === 0 && <p className="muted tool-picker-empty">No matches.</p>}
          </div>
        )}
      </div>
    </Modal>
  );
}
