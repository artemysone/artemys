export function FormMessage({
  error,
  info,
}: {
  error?: string;
  info?: string;
}) {
  if (error) {
    return (
      <div className="rounded-sm bg-accent-soft px-md py-sm font-sans text-sm text-accent">
        {error}
      </div>
    );
  }
  if (info) {
    return (
      <div className="rounded-sm border border-border-light bg-card px-md py-sm font-sans text-sm text-text-secondary">
        {info}
      </div>
    );
  }
  return null;
}
