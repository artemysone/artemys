import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { createClient } from "@/lib/supabase/server";
import {
  getPublicProfile,
  getPublicProjectsByUser,
  getViewerFollowState,
} from "@/lib/profiles";
import { FollowButton } from "@/components/profile/FollowButton";
import { ShareButton } from "@/components/profile/ShareButton";
import { ProjectGrid } from "@/components/profile/ProjectGrid";
import { SiteHeader } from "@/components/SiteHeader";

export const revalidate = 60;

type Params = { handle: string };

export async function generateMetadata({
  params,
}: {
  params: Params;
}): Promise<Metadata> {
  const profile = await getPublicProfile(params.handle);
  if (!profile) {
    return { title: "Not found — Artemys" };
  }
  const title = `${profile.name} (@${profile.handle}) — Artemys`;
  const description = profile.bio
    ? profile.bio
    : `${profile.name} is building on Artemys. See their projects.`;
  const url = `/${profile.handle}`;

  return {
    title,
    description,
    openGraph: {
      type: "profile",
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

export default async function ProfilePage({ params }: { params: Params }) {
  const profile = await getPublicProfile(params.handle);
  if (!profile) notFound();

  const projects = await getPublicProjectsByUser(profile.id);

  const supabase = createClient();
  const {
    data: { user: viewer },
  } = await supabase.auth.getUser();

  const isOwnProfile = !!viewer && viewer.id === profile.id;
  const initialFollowing =
    !!viewer && !isOwnProfile
      ? await getViewerFollowState(viewer.id, profile.id)
      : false;

  return (
    <main className="min-h-screen bg-cream">
      <SiteHeader isAuthenticated={!!viewer} />

      <div className="mx-auto max-w-[960px] px-lg pt-xxl pb-xxl">
        <section className="flex flex-col sm:flex-row gap-lg sm:gap-xl items-start">
          <Avatar
            url={profile.avatar_url}
            name={profile.name}
            className="shrink-0"
          />

          <div className="flex-1 min-w-0">
            <h1 className="font-display text-4xl sm:text-5xl leading-[1.05] tracking-tight text-text-primary">
              {profile.name}
            </h1>
            <p className="mt-xs font-sans text-base text-accent">
              @{profile.handle}
            </p>

            {profile.bio ? (
              <p className="mt-md font-serif text-lg leading-relaxed text-text-primary/85 max-w-xl">
                {profile.bio}
              </p>
            ) : null}

            <dl className="mt-lg flex gap-xl">
              <Stat label="Projects" value={profile.project_count} />
              <Stat label="Followers" value={profile.follower_count} />
              <Stat label="Following" value={profile.following_count} />
            </dl>

            <div className="mt-lg flex flex-wrap items-center gap-sm">
              {isOwnProfile ? (
                <>
                  <Link
                    href="/profile/edit"
                    className="inline-flex items-center justify-center px-lg py-sm rounded-md font-sans text-sm font-medium bg-input text-text-primary border border-border hover:bg-border-light transition-colors"
                  >
                    Edit profile
                  </Link>
                  <ShareButton
                    path={profile.handle}
                    title={`${profile.name} on Artemys`}
                  />
                </>
              ) : (
                <>
                  <FollowButton
                    handle={profile.handle}
                    initialFollowing={initialFollowing}
                  />
                  <ShareButton
                    path={profile.handle}
                    title={`${profile.name} on Artemys`}
                  />
                </>
              )}
            </div>
          </div>
        </section>

        <div className="my-xxl h-px bg-border-light" />

        <section>
          <h2 className="font-display text-2xl text-text-primary mb-lg">
            Projects
          </h2>
          <ProjectGrid
            projects={projects}
            ownerName={profile.name}
            ownerHandle={profile.handle}
            isOwnProfile={isOwnProfile}
          />
        </section>
      </div>

      <footer className="border-t border-border-light py-lg">
        <p className="mx-auto max-w-[960px] px-lg font-sans text-xs text-text-tertiary">
          Artemys — the career wallet for people who build things.
        </p>
      </footer>
    </main>
  );
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <dt className="font-sans text-xs uppercase tracking-[0.18em] text-text-tertiary">
        {label}
      </dt>
      <dd className="mt-[2px] font-display text-xl text-text-primary">
        {formatCount(value)}
      </dd>
    </div>
  );
}

function Avatar({
  url,
  name,
  className,
}: {
  url: string | null;
  name: string;
  className?: string;
}) {
  const initial = name.slice(0, 1).toUpperCase() || "?";
  return (
    <div
      className={`h-32 w-32 rounded-full overflow-hidden bg-gold/30 ring-4 ring-cream shadow-[0_4px_24px_-8px_rgba(31,27,22,0.18)] flex items-center justify-center ${className ?? ""}`}
    >
      {url ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={url}
          alt={name}
          className="h-full w-full object-cover"
        />
      ) : (
        <span className="font-display text-5xl text-ink/70">{initial}</span>
      )}
    </div>
  );
}

function formatCount(n: number): string {
  if (n < 1000) return String(n);
  if (n < 10_000) return `${(n / 1000).toFixed(1)}k`;
  return `${Math.round(n / 1000)}k`;
}
