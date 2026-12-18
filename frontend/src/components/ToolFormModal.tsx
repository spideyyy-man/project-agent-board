import { useEffect, useState, type FormEvent } from 'react';
import Modal from './Modal';
import Button from './Button';
import { api } from '../services/api';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from './Toast';
import type { AITool } from '../types';

const ICON_PRESETS = ['✦', '⚡', '🧠', '🎨', '🛠', '🤖', '💬', '🎬', '🔊', '📝', '🌐', '🧪'];

interface ToolFormModalProps {
  open: boolean;
  onClose: () => void;
  tool?: AITool | null;
}

export default function ToolFormModal({ open, onClose, tool }: ToolFormModalProps) {
  const { refresh } = useWorkspace();
  const { notify } = useToast();
  const [name, setName] = useState('');
  const [provider, setProvider] = useState('');
  const [icon, setIcon] = useState('✦');
  const [category, setCategory] = useState('');
  const [description, setDescription] = useState('');
  const [pending, setPending] = useState(false);

  useEffect(() => {
    if (!open) return;
    setName(tool?.name ?? '');
    setProvider(tool?.provider ?? '');
    setIcon(tool?.icon ?? '✦');
    setCategory(tool?.category ?? '');
    setDescription(tool?.description ?? '');
  }, [open, tool]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) {
      notify('Give the tool a name', 'error');
      return;
    }
    setPending(true);
    try {
      const payload = {
        name: name.trim(),
        provider: provider.trim(),
        icon: icon.trim() || '✦',
        category: category.trim(),
        description: description.trim(),
      };
      if (tool) {
        await api.tools.update(tool.id, payload);
      } else {
        await api.tools.create(payload);
      }
      await refresh();
      notify(tool ? 'Tool updated' : 'Tool added', 'success');
      onClose();
    } catch (error) {
      notify(error instanceof Error ? error.message : 'Failed to save tool', 'error');
    } finally {
      setPending(false);
    }
  }

  return (
    <Modal
      open={open}
      title={tool ? 'Edit tool' : 'Add AI tool'}
      onClose={onClose}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" onClick={handleSubmit} loading={pending}>
            {tool ? 'Save changes' : 'Add tool'}
          </Button>
        </>
      }
    >
      <form className="form" onSubmit={handleSubmit}>
        <div className="form-row form-row-split">
          <div className="field field-icon">
            <label htmlFor="tool-icon">Icon</label>
            <input
              id="tool-icon"
              className="input input-icon"
              value={icon}
              maxLength={16}
              onChange={(event) => setIcon(event.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="tool-name">Name</label>
            <input
              id="tool-name"
              className="input"
              value={name}
              maxLength={80}
              required
              onChange={(event) => setName(event.target.value)}
              placeholder="Claude Code"
              autoFocus
            />
          </div>
        </div>
        <div className="icon-presets" role="group" aria-label="Icon suggestions">
          {ICON_PRESETS.map((preset) => (
            <button
              key={preset}
              type="button"
              className={`icon-preset ${icon === preset ? 'selected' : ''}`}
              onClick={() => setIcon(preset)}
              aria-label={`Use icon ${preset}`}
              aria-pressed={icon === preset}
            >
              {preset}
            </button>
          ))}
        </div>
        <div className="form-row form-row-split">
          <div className="field">
            <label htmlFor="tool-provider">Provider</label>
            <input
              id="tool-provider"
              className="input"
              value={provider}
              maxLength={80}
              onChange={(event) => setProvider(event.target.value)}
              placeholder="Anthropic"
            />
          </div>
          <div className="field">
            <label htmlFor="tool-category">Category</label>
            <input
              id="tool-category"
              className="input"
              value={category}
              maxLength={40}
              onChange={(event) => setCategory(event.target.value)}
              placeholder="Coding, writing, design..."
            />
          </div>
        </div>
        <div className="field">
          <label htmlFor="tool-description">Description</label>
          <textarea
            id="tool-description"
            className="input textarea"
            rows={3}
            maxLength={2000}
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            placeholder="How do you use this tool?"
          />
        </div>
      </form>
    </Modal>
  );
}
