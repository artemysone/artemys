import Link from "next/link";
import type { ReactNode } from "react";
import { signOut } from "@/app/(auth)/actions";

type TabKey = "feed" | "explore" | "notifications" | "profile";

type Props = {
  active: TabKey;
  children: ReactNode;
};

const tabs: { key: TabKey; href: string; label: string }[] = [
  { key: "feed", href: "/feed", label: "Feed" },
  { key: "explore", href: "/explore", label: "Explore" },
  { key: "notifications", href: "/notifications", label: "Notifications" },
  { key: "profile", href: "/profile", label: "Profile" },
];

export function AppShell({ active, children }: Props) {
  return (
    <div className="relative min-h-screen overflow-x-hidden bg-cream">
      <div className="pointer-events-none absolute left-[-120px] top-[120px] h-[280px] w-[280px] rounded-full bg-gold/30 blur-[72px]" />
      <div className="pointer-events-none absolute right-[-100px] top-[280px] h-[320px] w-[320px] rounded-full bg-accent-soft blur-[84px]" />
      <header className="sticky top-0 z-20 border-b border-border-light bg-cream/90 backdrop-blur">
        <div className="mx-auto flex max-w-[1100px] items-center justify-between gap-md px-lg py-md">
          <div className="flex items-center gap-lg">
            <Link
              href="/feed"
              className="font-script text-4xl leading-none text-accent hover:opacity-80 transition-opacity"
            >
              Artemys
            </Link>
            <nav className="hidden md:flex items-center gap-xs rounded-full border border-border-light bg-card p-[4px] shadow-[0_8px_24px_-18px_rgba(31,27,22,0.18)]">
              {tabs.map((tab) => (
                <Link
                  key={tab.key}
                  href={tab.href}
                  className={`rounded-full px-md py-[10px] font-sans text-sm transition-colors ${
                    active === tab.key
                      ? "bg-accent text-white"
                      : "text-text-secondary hover:text-text-primary"
                  }`}
                >
                  {tab.label}
                </Link>
              ))}
            </nav>
          </div>

          <div className="flex items-center gap-sm">
            <Link
              href="/new"
              className="inline-flex items-center justify-center rounded-md bg-ink px-md py-[10px] font-sans text-sm font-medium text-cream hover:opacity-90 transition-opacity"
            >
              New project
            </Link>
            <form action={signOut}>
              <button
                type="submit"
                className="inline-flex items-center justify-center rounded-md border border-border bg-card px-md py-[10px] font-sans text-sm text-text-secondary hover:text-text-primary"
              >
                Sign out
              </button>
            </form>
          </div>
        </div>
      </header>

      <main className="relative mx-auto max-w-[1100px] px-lg pb-[104px] pt-xl md:pb-xxl">
        {children}
      </main>

      <nav className="fixed inset-x-0 bottom-0 z-20 border-t border-border-light bg-cream/95 backdrop-blur md:hidden">
        <div className="mx-auto grid max-w-[1100px] grid-cols-4 px-sm py-sm">
          {tabs.map((tab) => (
            <Link
              key={tab.key}
              href={tab.href}
              className={`flex items-center justify-center rounded-md px-sm py-sm font-sans text-xs ${
                active === tab.key
                  ? "bg-accent-soft text-accent"
                  : "text-text-secondary"
              }`}
            >
              {tab.label}
            </Link>
          ))}
        </div>
      </nav>
    </div>
  );
}
