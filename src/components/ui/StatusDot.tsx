export type StatusColor = "ok" | "warn" | "err" | "muted";

export interface StatusDotProps {
  color: StatusColor;
  className?: string;
  pulse?: boolean;
}

export default function StatusDot({ color, className, pulse = false }: StatusDotProps) {
  const cls = [
    "status-dot",
    `status-dot-${color}`,
    pulse ? "is-pulse" : "",
    className ?? "",
  ]
    .filter(Boolean)
    .join(" ");
  return <span className={cls} aria-hidden="true" />;
}
