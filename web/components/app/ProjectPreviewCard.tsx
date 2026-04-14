import Link from "next/link";
import { AvatarCircle } from "@/components/app/AvatarCircle";
import { ProjectDescription } from "@/components/app/ProjectDescription";
import { LikeButton } from "@/components/project/LikeButton";
import { formatCount, timeSince } from "@/lib/format";

type Collaborator = {
  user_id: string;
  profiles: {
    name: string;
    avatar_url: string | null;
  };
};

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
    user_has_liked?: boolean;
    collaborators?: Collaborator[];
  };
};

export function ProjectPreviewCard({ project }: Props) {
  const imageUrl = project.thumbnail_url ?? project.media_url;
  const detailHref = `/${project.profiles.handle}/${project.id}`;
  const acceptedCollabs = project.collaborators ?? [];

  return (
    <article className="bg-card pb-3">
      <div className="px-lg py-2">
        <Link href={`/${project.profiles.handle}`} className="flex items-center gap-[10px]">
          <AvatarCircle
            url={project.profiles.avatar_url}
            name={project.profiles.name}
            size={28}
          />
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-1">
              <span className="truncate font-sans text-sm font-semibold text-text-primary">
                {project.profiles.name}
              </span>
              <VerifiedIcon />
            </div>
            <div className="truncate font-sans text-xs text-text-secondary">
              @{project.profiles.handle} · {timeSince(project.created_at)}
            </div>
          </div>
        </Link>
      </div>

      <Link href={detailHref} className="block">
        <div className="relative aspect-[4/5] overflow-hidden bg-input">
          {imageUrl ? (
            // eslint-disable-next-line @next/next/no-img-element
            <img
              src={imageUrl}
              alt={project.title}
              className="h-full w-full object-cover"
            />
          ) : (
            <div className="flex h-full items-center justify-center bg-[linear-gradient(145deg,#efe2d0_0%,#e0b994_48%,#6e4d3a_100%)] font-display text-4xl text-white/90">
              {project.title.slice(0, 1).toUpperCase()}
            </div>
          )}
        </div>
      </Link>

      <div className="flex items-start justify-between gap-md px-sm pt-2">
        <Link
          href={detailHref}
          className="flex-1 truncate font-serif text-base leading-[1.3] text-text-primary"
        >
          {project.title}
        </Link>

        <div className="flex shrink-0 items-center gap-md">
          <LikeButton
            handle={project.profiles.handle}
            projectId={project.id}
            initialLiked={!!project.user_has_liked}
            initialCount={project.like_count ?? 0}
          />
          <Link
            href={detailHref}
            className="inline-flex items-center gap-[6px] font-sans text-sm text-text-secondary transition-colors hover:text-text-primary"
            aria-label="Comments"
          >
            <CommentIcon />
            {project.comment_count && project.comment_count > 0 ? (
              <span>{formatCount(project.comment_count)}</span>
            ) : null}
          </Link>
        </div>
      </div>

      {project.description ? <ProjectDescription text={project.description} /> : null}

      {acceptedCollabs.length > 0 ? (
        <div className="mt-2 flex items-center gap-2 px-lg pb-1">
          <div className="flex">
            {acceptedCollabs.slice(0, 3).map((collab, i) => (
              <span
                key={collab.user_id}
                className={`inline-block rounded-full border-2 border-card ${
                  i > 0 ? "-ml-2" : ""
                }`}
              >
                <AvatarCircle
                  url={collab.profiles.avatar_url}
                  name={collab.profiles.name}
                  size={22}
                />
              </span>
            ))}
          </div>
          <span className="font-sans text-xs text-text-secondary">
            {acceptedCollabs.length} collaborator
            {acceptedCollabs.length !== 1 ? "s" : ""} · Verified
          </span>
        </div>
      ) : null}
    </article>
  );
}

function VerifiedIcon() {
  return (
    <svg
      width="15"
      height="15"
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden
    >
      <circle cx="12" cy="12" r="10" fill="#0D9488" />
      <path
        d="M7.5 12.5l3 3 6-6"
        stroke="#fff"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function CommentIcon() {
  return (
    <svg
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M5 18l1.5-4A6.5 6.5 0 1 1 9 19.5H5z" />
    </svg>
  );
}

