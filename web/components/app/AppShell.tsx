import Link from "next/link";
import type { ReactNode } from "react";
import { StatusBarClock } from "./StatusBarClock";

export type TabKey = "feed" | "explore" | "notifications" | "profile" | "create";

type Props = {
  active?: TabKey;
  children: ReactNode;
  appBar?: ReactNode;
  showTabs?: boolean;
  profileAvatarUrl?: string | null;
  profileName?: string;
};

export function AppShell({
  active,
  children,
  appBar,
  showTabs = true,
  profileAvatarUrl,
  profileName = "Profile",
}: Props) {
  return (
    <main className="min-h-screen bg-[radial-gradient(circle_at_top_left,rgba(242,204,143,0.42),transparent_26%),radial-gradient(circle_at_top_right,rgba(224,122,95,0.16),transparent_24%),linear-gradient(180deg,#fffaf5_0%,#f6efe7_54%,#efe3d5_100%)] px-3 py-4 sm:px-6 sm:py-8">
      <div className="mx-auto flex min-h-[calc(100vh-2rem)] max-w-[480px] flex-col items-center justify-center gap-lg">
        <div className="w-full rounded-[36px] bg-white/45 p-2 backdrop-blur md:rounded-[56px] md:p-[18px]">
          <div className="rounded-[40px] bg-[#090807] p-2 shadow-[inset_0_0_0_1px_rgba(255,255,255,0.06)] md:rounded-[52px]">
            <div className="relative flex h-[min(844px,calc(100svh-2rem))] flex-col overflow-hidden rounded-[34px] bg-bg md:rounded-[44px]">
              <div className="pointer-events-none absolute left-1/2 top-[10px] z-20 h-9 w-[126px] -translate-x-1/2 rounded-full bg-black shadow-[inset_0_0_0_1px_rgba(255,255,255,0.04)]" />

              <div className="relative z-10 flex h-[54px] shrink-0 items-end justify-between px-7 pb-[7px] font-sans text-[15px] font-semibold text-text-primary">
                <StatusBarClock />
                <div className="flex items-center gap-[6px] text-text-primary">
                  <SignalIcon />
                  <WifiIcon />
                  <BatteryIcon />
                </div>
              </div>

              {appBar ?? <MobileAppBar />}

              <div className="min-h-0 flex-1 overflow-y-auto overflow-x-hidden bg-bg">
                {children}
              </div>

              {showTabs ? (
                <BottomTabs
                  active={active}
                  profileAvatarUrl={profileAvatarUrl}
                  profileName={profileName}
                />
              ) : null}
            </div>
          </div>
        </div>
      </div>
    </main>
  );
}

type MobileAppBarProps = {
  leftSlot?: ReactNode;
  rightSlot?: ReactNode;
  title?: string;
  bordered?: boolean;
};

export function MobileAppBar({
  leftSlot,
  rightSlot,
  title = "artemys",
  bordered = false,
}: MobileAppBarProps) {
  const isWordmark = title.toLowerCase() === "artemys";

  return (
    <header
      className={`grid min-h-[64px] shrink-0 grid-cols-[32px_1fr_32px] items-center gap-3 bg-white/94 px-lg py-sm backdrop-blur ${
        bordered ? "border-b border-border-light" : ""
      }`}
    >
      <div className="flex h-8 w-8 items-center justify-start">{leftSlot}</div>
      {isWordmark ? (
        <div className="bg-[linear-gradient(90deg,#D4607A_0%,#E89860_100%)] bg-clip-text pb-[6px] text-center font-script text-[44px] leading-[1.1] text-transparent">
          Artemys
        </div>
      ) : (
        <div className="text-center font-display text-[22px] text-text-primary">
          {title}
        </div>
      )}
      <div className="flex h-8 w-8 items-center justify-end">{rightSlot}</div>
    </header>
  );
}

function BottomTabs({
  active,
  profileAvatarUrl,
  profileName,
}: {
  active?: TabKey;
  profileAvatarUrl?: string | null;
  profileName: string;
}) {
  return (
    <nav className="grid h-20 shrink-0 grid-cols-5 items-start border-t border-border bg-white/96 px-2 pb-3 pt-2 backdrop-blur">
      <TabLink href="/feed" label="Feed" active={active === "feed"}>
        <HomeIcon />
      </TabLink>
      <TabLink href="/explore" label="Explore" active={active === "explore"}>
        <SearchIcon />
      </TabLink>
      <TabLink href="/new" label="" active={active === "create"} create>
        <PlusIcon />
      </TabLink>
      <TabLink
        href="/notifications"
        label="Alerts"
        active={active === "notifications"}
      >
        <BellIcon />
      </TabLink>
      <TabLink href="/profile" label="Profile" active={active === "profile"} profile>
        <ProfileDot url={profileAvatarUrl} name={profileName} active={active === "profile"} />
      </TabLink>
    </nav>
  );
}

function TabLink({
  href,
  label,
  active,
  children,
  create = false,
  profile = false,
}: {
  href: string;
  label: string;
  active: boolean;
  children: ReactNode;
  create?: boolean;
  profile?: boolean;
}) {
  return (
    <Link
      href={href}
      className={`flex flex-col items-center gap-[2px] ${
        create ? "text-text-primary" : active ? "text-accent" : "text-text-tertiary"
      }`}
    >
      {create ? (
        <span className="grid h-10 w-10 place-items-center rounded-xl bg-accent text-white shadow-[0_10px_18px_rgba(224,122,95,0.28)]">
          {children}
        </span>
      ) : (
        <span className="grid h-8 w-8 place-items-center">
          {children}
        </span>
      )}
      <span className="font-sans text-[10px]">{label || "\u00a0"}</span>
    </Link>
  );
}

function ProfileDot({
  url,
  name,
  active,
}: {
  url?: string | null;
  name: string;
  active: boolean;
}) {
  const initial = name.slice(0, 1).toUpperCase() || "?";

  return (
    <span
      className={`grid h-8 w-8 place-items-center rounded-full ${
        active ? "border-[1.5px] border-accent p-[1.5px]" : ""
      }`}
    >
      <span className="flex h-full w-full items-center justify-center overflow-hidden rounded-full bg-gradient-to-br from-accent to-gold">
        {url ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={url} alt={name} className="h-full w-full rounded-full object-cover" />
        ) : (
          <span className="font-display text-xs text-white">{initial}</span>
        )}
      </span>
    </span>
  );
}

function HomeIcon() {
  return (
    <svg
      width="23"
      height="23"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M4 10.5L12 4l8 6.5" />
      <path d="M6.5 9.5V20h11V9.5" />
    </svg>
  );
}

function SearchIcon() {
  return (
    <svg
      width="23"
      height="23"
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

function PlusIcon() {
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
      <path d="M12 5v14" />
      <path d="M5 12h14" />
    </svg>
  );
}

function BellIcon() {
  return (
    <svg
      width="23"
      height="23"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M12 4a5 5 0 0 0-5 5v3l-2 4h14l-2-4V9a5 5 0 0 0-5-5z" />
      <path d="M10 17a2 2 0 0 0 4 0" />
    </svg>
  );
}

function SignalIcon() {
  return (
    <svg
      width="17"
      height="17"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M4 17h1.5" />
      <path d="M7 14h1.5" />
      <path d="M10 11h1.5" />
      <path d="M13 8h1.5" />
      <path d="M17 6h1.5" />
    </svg>
  );
}

function WifiIcon() {
  return (
    <svg
      width="17"
      height="17"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M2.5 8.5a12 12 0 0 1 19 0" />
      <path d="M6 12a7.5 7.5 0 0 1 12 0" />
      <path d="M9.5 15.5a3 3 0 0 1 5 0" />
      <circle cx="12" cy="18" r="1.2" fill="currentColor" stroke="none" />
    </svg>
  );
}

function BatteryIcon() {
  return (
    <svg
      width="17"
      height="17"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <rect x="3" y="7" width="16" height="10" rx="2" />
      <path d="M21 10v4" />
    </svg>
  );
}
