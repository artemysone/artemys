import { AppShell } from "@/components/app/AppShell";
import { NotificationRow } from "@/components/app/NotificationRow";
import { PageHero } from "@/components/app/PageHero";
import {
  getNotificationsForUser,
  getUnreadCount,
} from "@/lib/notifications";
import { createClient } from "@/lib/supabase/server";

export default async function NotificationsPage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  const [items, unreadCount] = await Promise.all([
    getNotificationsForUser(user.id),
    getUnreadCount(user.id),
  ]);

  return (
    <AppShell active="notifications">
      <PageHero
        eyebrow="Notifications"
        title="Everything people did around your work"
        description={
          unreadCount > 0
            ? `${unreadCount} unread update${unreadCount === 1 ? "" : "s"} waiting for you.`
            : "You’re caught up right now."
        }
        aside={
          <div className="rounded-[22px] border border-border-light bg-cream/80 px-lg py-md text-left shadow-[0_12px_30px_-24px_rgba(31,27,22,0.22)]">
            <div className="font-display text-3xl text-text-primary">
              {unreadCount}
            </div>
            <div className="mt-xs font-sans text-sm text-text-secondary">
              unread right now
            </div>
          </div>
        }
      />

      {items.length === 0 ? (
        <div className="mt-xxl rounded-xl border border-dashed border-border bg-card p-xl text-center">
          <h2 className="font-display text-2xl text-text-primary">
            No notifications yet
          </h2>
          <p className="mt-sm font-sans text-sm text-text-secondary">
            Likes, follows, comments, and collaborator invites will show up here.
          </p>
        </div>
      ) : (
        <div className="mt-xl grid gap-sm">
          {items.map((notification) => (
            <NotificationRow key={notification.id} notification={notification} />
          ))}
        </div>
      )}
    </AppShell>
  );
}
