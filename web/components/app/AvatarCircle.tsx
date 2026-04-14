type Props = {
  url: string | null;
  name: string;
  size?: number;
  className?: string;
};

export function AvatarCircle({
  url,
  name,
  size = 40,
  className = "",
}: Props) {
  const initial = name.slice(0, 1).toUpperCase() || "?";

  return (
    <div
      className={`shrink-0 overflow-hidden rounded-full bg-gold/30 flex items-center justify-center ${className}`.trim()}
      style={{ width: size, height: size }}
    >
      {url ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={url} alt={name} className="h-full w-full object-cover" />
      ) : (
        <span className="font-display text-ink/70" style={{ fontSize: size / 2.2 }}>
          {initial}
        </span>
      )}
    </div>
  );
}
