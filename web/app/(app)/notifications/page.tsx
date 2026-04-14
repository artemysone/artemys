import { AppShell } from "@/components/app/AppShell";
import { NotificationRow } from "@/components/app/NotificationRow";
import { getViewerIdentity } from "@/lib/app-path";
import { getNotificationsForUser } from "@/lib/notifications";
import { createClient } from "@/lib/supabase/server";

export default async function NotificationsPage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  const [items, viewer] = await Promise.all([
    getNotificationsForUser(user.id),
    getViewerIdentity(user.id),
  ]);

  return (
    <AppShell
      active="notifications"
      profileAvatarUrl={viewer.avatarUrl}
      profileName={viewer.name}
    >
      {items.length === 0 ? (
        <div className="px-xl pt-24 text-center">
          <div className="mx-auto mb-md flex h-[72px] w-[72px] items-center justify-center rounded-full bg-accent-soft">
            <BellIcon />
          </div>
          <h2 className="font-display text-lg text-text-primary">No notifications yet</h2>
          <p className="mx-auto mt-sm max-w-[260px] font-sans text-sm leading-relaxed text-text-secondary">
            Likes, follows, comments, and collaborator invites will show up here.
          </p>
        </div>
      ) : (
        <div className="pb-md">
          {items.map((notification) => (
            <NotificationRow key={notification.id} notification={notification} />
          ))}
        </div>
      )}
    </AppShell>
  );
}

function BellIcon() {
  return (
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
      <path d="M6 8a6 6 0 1 1 12 0c0 7 3 6 3 8H3c0-2 3-1 3-8" />
      <path d="M10 19a2 2 0 0 0 4 0" />
    </svg>
  );
}
