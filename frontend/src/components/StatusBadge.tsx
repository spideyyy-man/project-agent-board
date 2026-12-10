const STATUS_CLASS: Record<string, string> = {
  planned: 'status-planned',
  active: 'status-active',
  paused: 'status-paused',
  completed: 'status-completed',
  archived: 'status-archived',
};

interface StatusBadgeProps {
  status: string;
  className?: string;
  label?: string;
}

export function statusLabel(status: string): string {
  return status.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
}

export default function StatusBadge({ status, className = '', label }: StatusBadgeProps) {
  const cls = STATUS_CLASS[status] || 'status-planned';
  const displayLabel = label ?? (status === 'active' ? 'In progress' : statusLabel(status));
  return (
    <span className={`status-badge ${cls} ${className}`.trim()}>
      <span className="status-dot" aria-hidden="true" />
      {displayLabel}
    </span>
  );
}
