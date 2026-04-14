import Link from "next/link";
import type { PublicProject } from "@/lib/profiles";

type Props = {
  projects: PublicProject[];
  ownerName: string;
  ownerHandle: string;
  isOwnProfile: boolean;
};

export function ProjectGrid({
  projects,
  ownerName,
  ownerHandle,
  isOwnProfile,
}: Props) {
  if (projects.length === 0) {
    return <EmptyState ownerName={ownerName} isOwnProfile={isOwnProfile} />;
  }

  return (
    <ul className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-md">
      {projects.map((project) => (
        <li key={project.id}>
          <Link
            href={`/${ownerHandle}/${project.id}`}
            className="group block rounded-lg overflow-hidden bg-card border border-border-light transition-all hover:-translate-y-0.5 hover:shadow-[0_8px_24px_-12px_rgba(31,27,22,0.18)]"
          >
            <div className="relative aspect-square bg-input overflow-hidden">
              {project.thumbnail_url || project.media_url ? (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  src={project.thumbnail_url ?? project.media_url ?? ""}
                  alt={project.title}
                  className="h-full w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
                />
              ) : (
                <div className="flex h-full w-full items-center justify-center text-text-tertiary font-serif text-xl">
                  {project.title.slice(0, 1).toUpperCase()}
                </div>
              )}
              {project.media_format === "video" ? (
                <span className="absolute top-sm right-sm rounded-full bg-ink/70 text-cream text-[10px] uppercase tracking-[0.18em] px-sm py-[2px] font-sans">
                  Demo
                </span>
              ) : null}
            </div>
            <div className="p-md">
              <h3 className="font-serif text-lg leading-tight text-text-primary line-clamp-1">
                {project.title}
              </h3>
              {project.description ? (
                <p className="mt-xs font-sans text-sm text-text-secondary line-clamp-2">
                  {project.description}
                </p>
              ) : null}
            </div>
          </Link>
        </li>
      ))}
    </ul>
  );
}

function EmptyState({
  ownerName,
  isOwnProfile,
}: {
  ownerName: string;
  isOwnProfile: boolean;
}) {
  return (
    <div className="mx-auto max-w-md text-center py-xxl">
      <div className="mx-auto mb-md flex h-[72px] w-[72px] items-center justify-center rounded-full bg-accent-soft">
        <svg
          width="32"
          height="32"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.6"
          className="text-accent"
          aria-hidden
        >
          <path d="M3 7l9-4 9 4v10l-9 4-9-4V7z" />
          <path d="M3 7l9 4 9-4M12 11v10" />
        </svg>
      </div>
      <h3 className="font-display text-xl text-text-primary">
        {isOwnProfile ? "Share your first project" : "No projects yet"}
      </h3>
      <p className="mt-sm font-sans text-sm leading-relaxed text-text-secondary">
        {isOwnProfile
          ? "Show what you've been building — post a project to get started."
          : `${ownerName} hasn't shared any projects yet. Check back soon.`}
      </p>
    </div>
  );
}
