import { createClient } from "@/lib/supabase/server";

const UUID_REGEX =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export function isUuid(value: string): boolean {
  return UUID_REGEX.test(value);
}

export type AuthorLite = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
};

export type TagLite = { id: string; name: string };

export type CollaboratorLite = {
  user_id: string;
  role: string;
  status: "pending" | "accepted" | "rejected";
  profile: AuthorLite;
};

export type MediaItem = {
  id: string;
  media_url: string;
  media_type: "image" | "video";
  thumbnail_url: string | null;
  sort_order: number;
};

export type PublicProjectDetail = {
  id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  demo_url: string | null;
  repo_url: string | null;
  tech_stack: string[];
  created_at: string;
  author: AuthorLite;
  tags: TagLite[];
  collaborators: CollaboratorLite[];
  media: MediaItem[];
  like_count: number;
  comment_count: number;
};

type RawProjectRow = {
  id: string;
  user_id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  demo_url: string | null;
  repo_url: string | null;
  tech_stack: string[] | null;
  created_at: string;
  profiles: AuthorLite;
  project_tags: { tags: TagLite }[] | null;
  collaborators:
    | {
        user_id: string;
        role: string;
        status: CollaboratorLite["status"];
        profiles: AuthorLite;
      }[]
    | null;
};

export async function getPublicProjectDetail(
  projectId: string,
): Promise<PublicProjectDetail | null> {
  if (!isUuid(projectId)) return null;

  const supabase = createClient();

  const { data, error } = await supabase
    .from("projects")
    .select(
      `
      id, user_id, title, description, media_url, media_type, media_format,
      thumbnail_url, demo_url, repo_url, tech_stack, created_at,
      profiles!projects_user_id_fkey(id, name, handle, avatar_url),
      project_tags(tags(id, name)),
      collaborators(user_id, role, status, profiles!collaborators_user_id_fkey(id, name, handle, avatar_url))
    `,
    )
    .eq("id", projectId)
    .maybeSingle<RawProjectRow>();
  if (error) throw error;
  if (!data) return null;

  const [media, likes, comments] = await Promise.all([
    supabase
      .from("project_media")
      .select("id, media_url, media_type, thumbnail_url, sort_order")
      .eq("project_id", projectId)
      .order("sort_order", { ascending: true }),
    supabase
      .from("likes")
      .select("user_id", { count: "exact", head: true })
      .eq("project_id", projectId),
    supabase
      .from("comments")
      .select("id", { count: "exact", head: true })
      .eq("project_id", projectId),
  ]);
  if (media.error) throw media.error;

  return {
    id: data.id,
    title: data.title,
    description: data.description,
    media_url: data.media_url,
    media_type: data.media_type,
    media_format: data.media_format,
    thumbnail_url: data.thumbnail_url,
    demo_url: data.demo_url,
    repo_url: data.repo_url,
    tech_stack: data.tech_stack ?? [],
    created_at: data.created_at,
    author: data.profiles,
    tags: (data.project_tags ?? []).map((pt) => pt.tags),
    collaborators: (data.collaborators ?? [])
      .filter((c) => c.status !== "rejected")
      .map((c) => ({
        user_id: c.user_id,
        role: c.role,
        status: c.status,
        profile: c.profiles,
      })),
    media: (media.data ?? []) as MediaItem[],
    like_count: likes.count ?? 0,
    comment_count: comments.count ?? 0,
  };
}

export type PublicComment = {
  id: string;
  text: string;
  created_at: string;
  user_id: string;
  author: AuthorLite;
};

type RawCommentRow = {
  id: string;
  text: string;
  created_at: string;
  user_id: string;
  profiles: AuthorLite;
};

export async function getProjectComments(
  projectId: string,
): Promise<PublicComment[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("comments")
    .select(
      "id, text, created_at, user_id, profiles(id, name, handle, avatar_url)",
    )
    .eq("project_id", projectId)
    .order("created_at", { ascending: true })
    .returns<RawCommentRow[]>();
  if (error) throw error;
  return (data ?? []).map((c) => ({
    id: c.id,
    text: c.text,
    created_at: c.created_at,
    user_id: c.user_id,
    author: c.profiles,
  }));
}

export async function getViewerLikeState(
  viewerId: string,
  projectId: string,
): Promise<boolean> {
  const supabase = createClient();
  const { data } = await supabase
    .from("likes")
    .select("user_id")
    .eq("user_id", viewerId)
    .eq("project_id", projectId)
    .maybeSingle();
  return !!data;
}
