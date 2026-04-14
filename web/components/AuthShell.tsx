import Link from "next/link";
import type { ReactNode } from "react";

type Props = {
  title: string;
  subtitle?: string;
  eyebrow?: string;
  step?: { current: number; total: number };
  children: ReactNode;
  footer?: ReactNode;
};

export function AuthShell({
  title,
  subtitle,
  eyebrow = "Artemys",
  step,
  children,
  footer,
}: Props) {
  return (
    <main className="min-h-screen w-full flex bg-cream">
      <aside className="hidden lg:flex lg:w-1/2 flex-col justify-between p-12 xl:p-16 bg-ink text-cream">
        <Link
          href="/"
          className="font-script text-5xl leading-none text-gold hover:opacity-90 transition-opacity"
        >
          Artemys
        </Link>
        <div className="max-w-md">
          <p className="font-serif text-3xl xl:text-4xl leading-snug text-cream/90">
            A career wallet for people who build things.
          </p>
          <p className="mt-6 text-sm uppercase tracking-[0.2em] text-gold/80">
            Show your work. Keep it yours.
          </p>
        </div>
        <p className="text-xs text-cream/40 font-sans">
          Built on Base — the blockchain stays invisible.
        </p>
      </aside>

      <section className="flex-1 flex items-center justify-center px-6 py-12 sm:px-10">
        <div className="w-full max-w-md">
          <div className="mb-8">
            <p className="text-xs uppercase tracking-[0.24em] text-accent font-sans mb-6 lg:hidden">
              {eyebrow}
            </p>
            <h1 className="font-display text-[32px] leading-tight tracking-tight text-text-primary">
              {title}
            </h1>
            {subtitle ? (
              <p className="mt-2 font-sans text-base text-text-secondary">
                {subtitle}
              </p>
            ) : null}
            {step ? (
              <div className="mt-5 flex gap-sm">
                {Array.from({ length: step.total }).map((_, i) => (
                  <span
                    key={i}
                    className={`h-1 w-8 rounded-full ${
                      i < step.current ? "bg-accent" : "bg-border-light"
                    }`}
                  />
                ))}
              </div>
            ) : null}
          </div>

          <div className="space-y-md">{children}</div>

          {footer ? (
            <div className="mt-xl text-center font-sans text-sm text-text-secondary">
              {footer}
            </div>
          ) : null}
        </div>
      </section>
    </main>
  );
}
