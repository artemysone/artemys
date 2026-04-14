import { AppShell } from "@/components/app/AppShell";
import { ProjectPreviewCard } from "@/components/app/ProjectPreviewCard";
import { getViewerIdentity } from "@/lib/app-path";
import { getFeedForUser } from "@/lib/feed";
import { createClient } from "@/lib/supabase/server";

export default async function FeedPage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  const [{ items }, viewer] = await Promise.all([
    getFeedForUser(user.id),
    getViewerIdentity(user.id),
  ]);

  return (
    <AppShell
      active="feed"
      profileAvatarUrl={viewer.avatarUrl}
      profileName={viewer.name}
    >
      {items.length === 0 ? (
        <div className="px-xl pt-24 text-center">
          <div className="mx-auto mb-md flex h-[72px] w-[72px] items-center justify-center rounded-full bg-accent-soft">
            <EmptyCubeIcon />
          </div>
          <h2 className="font-display text-lg text-text-primary">Nothing here yet</h2>
          <p className="mx-auto mt-sm max-w-[260px] font-sans text-sm leading-relaxed text-text-secondary">
            Follow a few builders or post your first project to get the feed moving.
          </p>
        </div>
      ) : (
        <div className="space-y-2 pb-lg">
          {items.map((project) => (
            <ProjectPreviewCard key={project.id} project={project} />
          ))}
        </div>
      )}
    </AppShell>
  );
}

function EmptyCubeIcon() {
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
      <path d="M3 7l9-4 9 4v10l-9 4-9-4V7z" />
      <path d="M3 7l9 4 9-4M12 11v10" />
    </svg>
  );
}
