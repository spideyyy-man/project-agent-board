import { useEffect, useState } from 'react';
import { formatDurationMs } from '../utils/format';

interface LiveTimerProps {
  startedAt: string;
  className?: string;
}

export default function LiveTimer({ startedAt, className = '' }: LiveTimerProps) {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 30000);
    return () => window.clearInterval(timer);
  }, []);

  const elapsed = now - new Date(startedAt).getTime();
  return (
    <span className={className} aria-label="Session duration">
      {formatDurationMs(elapsed)}
    </span>
  );
}
