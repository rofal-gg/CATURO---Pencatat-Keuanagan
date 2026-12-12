import type { ButtonHTMLAttributes, ReactNode } from "react";

type CardProps = {
  children: ReactNode;
  className?: string;
};

export function Card({ children, className = "" }: CardProps) {
  return <section className={`ui-card ${className}`}>{children}</section>;
}

export function Chip({
  children,
  tone = "teal",
}: {
  children: ReactNode;
  tone?: "teal" | "orange" | "blue" | "neutral";
}) {
  return <span className={`ui-chip ui-chip--${tone}`}>{children}</span>;
}

export function Segmented({
  options,
  value,
  onChange,
}: {
  options: string[];
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className="ui-segmented" role="tablist">
      {options.map((option) => (
        <button
          aria-selected={option === value}
          className={option === value ? "is-active" : ""}
          key={option}
          onClick={() => onChange(option)}
          role="tab"
          type="button"
        >
          {option}
        </button>
      ))}
    </div>
  );
}

export function Switch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
}) {
  return (
    <button
      aria-checked={checked}
      aria-label={label}
      className={`ui-switch ${checked ? "is-on" : ""}`}
      onClick={() => onChange(!checked)}
      role="switch"
      type="button"
    >
      <span />
    </button>
  );
}

export function ListRow({
  icon,
  title,
  subtitle,
  trailing,
  onClick,
}: {
  icon: ReactNode;
  title: string;
  subtitle?: string;
  trailing?: ReactNode;
  onClick?: () => void;
}) {
  const content = (
    <>
      <span className="ui-list-row__icon">{icon}</span>
      <span className="ui-list-row__content">
        <strong>{title}</strong>
        {subtitle && <small>{subtitle}</small>}
      </span>
      {trailing && <span className="ui-list-row__trailing">{trailing}</span>}
    </>
  );

  if (onClick) {
    return (
      <button className="ui-list-row" onClick={onClick} type="button">
        {content}
      </button>
    );
  }

  return <div className="ui-list-row">{content}</div>;
}

export function Button({
  children,
  variant = "primary",
  className = "",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: "primary" | "secondary" | "ghost";
}) {
  return (
    <button className={`ui-button ui-button--${variant} ${className}`} {...props}>
      {children}
    </button>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon: ReactNode;
  title: string;
  description: string;
  action?: ReactNode;
}) {
  return (
    <div className="ui-empty-state">
      <div className="ui-empty-state__icon">{icon}</div>
      <h2>{title}</h2>
      <p>{description}</p>
      {action}
    </div>
  );
}

export function BottomSheet({
  open,
  title,
  eyebrow,
  children,
  onClose,
}: {
  open: boolean;
  title: string;
  eyebrow?: string;
  children: ReactNode;
  onClose: () => void;
}) {
  if (!open) return null;

  return (
    <div className="sheet-layer" role="presentation">
      <button aria-label="Tutup panel" className="sheet-backdrop" onClick={onClose} type="button" />
      <section aria-label={title} aria-modal="true" className="ui-sheet" role="dialog">
        <div className="ui-sheet__handle" />
        <header>
          <div>
            {eyebrow && <span>{eyebrow}</span>}
            <h2>{title}</h2>
          </div>
          <button aria-label="Tutup" className="sheet-close" onClick={onClose} type="button">
            ×
          </button>
        </header>
        <div className="ui-sheet__body">{children}</div>
      </section>
    </div>
  );
}
