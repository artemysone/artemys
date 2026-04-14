import Link from "next/link";
import { AppShell } from "@/components/app/AppShell";
import { AvatarCircle } from "@/components/app/AvatarCircle";
import { PageHero } from "@/components/app/PageHero";
import { ProjectPreviewCard } from "@/components/app/ProjectPreviewCard";
import {
  getExploreProjects,
  getProjectsByCategory,
  getTags,
  searchProfiles,
  searchProjects,
} from "@/lib/explore";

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

  const [tags, profiles, projects] = await Promise.all([
    getTags(),
    isSearching ? searchProfiles(query) : Promise.resolve([]),
    isSearching
      ? searchProjects(query)
      : selectedTag
        ? getProjectsByCategory(selectedTag)
        : getExploreProjects(),
  ]);

  const selectedTagName =
    tags.find((tag) => tag.id === selectedTag)?.name ?? "All";

  return (
    <AppShell active="explore">
      <PageHero
        eyebrow="Explore"
        title="Find builders, projects, and pockets of momentum"
        description="Browse what is new or search directly when you already know the name."
        aside={
          <form action="/explore" className="w-full min-w-0 lg:w-[360px]">
            <input
              type="search"
              name="q"
              defaultValue={query}
              placeholder="Search builders or projects"
              className="w-full rounded-xl border-[1.5px] border-border bg-cream/90 px-lg py-[16px] font-sans text-base text-text-primary outline-none transition focus:border-accent"
            />
          </form>
        }
      />

      {!isSearching ? (
        <div className="mt-lg flex flex-wrap gap-sm">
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
      ) : null}

      {isSearching ? (
        <div className="mt-xl space-y-xxl">
          <section>
            <h2 className="font-display text-2xl text-text-primary">
              Builders
            </h2>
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
                    className="flex items-start gap-md rounded-[22px] border border-border-light bg-card p-md shadow-[0_14px_32px_-26px_rgba(31,27,22,0.24)] hover:border-accent transition-colors"
                  >
                    <AvatarCircle
                      url={profile.avatar_url}
                      name={profile.name}
                      size={48}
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
            <h2 className="font-display text-2xl text-text-primary">
              Projects
            </h2>
            {projects.length === 0 ? (
              <p className="mt-sm font-sans text-sm text-text-secondary">
                No projects matched “{query}”.
              </p>
            ) : (
              <div className="mt-md grid gap-lg md:grid-cols-2">
                {projects.map((project) => (
                  <ProjectPreviewCard key={project.id} project={project} />
                ))}
              </div>
            )}
          </section>
        </div>
      ) : (
        <section className="mt-xl">
          <div className="flex items-center justify-between gap-md">
            <h2 className="font-display text-2xl text-text-primary">
              {selectedTag ? `${selectedTagName} projects` : "Fresh work"}
            </h2>
            <span className="font-sans text-xs uppercase tracking-[0.18em] text-text-tertiary">
              {projects.length} shown
            </span>
          </div>

          {projects.length === 0 ? (
            <p className="mt-sm font-sans text-sm text-text-secondary">
              Nothing in this lane yet.
            </p>
          ) : (
            <div className="mt-md grid gap-lg md:grid-cols-2">
              {projects.map((project) => (
                <ProjectPreviewCard key={project.id} project={project} />
              ))}
            </div>
          )}
        </section>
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
  children: React.ReactNode;
}) {
  return (
    <Link
      href={href}
      className={`rounded-full border px-md py-sm font-sans text-sm transition-colors ${
        active
          ? "border-accent bg-accent-soft text-accent"
          : "border-border bg-card text-text-secondary hover:border-text-tertiary"
      }`}
    >
      {children}
    </Link>
  );
}
