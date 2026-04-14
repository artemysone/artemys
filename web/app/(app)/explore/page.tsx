import Link from "next/link";
import type { ReactNode } from "react";
import { AppShell } from "@/components/app/AppShell";
import { AvatarCircle } from "@/components/app/AvatarCircle";
import { ProjectPreviewCard } from "@/components/app/ProjectPreviewCard";
import { getViewerIdentity } from "@/lib/app-path";
import {
  getExploreProjects,
  getProjectsByCategory,
  getTags,
  searchProfiles,
  searchProjects,
} from "@/lib/explore";
import { createClient } from "@/lib/supabase/server";

type SearchParams = {
  q?: string;
  tag?: string;
};

export default async function ExplorePage({
  searchParams,
}: {
  searchParams: SearchParams;
}) {
  const query = searchParams.q?.trim() ?? "";
  const selectedTag = searchParams.tag?.trim() ?? "";
  const isSearching = query.length >= 2;

  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  const [tags, profiles, projects, viewer] = await Promise.all([
    getTags(),
    isSearching ? searchProfiles(query) : Promise.resolve([]),
    isSearching
      ? searchProjects(query)
      : selectedTag
        ? getProjectsByCategory(selectedTag)
        : getExploreProjects(12),
    user ? getViewerIdentity(user.id) : Promise.resolve(null),
  ]);

  const selectedTagName = tags.find((t) => t.id === selectedTag)?.name;
  const trending = !isSearching && !selectedTag ? projects.slice(0, 4) : [];
  const newWork = !isSearching && !selectedTag ? projects.slice(4) : projects;

  return (
    <AppShell
      active="explore"
      profileAvatarUrl={viewer?.avatarUrl ?? null}
      profileName={viewer?.name ?? "Profile"}
    >
      <form action="/explore" className="px-lg pb-md pt-sm">
        <label className="flex items-center gap-sm rounded-[12px] bg-input px-[13px] py-md text-text-tertiary">
          <SearchIcon />
          <input
            type="search"
            name="q"
            defaultValue={query}
            placeholder="Search projects, people, tags..."
            className="w-full bg-transparent font-sans text-[15px] text-text-primary outline-none placeholder:text-text-tertiary"
          />
        </label>
      </form>

      {!isSearching ? (
        <>
          <div className="flex gap-sm overflow-x-auto px-lg pb-lg scrollbar-none [-ms-overflow-style:none] [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
            <Chip href="/explore" active={!selectedTag}>
              All
            </Chip>
            {tags.map((tag) => (
              <Chip
                key={tag.id}
                href={`/explore?tag=${encodeURIComponent(tag.id)}`}
                active={selectedTag === tag.id}
              >
                {tag.name}
              </Chip>
            ))}
          </div>

          {selectedTag ? (
            newWork.length === 0 ? (
              <p className="px-lg pt-xxl text-center font-sans text-[15px] text-text-tertiary">
                No projects with this tag yet
              </p>
            ) : (
              <>
                <h2 className="px-lg pb-md font-display text-lg text-text-primary">
                  {selectedTagName}
                </h2>
                <ExploreGrid projects={newWork} />
              </>
            )
          ) : trending.length === 0 && newWork.length === 0 ? (
            <p className="px-lg pt-xxl text-center font-sans text-[15px] text-text-tertiary">
              No projects to explore yet
            </p>
          ) : (
            <>
              {trending.length > 0 ? (
                <>
                  <h2 className="px-lg pb-md font-display text-lg text-text-primary">
                    Trending This Week
                  </h2>
                  <ExploreGrid projects={trending} />
                </>
              ) : null}
              {newWork.length > 0 ? (
                <>
                  <h2 className="px-lg pb-md pt-xs font-display text-lg text-text-primary">
                    New & Noteworthy
                  </h2>
                  <ExploreGrid projects={newWork} indexOffset={trending.length} />
                </>
              ) : null}
            </>
          )}
        </>
      ) : (
        <div className="space-y-xl px-lg pb-lg">
          <section>
            <h2 className="font-display text-[19px] text-text-primary">Builders</h2>
            {profiles.length === 0 ? (
              <p className="mt-sm font-sans text-sm text-text-secondary">
                No builders matched “{query}”.
              </p>
            ) : (
              <div className="mt-md grid gap-sm">
                {profiles.map((profile) => (
                  <Link
                    key={profile.id}
                    href={`/${profile.handle}`}
                    className="flex items-start gap-sm rounded-[18px] border border-border-light bg-card p-md"
                  >
                    <AvatarCircle
                      url={profile.avatar_url}
                      name={profile.name}
                      size={40}
                    />
                    <div className="min-w-0">
                      <div className="font-sans text-sm font-semibold text-text-primary">
                        {profile.name}
                      </div>
                      <div className="font-sans text-xs text-accent">
                        @{profile.handle}
                      </div>
                      {profile.bio ? (
                        <p className="mt-xs line-clamp-2 font-sans text-sm text-text-secondary">
                          {profile.bio}
                        </p>
                      ) : null}
                    </div>
                  </Link>
                ))}
              </div>
            )}
          </section>

          <section>
            <h2 className="font-display text-[19px] text-text-primary">Projects</h2>
            {projects.length === 0 ? (
              <p className="mt-sm font-sans text-sm text-text-secondary">
                No projects matched “{query}”.
              </p>
            ) : (
              <div className="mt-md space-y-2">
                {projects.map((project) => (
                  <ProjectPreviewCard key={project.id} project={project} />
                ))}
              </div>
            )}
          </section>
        </div>
      )}
    </AppShell>
  );
}

function Chip({
  href,
  active,
  children,
}: {
  href: string;
  active: boolean;
  children: ReactNode;
}) {
  return (
    <Link
      href={href}
      className={`shrink-0 rounded-full border px-md py-sm font-sans text-sm font-medium transition-colors ${
        active
          ? "border-text-primary bg-text-primary text-white"
          : "border-border bg-card text-text-secondary"
      }`}
    >
      {children}
    </Link>
  );
}

const GRADIENTS: string[] = [
  "linear-gradient(to top right, #D946EF, #A855F7, #7C3AED)",
  "linear-gradient(to top right, #14B8A6, #0D9488, #047857)",
  "linear-gradient(to top right, #F97316, #FB923C, #F59E0B)",
  "linear-gradient(to top right, #475569, #334155, #1E293B)",
  "linear-gradient(to top right, #3B82F6, #6366F1, #8B5CF6)",
  "linear-gradient(to top right, #EC4899, #F472B6, #F9A8D4)",
  "linear-gradient(to top right, #10B981, #06B6D4, #0EA5E9)",
  "linear-gradient(to top right, #E11D48, #BE185D, #9333EA)",
];

function ExploreGrid({
  projects,
  indexOffset = 0,
}: {
  projects: Array<{
    id: string;
    title: string;
    media_url: string | null;
    thumbnail_url: string | null;
    media_type: "image" | "video";
    profiles: { handle: string };
  }>;
  indexOffset?: number;
}) {
  return (
    <div className="mb-xl grid grid-cols-2 gap-[2px] px-lg">
      {projects.map((project, i) => (
        <ExploreTile
          key={project.id}
          project={project}
          gradient={GRADIENTS[(i + indexOffset) % GRADIENTS.length]}
        />
      ))}
    </div>
  );
}

function ExploreTile({
  project,
  gradient,
}: {
  project: {
    id: string;
    title: string;
    media_url: string | null;
    thumbnail_url: string | null;
    media_type: "image" | "video";
    profiles: { handle: string };
  };
  gradient: string;
}) {
  const imageUrl =
    project.thumbnail_url ??
    (project.media_type !== "video" ? project.media_url : null);

  return (
    <Link
      href={`/${project.profiles.handle}/${project.id}`}
      className="relative aspect-square overflow-hidden rounded-sm"
      style={{ background: gradient }}
    >
      {imageUrl ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={imageUrl} alt={project.title} className="h-full w-full object-cover" />
      ) : (
        <span className="absolute inset-0 flex items-center justify-center text-white/85">
          <ImageIcon />
        </span>
      )}
      {project.media_type === "video" ? (
        <span className="absolute right-[6px] top-[6px] grid h-5 w-5 place-items-center rounded-full bg-black/45">
          <PlayIcon />
        </span>
      ) : null}
    </Link>
  );
}

function ImageIcon() {
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <circle cx="9" cy="10" r="1.3" />
      <path d="M21 16l-5-5-8 8" />
    </svg>
  );
}

function PlayIcon() {
  return (
    <svg width="11" height="11" viewBox="0 0 24 24" fill="#fff" aria-hidden>
      <path d="M8 5v14l11-7z" />
    </svg>
  );
}

function SearchIcon() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <circle cx="11" cy="11" r="6" />
      <path d="M20 20l-4.5-4.5" />
    </svg>
  );
}
