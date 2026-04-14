import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { signOut } from "@/app/(auth)/actions";
import { AppShell, MobileAppBar } from "@/components/app/AppShell";
import { FollowButton } from "@/components/profile/FollowButton";
import { ShareButton } from "@/components/profile/ShareButton";
import { ProjectGrid } from "@/components/profile/ProjectGrid";
import { ProfileRealtimeListener } from "@/components/profile/ProfileRealtimeListener";
import { formatCount } from "@/lib/format";
import { createClient } from "@/lib/supabase/server";
import {
  getPublicProfile,
  getPublicProjectsByUser,
  getViewerFollowState,
} from "@/lib/profiles";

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
    <AppShell
      active={isOwnProfile ? "profile" : undefined}
      showTabs={!!viewer}
      profileAvatarUrl={isOwnProfile ? profile.avatar_url : null}
      profileName={profile.name}
      appBar={
        <MobileAppBar
          bordered
          leftSlot={
            !isOwnProfile ? (
              <Link href={viewer ? "/feed" : "/"} className="text-text-primary">
                <ArrowLeftIcon />
              </Link>
            ) : undefined
          }
          rightSlot={
            isOwnProfile ? (
              <form action={signOut}>
                <button type="submit" className="text-text-primary" aria-label="Sign out">
                  <LogOutIcon />
                </button>
              </form>
            ) : undefined
          }
        />
      }
    >
      <section className="px-lg pt-md">
        <div className="flex items-center gap-lg">
          <Avatar url={profile.avatar_url} name={profile.name} />

          <dl className="grid flex-1 grid-cols-3 gap-sm">
            <Stat label="projects" value={profile.project_count} />
            <Stat label="followers" value={profile.follower_count} />
            <Stat label="following" value={profile.following_count} />
          </dl>
        </div>

        <h1 className="mt-md font-sans text-sm font-semibold text-text-primary">
          {profile.name}
        </h1>
        {profile.bio ? (
          <p className="mt-1 font-sans text-sm leading-[1.4] text-text-primary">
            {profile.bio}
          </p>
        ) : null}
      </section>

      <div className="flex gap-sm px-lg py-md">
        {isOwnProfile ? (
          <>
            <Link
              href="/profile/edit"
              className="inline-flex min-h-10 flex-1 items-center justify-center rounded-md border border-border bg-input px-lg py-sm font-sans text-[13px] font-semibold text-text-primary"
            >
              Edit profile
            </Link>
            <ShareButton
              path={profile.handle}
              title={`${profile.name} on Artemys`}
              className="flex-1"
            />
          </>
        ) : (
          <>
            <FollowButton
              handle={profile.handle}
              initialFollowing={initialFollowing}
              className="flex-1"
            />
            <ShareButton
              path={profile.handle}
              title={`${profile.name} on Artemys`}
              className="flex-1"
            />
          </>
        )}
      </div>

      <div className="mb-sm h-px bg-border-light" />

      <ProjectGrid
        projects={projects}
        ownerName={profile.name}
        ownerHandle={profile.handle}
        isOwnProfile={isOwnProfile}
      />
      <ProfileRealtimeListener userId={profile.id} />
    </AppShell>
  );
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div className="text-center">
      <dt className="font-sans text-[17px] font-semibold text-text-primary">
        {formatCount(value)}
      </dt>
      <dd className="mt-[2px] font-sans text-[13px] text-text-primary">{label}</dd>
    </div>
  );
}

function Avatar({ url, name }: { url: string | null; name: string }) {
  const initial = name.slice(0, 1).toUpperCase() || "?";

  return (
    <div className="h-[88px] w-[88px] rounded-full bg-gradient-to-br from-accent to-gold p-1">
      <div className="flex h-full w-full items-center justify-center overflow-hidden rounded-full bg-bg">
        {url ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={url} alt={name} className="h-full w-full object-cover" />
        ) : (
          <span className="font-display text-[28px] text-accent">{initial}</span>
        )}
      </div>
    </div>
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

function LogOutIcon() {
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
      <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
      <path d="M16 17l5-5-5-5" />
      <path d="M21 12H9" />
    </svg>
  );
}

