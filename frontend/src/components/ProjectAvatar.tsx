interface ProjectAvatarProps {
  name: string;
  icon?: string | null;
  size?: 'sm' | 'md' | 'lg';
}

const HUES = [258, 215, 190, 160, 45, 20, 340, 300];

function hueFor(name: string): number {
  let hash = 0;
  for (let i = 0; i < name.length; i += 1) {
    hash = (hash * 31 + name.charCodeAt(i)) % 360;
  }
  return HUES[Math.abs(hash) % HUES.length];
}

export default function ProjectAvatar({ name, icon, size = 'md' }: ProjectAvatarProps) {
  const hue = hueFor(name);
  const glyph = icon?.trim() || name.trim().charAt(0).toUpperCase() || '·';
  return (
    <span
      className={`project-avatar project-avatar-${size}`}
      style={{
        background: `hsl(${hue} 42% 17%)`,
        color: `hsl(${hue} 75% 74%)`,
        borderColor: `hsl(${hue} 40% 26%)`,
      }}
      aria-hidden="true"
    >
      {glyph}
    </span>
  );
}
