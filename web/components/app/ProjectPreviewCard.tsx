import Link from "next/link";
import { AvatarCircle } from "@/components/app/AvatarCircle";
import { timeSince } from "@/lib/format";

type Props = {
  project: {
    id: string;
    title: string;
    description: string;
    media_url: string | null;
    media_type: "image" | "video";
    media_format: "video" | "gallery";
    thumbnail_url: string | null;
    created_at: string;
    profiles: {
      name: string;
      handle: string;
      avatar_url: string | null;
    };
    like_count?: number;
    comment_count?: number;
  };
};

export function ProjectPreviewCard({ project }: Props) {
  const imageUrl = project.thumbnail_url ?? project.media_url;
  const detailHref = `/${project.profiles.handle}/${project.id}`;

  return (
    <article className="overflow-hidden rounded-[24px] border border-border-light bg-card shadow-[0_18px_44px_-28px_rgba(31,27,22,0.3)]">
      <Link href={detailHref} className="block">
        <div className="relative aspect-[4/3] bg-input">
          {imageUrl ? (
            // eslint-disable-next-line @next/next/no-img-element
            <img
              src={imageUrl}
              alt={project.title}
              className="h-full w-full object-cover"
            />
          ) : (
            <div className="flex h-full items-center justify-center font-display text-3xl text-text-tertiary">
              {project.title.slice(0, 1).toUpperCase()}
            </div>
          )}
          {project.media_type === "video" ? (
            <span className="absolute right-sm top-sm rounded-full bg-ink/75 px-sm py-[2px] font-sans text-[10px] uppercase tracking-[0.16em] text-cream">
              Demo
            </span>
          ) : null}
        </div>
      </Link>

      <div className="space-y-md p-lg">
        <Link
          href={`/${project.profiles.handle}`}
          className="flex items-center gap-sm"
        >
          <AvatarCircle
            url={project.profiles.avatar_url}
            name={project.profiles.name}
            size={40}
          />
          <div className="min-w-0">
            <div className="truncate font-sans text-sm font-semibold text-text-primary">
              {project.profiles.name}
            </div>
            <div className="truncate font-sans text-xs text-text-secondary">
              @{project.profiles.handle}
            </div>
          </div>
        </Link>

        <div>
          <Link
            href={detailHref}
            className="font-serif text-[30px] leading-tight text-text-primary hover:text-accent transition-colors"
          >
            {project.title}
          </Link>
          {project.description ? (
            <p className="mt-sm line-clamp-3 font-sans text-sm leading-relaxed text-text-secondary">
              {project.description}
            </p>
          ) : null}
        </div>

        <div className="flex flex-wrap items-center gap-md font-sans text-xs text-text-tertiary">
          <span>{timeSince(project.created_at)}</span>
          {typeof project.like_count === "number" ? (
            <span>{project.like_count} likes</span>
          ) : null}
          {typeof project.comment_count === "number" ? (
            <span>{project.comment_count} comments</span>
          ) : null}
        </div>
      </div>
    </article>
  );
}
