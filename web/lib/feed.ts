import { createClient } from "@/lib/supabase/server";

export type FeedAuthor = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
};

export type FeedCollaborator = {
  user_id: string;
  profiles: {
    name: string;
    avatar_url: string | null;
  };
};

export type FeedProject = {
  id: string;
  user_id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  created_at: string;
  profiles: FeedAuthor;
  like_count: number;
  comment_count: number;
  user_has_liked: boolean;
  collaborators: FeedCollaborator[];
};

type RawFeedProject = Omit<
  FeedProject,
  "like_count" | "comment_count" | "user_has_liked" | "collaborators"
>;

const FEED_SELECT = `
  id,
  user_id,
  title,
  description,
  media_url,
  media_type,
  media_format,
  thumbnail_url,
  created_at,
  profiles!projects_user_id_fkey(id, name, handle, avatar_url)
`;

async function enrichProjects(
  projects: RawFeedProject[],
  viewerId: string | null,
): Promise<FeedProject[]> {
  if (projects.length === 0) return [];

  const supabase = createClient();
  const projectIds = projects.map((project) => project.id);

  const [likes, comments, viewerLikes, collabs] = await Promise.all([
    supabase.from("likes").select("project_id").in("project_id", projectIds),
    supabase.from("comments").select("project_id").in("project_id", projectIds),
    viewerId
      ? supabase
          .from("likes")
          .select("project_id")
          .eq("user_id", viewerId)
          .in("project_id", projectIds)
      : Promise.resolve({ data: [], error: null } as const),
    supabase
      .from("collaborators")
      .select(
        "project_id, user_id, profiles!collaborators_user_id_fkey(name, avatar_url)",
      )
      .eq("status", "accepted")
      .in("project_id", projectIds)
      .returns<
        Array<{
          project_id: string;
          user_id: string;
          profiles: { name: string; avatar_url: string | null } | null;
        }>
      >(),
  ]);

  if (likes.error) throw likes.error;
  if (comments.error) throw comments.error;
  if (viewerLikes.error) throw viewerLikes.error;
  if (collabs.error) throw collabs.error;

  const likeCounts = new Map<string, number>();
  const commentCounts = new Map<string, number>();
  const likedByViewer = new Set<string>();
  const collabsByProject = new Map<string, FeedCollaborator[]>();

  for (const row of likes.data ?? []) {
    likeCounts.set(row.project_id, (likeCounts.get(row.project_id) ?? 0) + 1);
  }

  for (const row of comments.data ?? []) {
    commentCounts.set(
      row.project_id,
      (commentCounts.get(row.project_id) ?? 0) + 1,
    );
  }

  for (const row of viewerLikes.data ?? []) {
    likedByViewer.add(row.project_id);
  }

  for (const row of collabs.data ?? []) {
    if (!row.profiles) continue;
    const list = collabsByProject.get(row.project_id) ?? [];
    list.push({
      user_id: row.user_id,
      profiles: {
        name: row.profiles.name,
        avatar_url: row.profiles.avatar_url,
      },
    });
    collabsByProject.set(row.project_id, list);
  }

  return projects.map((project) => ({
    ...project,
    like_count: likeCounts.get(project.id) ?? 0,
    comment_count: commentCounts.get(project.id) ?? 0,
    user_has_liked: likedByViewer.has(project.id),
    collaborators: collabsByProject.get(project.id) ?? [],
  }));
}

export async function getFeedForUser(
  userId: string,
  limit = 12,
): Promise<{ items: FeedProject[]; isDiscover: boolean }> {
  const supabase = createClient();

  const { data: follows, error: followError } = await supabase
    .from("follows")
    .select("following_id")
    .eq("follower_id", userId);
  if (followError) throw followError;

  const followingIds = new Set([
    userId,
    ...(follows ?? []).map((row) => row.following_id),
  ]);

  const { data: feedProjects, error: feedError } = await supabase
    .from("projects")
    .select(FEED_SELECT)
    .in("user_id", [...followingIds])
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<RawFeedProject[]>();
  if (feedError) throw feedError;

  if ((feedProjects ?? []).length > 0) {
    return {
      items: await enrichProjects(feedProjects ?? [], userId),
      isDiscover: false,
    };
  }

  const { data: discoverProjects, error: discoverError } = await supabase
    .from("projects")
    .select(FEED_SELECT)
    .neq("user_id", userId)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<RawFeedProject[]>();
  if (discoverError) throw discoverError;

  return {
    items: await enrichProjects(discoverProjects ?? [], userId),
    isDiscover: true,
  };
}
