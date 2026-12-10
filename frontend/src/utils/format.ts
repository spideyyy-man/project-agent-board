export function relativeTime(timestamp: string | Date | null | undefined): string {
  if (!timestamp) return 'never';
  const value = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
  const diffMs = Date.now() - value.getTime();
  const minutes = Math.floor(diffMs / 60000);
  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes}m ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  if (days < 7) return `${days}d ago`;
  return value.toLocaleDateString([], { month: 'short', day: 'numeric' });
}

export function formatDate(timestamp: string | Date): string {
  const value = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
  return value.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' });
}

export function formatTime(timestamp: string | Date): string {
  const value = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
  return value.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
}

export function formatDateTime(timestamp: string | Date): string {
  return `${formatDate(timestamp)} · ${formatTime(timestamp)}`;
}

export function formatDurationMs(ms: number): string {
  const totalMinutes = Math.max(0, Math.floor(ms / 60000));
  if (totalMinutes < 1) return '<1m';
  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;
  if (hours === 0) return `${minutes}m`;
  if (minutes === 0) return `${hours}h`;
  return `${hours}h ${minutes}m`;
}

export function durationBetween(startedAt: string, endedAt: string | null | undefined): string {
  const start = new Date(startedAt).getTime();
  const end = endedAt ? new Date(endedAt).getTime() : Date.now();
  return formatDurationMs(end - start);
}

export function truncate(text: string | undefined | null, max: number): string {
  if (!text) return '';
  return text.length > max ? `${text.slice(0, max)}...` : text;
}

export function pluralize(count: number, singular: string, plural?: string): string {
  return count === 1 ? singular : plural ?? `${singular}s`;
}

export function statusLabel(status: string | null | undefined): string {
  if (!status) return 'In progress';
  return status.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
}

export function greeting(): string {
  const hour = new Date().getHours();
  if (hour < 5) return 'Working late';
  if (hour < 12) return 'Good morning';
  if (hour < 18) return 'Good afternoon';
  return 'Good evening';
}
