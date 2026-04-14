type Props = {
  label: string;
  variant?: "default" | "accent";
};

export function TagChip({ label, variant = "default" }: Props) {
  const base =
    "inline-flex items-center px-sm py-[3px] rounded-full font-sans text-xs";
  const styles =
    variant === "accent"
      ? "bg-accent-soft text-accent"
      : "bg-input text-text-secondary border border-border-light";
  return <span className={`${base} ${styles}`}>{label}</span>;
}
