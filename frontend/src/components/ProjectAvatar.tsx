interface ProjectAvatarProps {
  name: string;
  icon?: string | null;
  size?: 'sm' | 'md' | 'lg';
}

export default function ProjectAvatar({ name, icon, size = 'md' }: ProjectAvatarProps) {
  const glyph = icon?.trim() || name.trim().charAt(0).toUpperCase() || '·';
  return (
    <span
      className={`project-avatar project-avatar-${size}`}
      aria-hidden="true"
    >
      {glyph}
    </span>
  );
}
