import type { ReactNode } from 'react';

interface PageHeaderProps {
  title?: string;
  subtitle?: ReactNode;
  left?: ReactNode;
  actions?: ReactNode;
}

export default function PageHeader({ title, subtitle, left, actions }: PageHeaderProps) {
  return (
    <div className="page-header">
      <div className="page-header-left">
        {left}
        {(title || subtitle) && (
          <div>
            {title && <h2>{title}</h2>}
            {subtitle && <div className="page-subtitle">{subtitle}</div>}
          </div>
        )}
      </div>
      {actions && <div className="page-header-actions">{actions}</div>}
    </div>
  );
}
