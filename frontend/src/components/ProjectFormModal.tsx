import { useEffect, useState, type FormEvent } from 'react';
import Modal from './Modal';
import Button from './Button';
import { api } from '../services/api';
import { useWorkspace } from '../context/WorkspaceContext';
import { useToast } from './Toast';
import type { Project, ProjectStatus } from '../types';

const ICON_PRESETS = ['▦', '✦', '⚡', '◈', '◇', '🎨', '🧪', '📦', '🚀', '🧠', '🛠', '🌐', '📊', '🎮', '📝'];
const STATUS_OPTIONS: { value: ProjectStatus; label: string }[] = [
  { value: 'planned', label: 'Planned' },
  { value: 'active', label: 'Active' },
  { value: 'paused', label: 'Paused' },
  { value: 'completed', label: 'Completed' },
  { value: 'archived', label: 'Archived' },
];

interface ProjectFormModalProps {
  open: boolean;
  onClose: () => void;
  project?: Project | null;
  onSaved?: (project: Project) => void;
}

export default function ProjectFormModal({ open, onClose, project, onSaved }: ProjectFormModalProps) {
  const { refresh } = useWorkspace();
  const { notify } = useToast();
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [icon, setIcon] = useState('▦');
  const [category, setCategory] = useState('');
  const [directory, setDirectory] = useState('');
  const [status, setStatus] = useState<ProjectStatus>('planned');
  const [pending, setPending] = useState(false);

  useEffect(() => {
    if (!open) return;
    setName(project?.name ?? '');
    setDescription(project?.description ?? '');
    setIcon(project?.icon ?? '▦');
    setCategory(project?.category ?? '');
    setDirectory(project?.directory ?? '');
    setStatus(project?.status ?? 'planned');
  }, [open, project]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) {
      notify('Give the project a name', 'error');
      return;
    }
    setPending(true);
    try {
      const payload = {
        name: name.trim(),
        description: description.trim(),
        icon: icon.trim() || '▦',
        category: category.trim(),
        directory: directory.trim() || null,
        status,
      };
      const saved = project
        ? await api.projects.update(project.id, payload)
        : await api.projects.create(payload);
      await refresh();
      notify(project ? 'Project updated' : 'Project created', 'success');
      onSaved?.(saved);
      onClose();
    } catch (error) {
      notify(error instanceof Error ? error.message : 'Failed to save project', 'error');
    } finally {
      setPending(false);
    }
  }

  return (
    <Modal
      open={open}
      title={project ? 'Edit project' : 'New project'}
      onClose={onClose}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" onClick={handleSubmit} loading={pending}>
            {project ? 'Save changes' : 'Create project'}
          </Button>
        </>
      }
    >
      <form className="form" onSubmit={handleSubmit}>
        <div className="form-row form-row-split">
          <div className="field field-icon">
            <label htmlFor="project-icon">Icon</label>
            <input
              id="project-icon"
              className="input input-icon"
              value={icon}
              maxLength={16}
              onChange={(event) => setIcon(event.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="project-name">Name</label>
            <input
              id="project-name"
              className="input"
              value={name}
              maxLength={120}
              required
              onChange={(event) => setName(event.target.value)}
              placeholder="Website Redesign"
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
        <div className="field">
          <label htmlFor="project-description">Description</label>
          <textarea
            id="project-description"
            className="input textarea"
            rows={3}
            maxLength={5000}
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            placeholder="What is this project about?"
          />
        </div>
        <div className="form-row form-row-split">
          <div className="field">
            <label htmlFor="project-category">Category</label>
            <input
              id="project-category"
              className="input"
              value={category}
              maxLength={60}
              onChange={(event) => setCategory(event.target.value)}
              placeholder="Client, product, experiment..."
            />
          </div>
          <div className="field">
            <label htmlFor="project-status">Status</label>
            <select
              id="project-status"
              className="input select"
              value={status}
              onChange={(event) => setStatus(event.target.value as ProjectStatus)}
            >
              {STATUS_OPTIONS.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </div>
        </div>
        <div className="field">
          <label htmlFor="project-directory">Directory</label>
          <input
            id="project-directory"
            className="input mono"
            maxLength={1000}
            value={directory}
            onChange={(event) => setDirectory(event.target.value)}
            placeholder="D:\projects\website"
          />
        </div>
      </form>
    </Modal>
  );
}
