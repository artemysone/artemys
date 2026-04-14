import type { Metadata } from "next";
import Link from "next/link";
import { notFound, redirect } from "next/navigation";
import { AppShell, MobileAppBar } from "@/components/app/AppShell";
import { MediaViewer } from "@/components/project/MediaViewer";
import { TagChip } from "@/components/project/TagChip";
import { LikeButton } from "@/components/project/LikeButton";
import { CommentComposer } from "@/components/project/CommentComposer";
import { CommentGate } from "@/components/project/CommentGate";
import { DeleteCommentButton } from "@/components/project/DeleteCommentButton";
import { ShareButton } from "@/components/profile/ShareButton";
import { ProjectRealtimeListener } from "@/components/project/ProjectRealtimeListener";
import { createClient } from "@/lib/supabase/server";
import {
  getProjectComments,
  getPublicProjectDetail,
  getViewerLikeState,
  isUuid,
  type MediaItem,
  type PublicProjectDetail,
} from "@/lib/project";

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
    <AppShell
      showTabs={!!viewer}
      appBar={
        <MobileAppBar
          title="Project"
          leftSlot={
            <Link href={`/${project.author.handle}`} className="text-text-primary">
              <ArrowLeftIcon />
            </Link>
          }
          bordered
        />
      }
    >
      <div className="space-y-lg px-lg pb-xl pt-sm">
        <MediaViewer media={mediaForViewer} title={project.title} />

        <div className="flex items-center gap-sm">
          <Link href={`/${project.author.handle}`}>
            <AuthorAvatar url={project.author.avatar_url} name={project.author.name} />
          </Link>
          <div className="min-w-0 flex-1">
            <Link
              href={`/${project.author.handle}`}
              className="truncate font-sans text-sm font-semibold text-text-primary"
            >
              {project.author.name}
            </Link>
            <div className="font-sans text-xs text-text-secondary">
              @{project.author.handle} · {timeSince(project.created_at)}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-lg border-t border-border-light pt-sm">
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

        <div>
          <h1 className="font-serif text-[30px] leading-tight text-text-primary">
            {project.title}
          </h1>
          {project.description ? (
            <p className="mt-sm whitespace-pre-wrap font-sans text-sm leading-relaxed text-text-secondary">
              {project.description}
            </p>
          ) : null}
        </div>

        {project.demo_url || project.repo_url ? (
          <div className="flex flex-wrap gap-sm">
            {project.demo_url ? (
              <ExternalLink url={project.demo_url} label="Live demo" />
            ) : null}
            {project.repo_url ? (
              <ExternalLink url={project.repo_url} label="Repo" />
            ) : null}
          </div>
        ) : null}

        {project.tech_stack.length > 0 || project.tags.length > 0 ? (
          <div className="flex flex-wrap gap-[6px]">
            {project.tech_stack.map((item) => (
              <TagChip key={`stack-${item}`} label={item} />
            ))}
            {project.tags.map((tag) => (
              <TagChip key={`tag-${tag.id}`} label={tag.name} variant="accent" />
            ))}
          </div>
        ) : null}

        {project.collaborators.length > 0 ? (
          <section>
            <h2 className="mb-md font-display text-lg text-text-primary">Collaborators</h2>
            <ul className="grid gap-sm">
              {project.collaborators.map((c) => (
                <li key={c.user_id}>
                  <Link
                    href={`/${c.profile.handle}`}
                    className="flex items-center gap-sm rounded-[16px] border border-border-light bg-card px-md py-sm"
                  >
                    <AuthorAvatar
                      url={c.profile.avatar_url}
                      name={c.profile.name}
                      size={32}
                    />
                    <div className="min-w-0">
                      <p className="truncate font-sans text-sm font-semibold text-text-primary">
                        {c.profile.name}
                      </p>
                      <div className="flex flex-wrap items-center gap-sm">
                        {c.role ? (
                          <span className="font-sans text-xs text-text-secondary">
                            {c.role}
                          </span>
                        ) : null}
                        <span
                          className={`rounded-full px-sm py-[3px] font-sans text-[11px] ${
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

        <section>
          <h2 className="mb-md font-display text-lg text-text-primary">
            Comments {comments.length > 0 ? `(${comments.length})` : ""}
          </h2>

          {viewer ? (
            <CommentComposer handle={project.author.handle} projectId={project.id} />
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
                <li key={comment.id} className="flex items-start gap-sm py-md">
                  <Link href={`/${comment.author.handle}`} className="shrink-0">
                    <AuthorAvatar
                      url={comment.author.avatar_url}
                      name={comment.author.name}
                      size={36}
                    />
                  </Link>
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-sm">
                      <Link
                        href={`/${comment.author.handle}`}
                        className="font-sans text-sm font-semibold text-text-primary"
                      >
                        {comment.author.name}
                      </Link>
                      <time className="font-sans text-xs text-text-tertiary">
                        {timeSince(comment.created_at)}
                      </time>
                    </div>
                    <p className="mt-[2px] whitespace-pre-wrap break-words font-sans text-sm leading-relaxed text-text-primary">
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
      <ProjectRealtimeListener projectId={project.id} />
    </AppShell>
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
      className="flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-gold/30"
      style={{ width: size, height: size }}
    >
      {url ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={url} alt={name} className="h-full w-full object-cover" />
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
      className="inline-flex min-h-10 items-center gap-xs rounded-md border border-border bg-input px-md py-sm font-sans text-sm text-text-primary"
    >
      <span>{label}</span>
      <span aria-hidden className="text-text-tertiary">
        ↗
      </span>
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

function ArrowLeftIcon() {
  return (
    <svg
      width="22"
      height="22"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M15 18l-6-6 6-6" />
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
