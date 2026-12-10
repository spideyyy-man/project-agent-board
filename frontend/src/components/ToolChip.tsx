import { IconX } from './icons';

interface ToolChipProps {
  name: string;
  provider?: string;
  icon?: string | null;
  onRemove?: () => void;
  removeLabel?: string;
  className?: string;
}

export default function ToolChip({
  name,
  provider,
  icon,
  onRemove,
  removeLabel,
  className = '',
}: ToolChipProps) {
  return (
    <span className={`tool-chip ${className}`.trim()} title={provider ? `${name} · ${provider}` : name}>
      <span className="tool-chip-icon" aria-hidden="true">
        {icon?.trim() || '✦'}
      </span>
      <span className="tool-chip-name">{name}</span>
      {onRemove && (
        <button
          type="button"
          className="tool-chip-remove"
          onClick={(event) => {
            event.stopPropagation();
            onRemove();
          }}
          aria-label={removeLabel || `Remove ${name}`}
        >
          <IconX size={11} />
        </button>
      )}
    </span>
  );
}
