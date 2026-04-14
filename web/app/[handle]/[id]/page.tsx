import type { Metadata } from "next";
import Link from "next/link";
import { notFound, redirect } from "next/navigation";
import { createClient } from "@/lib/supabase/server";
import {
  getProjectComments,
  getPublicProjectDetail,
  getViewerLikeState,
  isUuid,
  type MediaItem,
  type PublicProjectDetail,
} from "@/lib/project";
import { SiteHeader } from "@/components/SiteHeader";
import { MediaViewer } from "@/components/project/MediaViewer";
import { TagChip } from "@/components/project/TagChip";
import { LikeButton } from "@/components/project/LikeButton";
import { CommentComposer } from "@/components/project/CommentComposer";
import { CommentGate } from "@/components/project/CommentGate";
import { DeleteCommentButton } from "@/components/project/DeleteCommentButton";
import { ShareButton } from "@/components/profile/ShareButton";

export const revalidate = 60;

type Params = { handle: string; id: string };

export async function generateMetadata({
  params,
}: {
  params: Params;
}): Promise<Metadata> {
  if (!isUuid(params.id)) return { title: "Not found — Artemys" };

  const project = await getPublicProjectDetail(params.id);
  if (!project) return { title: "Not found — Artemys" };

  const title = `${project.title} by ${project.author.name} — Artemys`;
  const description = project.description
    ? truncate(project.description, 160)
    : `${project.author.name} built ${project.title}. See the project on Artemys.`;
  const url = `/${project.author.handle}/${project.id}`;

  return {
    title,
    description,
    openGraph: {
      type: "article",
      title,
      description,
      url,
      siteName: "Artemys",
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
    },
  };
}

export default async function ProjectDetailPage({
  params,
}: {
  params: Params;
}) {
  if (!isUuid(params.id)) notFound();

  const project = await getPublicProjectDetail(params.id);
  if (!project) notFound();

  // Canonical handle enforcement — if someone lands on /wrongbuilder/[id], redirect.
  if (project.author.handle !== params.handle) {
    redirect(`/${project.author.handle}/${project.id}`);
  }

  const supabase = createClient();
  const {
    data: { user: viewer },
  } = await supabase.auth.getUser();

  const isOwner = !!viewer && viewer.id === project.author.id;
  const initialLiked =
    viewer && !isOwner
      ? await getViewerLikeState(viewer.id, project.id)
      : false;
  const comments = await getProjectComments(project.id);

  const mediaForViewer = buildMediaForViewer(project);
  const canonicalPath = `/${project.author.handle}/${project.id}`;

  return (
    <main className="min-h-screen bg-cream">
      <SiteHeader isAuthenticated={!!viewer} />

      <div className="mx-auto max-w-[1100px] px-lg pt-lg pb-xxl">
        <Link
          href={`/${project.author.handle}`}
          className="inline-flex items-center gap-xs font-sans text-sm text-text-secondary hover:text-text-primary mb-lg"
        >
          <span aria-hidden>←</span>
          <span>Back to @{project.author.handle}</span>
        </Link>

        <div className="grid grid-cols-1 lg:grid-cols-5 gap-xl">
          <div className="lg:col-span-3">
            <MediaViewer media={mediaForViewer} title={project.title} />
          </div>

          <aside className="lg:col-span-2 flex flex-col gap-md">
            <Link
              href={`/${project.author.handle}`}
              className="flex items-center gap-sm group"
            >
              <AuthorAvatar
                url={project.author.avatar_url}
                name={project.author.name}
              />
              <div className="min-w-0">
                <p className="font-sans text-sm font-semibold text-text-primary group-hover:text-accent transition-colors truncate">
                  {project.author.name}
                </p>
                <p className="font-sans text-xs text-text-secondary truncate">
                  @{project.author.handle}
                </p>
              </div>
            </Link>

            <h1 className="font-serif font-bold text-3xl leading-tight text-text-primary">
              {project.title}
            </h1>

            {project.description ? (
              <p className="font-sans text-[15px] leading-relaxed text-text-secondary whitespace-pre-wrap">
                {project.description}
              </p>
            ) : null}

            {(project.demo_url || project.repo_url) ? (
              <div className="flex flex-wrap gap-sm">
                {project.demo_url ? (
                  <ExternalLink url={project.demo_url} label="Live demo" />
                ) : null}
                {project.repo_url ? (
                  <ExternalLink url={project.repo_url} label="Repo" />
                ) : null}
              </div>
            ) : null}

            {(project.tech_stack.length > 0 || project.tags.length > 0) ? (
              <div className="flex flex-wrap gap-[6px]">
                {project.tech_stack.map((item) => (
                  <TagChip key={`stack-${item}`} label={item} />
                ))}
                {project.tags.map((tag) => (
                  <TagChip
                    key={`tag-${tag.id}`}
                    label={tag.name}
                    variant="accent"
                  />
                ))}
              </div>
            ) : null}

            <div className="flex items-center gap-lg pt-sm border-t border-border-light">
              <LikeButton
                handle={project.author.handle}
                projectId={project.id}
                initialLiked={initialLiked}
                initialCount={project.like_count}
              />
              <span className="inline-flex items-center gap-[6px] font-sans text-sm text-text-secondary">
                <CommentIcon />
                {project.comment_count}
              </span>
              <div className="ml-auto">
                <ShareButton
                  path={`${project.author.handle}/${project.id}`}
                  title={`${project.title} by ${project.author.name}`}
                />
              </div>
            </div>
          </aside>
        </div>

        {project.collaborators.length > 0 ? (
          <section className="mt-xxl">
            <h2 className="font-display text-xl text-text-primary mb-md">
              Collaborators
            </h2>
            <ul className="flex flex-wrap gap-md">
              {project.collaborators.map((c) => (
                <li key={c.user_id}>
                  <Link
                    href={`/${c.profile.handle}`}
                    className="flex items-center gap-sm rounded-md bg-card border border-border-light px-md py-sm hover:border-accent transition-colors"
                  >
                    <AuthorAvatar
                      url={c.profile.avatar_url}
                      name={c.profile.name}
                      size={32}
                    />
                    <div>
                      <p className="font-sans text-sm font-semibold text-text-primary">
                        {c.profile.name}
                      </p>
                      <div className="flex items-center gap-sm">
                        {c.role ? (
                          <span className="font-sans text-xs text-text-secondary">
                            {c.role}
                          </span>
                        ) : null}
                        <span
                          className={`font-sans text-[10px] uppercase tracking-[0.12em] px-sm py-[1px] rounded-full ${
                            c.status === "pending"
                              ? "bg-input text-text-secondary"
                              : "bg-accent-soft text-accent"
                          }`}
                        >
                          {c.status === "pending" ? "Pending" : "Confirmed"}
                        </span>
                      </div>
                    </div>
                  </Link>
                </li>
              ))}
            </ul>
          </section>
        ) : null}

        <section className="mt-xxl">
          <h2 className="font-display text-xl text-text-primary mb-md">
            Comments {comments.length > 0 ? `(${comments.length})` : ""}
          </h2>

          {viewer ? (
            <CommentComposer
              handle={project.author.handle}
              projectId={project.id}
            />
          ) : (
            <CommentGate redirectTo={canonicalPath} />
          )}

          {comments.length === 0 ? (
            <p className="mt-lg font-sans text-sm text-text-tertiary">
              No comments yet. Be the first.
            </p>
          ) : (
            <ul className="mt-lg divide-y divide-border-light">
              {comments.map((comment) => (
                <li key={comment.id} className="py-md flex items-start gap-sm">
                  <Link href={`/${comment.author.handle}`} className="shrink-0">
                    <AuthorAvatar
                      url={comment.author.avatar_url}
                      name={comment.author.name}
                      size={36}
                    />
                  </Link>
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-sm">
                      <Link
                        href={`/${comment.author.handle}`}
                        className="font-sans text-sm font-semibold text-text-primary hover:text-accent transition-colors"
                      >
                        {comment.author.name}
                      </Link>
                      <time className="font-sans text-xs text-text-tertiary">
                        {timeSince(comment.created_at)}
                      </time>
                    </div>
                    <p className="mt-[2px] font-sans text-sm text-text-primary leading-relaxed whitespace-pre-wrap break-words">
                      {comment.text}
                    </p>
                  </div>
                  {viewer?.id === comment.user_id ? (
                    <DeleteCommentButton
                      handle={project.author.handle}
                      projectId={project.id}
                      commentId={comment.id}
                    />
                  ) : null}
                </li>
              ))}
            </ul>
          )}
        </section>
      </div>

      <footer className="border-t border-border-light py-lg">
        <p className="mx-auto max-w-[1100px] px-lg font-sans text-xs text-text-tertiary">
          Artemys — the career wallet for people who build things.
        </p>
      </footer>
    </main>
  );
}

function AuthorAvatar({
  url,
  name,
  size = 40,
}: {
  url: string | null;
  name: string;
  size?: number;
}) {
  const initial = name.slice(0, 1).toUpperCase() || "?";
  return (
    <div
      className="rounded-full overflow-hidden bg-gold/30 flex items-center justify-center shrink-0"
      style={{ width: size, height: size }}
    >
      {url ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={url}
          alt={name}
          className="h-full w-full object-cover"
        />
      ) : (
        <span className="font-display text-ink/70" style={{ fontSize: size / 2 }}>
          {initial}
        </span>
      )}
    </div>
  );
}

function ExternalLink({ url, label }: { url: string; label: string }) {
  return (
    <a
      href={url}
      target="_blank"
      rel="noopener noreferrer"
      className="inline-flex items-center gap-xs px-md py-sm rounded-md bg-input border border-border hover:border-accent font-sans text-sm text-text-primary transition-colors"
    >
      <span>{label}</span>
      <span aria-hidden className="text-text-tertiary">↗</span>
    </a>
  );
}

function CommentIcon() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
    </svg>
  );
}

function buildMediaForViewer(project: PublicProjectDetail) {
  if (project.media_format === "video") {
    const videoUrl = pickVideoUrl(project);
    return {
      format: "video" as const,
      url: videoUrl ?? "",
      thumbnailUrl: project.thumbnail_url,
    };
  }
  const items = collectGalleryItems(project);
  return { format: "gallery" as const, items };
}

function pickVideoUrl(project: PublicProjectDetail): string | null {
  const fromMedia = project.media.find((m) => m.media_type === "video");
  return fromMedia?.media_url ?? project.media_url ?? null;
}

function collectGalleryItems(
  project: PublicProjectDetail,
): { id: string; url: string }[] {
  if (project.media.length > 0) {
    return project.media.map((m: MediaItem) => ({
      id: m.id,
      url: m.media_url,
    }));
  }
  if (project.media_url) {
    return [{ id: project.id, url: project.media_url }];
  }
  return [];
}

function truncate(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, max - 1).trimEnd()}…`;
}

function timeSince(iso: string): string {
  const seconds = Math.floor((Date.now() - new Date(iso).getTime()) / 1000);
  if (seconds < 60) return "just now";
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes}m`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h`;
  const days = Math.floor(hours / 24);
  if (days < 7) return `${days}d`;
  const weeks = Math.floor(days / 7);
  if (weeks < 5) return `${weeks}w`;
  const months = Math.floor(days / 30);
  if (months < 12) return `${months}mo`;
  const years = Math.floor(days / 365);
  return `${years}y`;
}
