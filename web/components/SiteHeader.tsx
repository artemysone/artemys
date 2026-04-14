import Link from "next/link";

type Props = {
  isAuthenticated: boolean;
  /** Optional right-slot content override (e.g. custom CTA). Falls back to default nav. */
  rightSlot?: React.ReactNode;
};

export function SiteHeader({ isAuthenticated, rightSlot }: Props) {
  return (
    <header className="border-b border-border-light bg-cream/80 backdrop-blur sticky top-0 z-10">
      <div className="mx-auto max-w-[1100px] px-lg py-md flex items-center justify-between">
        <Link
          href="/"
          className="font-script text-4xl leading-none text-accent hover:opacity-80 transition-opacity"
        >
          Artemys
        </Link>
        {rightSlot ?? <DefaultRightSlot isAuthenticated={isAuthenticated} />}
      </div>
    </header>
  );
}

function DefaultRightSlot({ isAuthenticated }: { isAuthenticated: boolean }) {
  if (isAuthenticated) {
    return (
      <Link
        href="/feed"
        className="font-sans text-sm text-text-secondary hover:text-text-primary"
      >
        Back to app
      </Link>
    );
  }
  return (
    <div className="flex items-center gap-sm">
      <Link
        href="/login"
        className="font-sans text-sm text-text-secondary hover:text-text-primary"
      >
        Sign in
      </Link>
      <Link
        href="/signup"
        className="font-sans text-sm px-md py-[6px] rounded-md bg-ink text-cream hover:opacity-90 transition-opacity"
      >
        Join Artemys
      </Link>
    </div>
  );
}
