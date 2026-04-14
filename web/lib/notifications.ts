import { createClient } from "@/lib/supabase/server";

export type AppNotification = {
  id: string;
  type: "like" | "follow" | "comment" | "collaborator";
  project_id: string | null;
  collaborator_status: "pending" | "accepted" | "rejected" | null;
  read: boolean;
  created_at: string;
  profiles: {
    id: string;
    name: string;
    handle: string;
    avatar_url: string | null;
  };
  projects: {
    id: string;
    title: string;
    thumbnail_url: string | null;
    profiles: {
      handle: string;
    } | null;
  } | null;
};

export async function getNotificationsForUser(
  userId: string,
  limit = 20,
): Promise<AppNotification[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("notifications")
    .select(
      `
      id,
      type,
      project_id,
      collaborator_status,
      read,
      created_at,
      profiles!notifications_actor_id_fkey(id, name, handle, avatar_url),
      projects!notifications_project_id_fkey(
        id,
        title,
        thumbnail_url,
        profiles!projects_user_id_fkey(handle)
      )
    `,
    )
    .eq("user_id", userId)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<AppNotification[]>();
  if (error) throw error;
  return data ?? [];
}

export async function getUnreadCount(userId: string): Promise<number> {
  const supabase = createClient();
  const { count, error } = await supabase
    .from("notifications")
    .select("id", { count: "exact", head: true })
    .eq("user_id", userId)
    .eq("read", false);
  if (error) throw error;
  return count ?? 0;
}
