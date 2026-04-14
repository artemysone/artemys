# shared/tokens

Canonical design tokens for Artemys. Consumed by both the Expo app (`app/`) and
the Next.js web app (`web/`).

## What's here

- `colors.ts` — `colors`, `spacing`, `radius` (raw values, platform-neutral)
- `typography.ts` — `fonts` (Expo font family names), `fontVars` (web CSS var names)
- `tailwind-preset.ts` — Tailwind preset consumed by `web/tailwind.config.ts`
- `index.ts` — barrel export of `colors`, `spacing`, `radius`, `fonts`, `fontVars`

## How web consumes this

- Fonts are loaded via `next/font/google` in `web/app/layout.tsx`, which exposes
  each family through a CSS variable matching `fontVars`.
- `web/tailwind.config.ts` includes `shared/tokens/tailwind-preset.ts` as a preset,
  giving every Tailwind class (`bg-cream`, `text-ink`, `font-display`, `rounded-lg`) the
  same values as the mobile app.

## How mobile consumes this

- `app/constants/Colors.ts` and `app/constants/Typography.ts` re-export from here.
- Metro is configured (via `app/metro.config.js`) with `../shared` as a watchFolder so
  imports resolve across the monorepo root.

## Changing tokens

Edit the files here. Both apps pick up the change after a restart.
