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
    <ul className="grid grid-cols-3 gap-[2px] px-[2px] pb-lg">
      {projects.map((project) => (
        <li key={project.id}>
          <Link
            href={`/${ownerHandle}/${project.id}`}
            className="group block overflow-hidden bg-card"
          >
            <div className="relative aspect-square overflow-hidden bg-input">
              {project.thumbnail_url || project.media_url ? (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  src={project.thumbnail_url ?? project.media_url ?? ""}
                  alt={project.title}
                  className="h-full w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
                />
              ) : (
                <div className="flex h-full w-full items-center justify-center bg-[linear-gradient(145deg,#efe2d0_0%,#e0b994_48%,#6e4d3a_100%)] font-display text-2xl text-white/90">
                  {project.title.slice(0, 1).toUpperCase()}
                </div>
              )}
              {project.media_format === "video" ? (
                <span className="absolute right-2 top-2 rounded-full bg-ink/70 px-sm py-[2px] font-sans text-[10px] uppercase tracking-[0.18em] text-cream">
                  Demo
                </span>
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
    <div className="px-xl py-xxl text-center">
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
      <h3 className="font-display text-lg text-text-primary">
        {isOwnProfile ? "Share your first project" : "No projects yet"}
      </h3>
      <p className="mx-auto mt-sm max-w-[260px] font-sans text-sm leading-relaxed text-text-secondary">
        {isOwnProfile
          ? "Show what you've been building — post a project to get started."
          : `${ownerName} hasn't shared any projects yet. Check back soon.`}
      </p>
    </div>
  );
}
