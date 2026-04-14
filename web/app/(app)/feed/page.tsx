import { AppShell } from "@/components/app/AppShell";
import { PageHero } from "@/components/app/PageHero";
import { ProjectPreviewCard } from "@/components/app/ProjectPreviewCard";
import { getFeedForUser } from "@/lib/feed";
import { createClient } from "@/lib/supabase/server";

export default async function FeedPage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  const { items, isDiscover } = await getFeedForUser(user.id);

  return (
    <AppShell active="feed">
      <PageHero
        eyebrow="Feed"
        title="Work from builders you care about"
        description={
          isDiscover
            ? "Your follow graph is still quiet, so this is fresh work from around Artemys."
            : "Recent projects from people you follow, plus your own latest work."
        }
        aside={
          <div className="rounded-[22px] border border-border-light bg-cream/80 px-lg py-md text-left shadow-[0_12px_30px_-24px_rgba(31,27,22,0.22)]">
            <div className="font-display text-3xl text-text-primary">
              {items.length}
            </div>
            <div className="mt-xs font-sans text-sm text-text-secondary">
              project{items.length === 1 ? "" : "s"} in view
            </div>
          </div>
        }
      />

      {items.length === 0 ? (
        <div className="mt-xxl rounded-xl border border-dashed border-border bg-card p-xl text-center">
          <h2 className="font-display text-2xl text-text-primary">
            Nothing here yet
          </h2>
          <p className="mt-sm font-sans text-sm text-text-secondary">
            Follow a few builders or post your first project to get the feed moving.
          </p>
        </div>
      ) : (
        <div className="mt-xl grid gap-lg">
          {items.map((project) => (
            <ProjectPreviewCard key={project.id} project={project} />
          ))}
        </div>
      )}
    </AppShell>
  );
}
