import type { ReactNode } from "react";

type Props = {
  eyebrow: string;
  title: string;
  description: string;
  aside?: ReactNode;
};

export function PageHero({ eyebrow, title, description, aside }: Props) {
  return (
    <section className="relative overflow-hidden rounded-[28px] border border-border-light bg-card p-xl shadow-[0_16px_40px_-24px_rgba(31,27,22,0.28)]">
      <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_top_left,rgba(242,204,143,0.3),transparent_42%),radial-gradient(circle_at_bottom_right,rgba(224,122,95,0.14),transparent_38%)]" />
      <div className="relative grid gap-lg lg:grid-cols-[1.1fr_0.9fr] lg:items-end">
        <div className="max-w-2xl">
          <p className="font-sans text-xs uppercase tracking-[0.22em] text-accent">
            {eyebrow}
          </p>
          <h1 className="mt-sm font-display text-4xl leading-tight text-text-primary sm:text-5xl">
            {title}
          </h1>
          <p className="mt-md max-w-xl font-sans text-base leading-relaxed text-text-secondary">
            {description}
          </p>
        </div>
        {aside ? <div className="relative lg:justify-self-end">{aside}</div> : null}
      </div>
    </section>
  );
}
