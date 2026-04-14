import Link from "next/link";

export default function ProjectNotFound() {
  return (
    <main className="min-h-screen bg-cream flex items-center justify-center px-lg">
      <div className="max-w-md text-center">
        <p className="font-sans text-xs uppercase tracking-[0.24em] text-accent mb-md">
          404
        </p>
        <h1 className="font-display text-4xl text-text-primary">
          Project not found
        </h1>
        <p className="mt-md font-serif text-lg text-text-secondary leading-relaxed">
          This project may have been removed, or the link is wrong. Try going
          back to the creator&apos;s profile.
        </p>
        <div className="mt-xl flex justify-center gap-sm">
          <Link
            href="/"
            className="inline-flex items-center justify-center px-lg py-sm rounded-md font-sans text-sm font-medium bg-ink text-cream hover:opacity-90 transition-opacity"
          >
            Go home
          </Link>
        </div>
      </div>
    </main>
  );
}
