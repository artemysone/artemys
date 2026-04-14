# Artemys

Career wallet — a project gallery where builders showcase their work. Web is the creator surface; mobile is the consumption surface. Built on Base (blockchain invisible to users).

**Read [VISION.md](VISION.md) for full product context** — the 4-layer strategy, V1 scope, future features (sponsorship, auto-demo pipeline, Claude Code integration), and design principles. If you're making product or architecture decisions, check the vision first.

## Stack

Two frontends, one backend. See [VISION.md](VISION.md#why-two-frontends) for the rationale.

- **Next.js** (`web/`) — creator-primary surface: signup, project upload, profile editing, public profile pages. Deployed to Vercel.
- **Expo** (`app/`) — consumption-primary surface: feed, discovery, identity wallet on iOS and Android. Shipped via EAS.
- **Supabase** — shared auth, Postgres, storage, real-time
- **Cloudflare** — Stream for video, R2 for images

## Project Structure

```
artemys/
├── VISION.md          # Product vision, 4 layers, V1 scope, future features
├── index.html         # Marketing / landing page (deployed at root)
├── v1.html            # V1 prototype (static HTML mock)
├── shared/
│   └── tokens/        # Canonical design tokens — colors, spacing, radius, fonts, Tailwind preset
├── web/               # Next.js — creator surface (desktop-first, deployed to Vercel)
│   ├── app/           # App Router: signup, upload, profile editing, public profiles
│   ├── lib/supabase/  # @supabase/ssr clients: client.ts, server.ts, middleware.ts
│   └── middleware.ts  # Session refresh on every request
└── app/               # Expo — consumption surface (iOS/Android, shipped via EAS)
    ├── app/
    │   ├── _layout.tsx              # Root layout, font loading
    │   └── (tabs)/
    │       ├── _layout.tsx          # 5-tab nav: Feed, Explore, Create, Alerts, Profile
    │       ├── index.tsx            # Feed screen
    │       ├── explore.tsx          # Explore / search
    │       ├── create.tsx           # Quick mobile capture (deprioritized — web is primary)
    │       ├── notifications.tsx    # Alerts
    │       └── profile.tsx          # Profile + project grid
    ├── constants/
    │   ├── Colors.ts                # Re-exports from shared/tokens
    │   └── Typography.ts            # Re-exports from shared/tokens
    ├── metro.config.js              # watchFolder for ../shared
    └── lib/
        └── supabase.ts              # Supabase client
```

## V1 Scope (what we're building)

1. Sign up / Profile — name, handle, avatar, bio
2. Post a project — video/images, title, description, tags
3. Profile grid — 3-column project gallery
4. Basic feed — see what people you follow are building
5. Tag collaborators — social tags, no verification yet

Everything else (explore, wallet, verification, sponsorship) is future.

## Design System

- **Palette**: Warm cream (`#FAF7F2`), terracotta accent (`#E07A5F`), gold (`#F2CC8F`)
- **Typography**: Bricolage Grotesque (display), Source Serif 4 (project titles), DM Sans (body)
- **Tokens**: Canonical source is `shared/tokens/`. Web uses Tailwind classes (`bg-cream`, `text-ink`, `font-display`); mobile imports from `constants/Colors.ts` / `Typography.ts` (thin re-exports). Don't hardcode values.

## Commands

```bash
# Web (Next.js — creator surface)
cd web
npm run dev             # Dev server at localhost:3000
npm run build           # Production build
npm run typecheck       # tsc --noEmit

# Mobile (Expo — consumption surface)
cd app
npx expo start          # Dev server (press i for iOS sim, a for Android)
```

## Deployment

- **Web**: Vercel. Configure the project with **Root Directory = `web`** in the Vercel dashboard. Next.js is auto-detected. Set env vars `NEXT_PUBLIC_SUPABASE_URL` and `NEXT_PUBLIC_SUPABASE_ANON_KEY`. The `web/next.config.mjs` widens `outputFileTracingRoot` to include `shared/`.
- **Mobile**: EAS Build. Unchanged by the web split.

## Conventions

- Mobile: use `FlatList` for any list that will grow (not `ScrollView`)
- Web: creator flows (upload, editing) live here; keep consumption UI lean
- Supabase env vars go in `web/.env.local` and `app/.env` (see `.env.example` in each)
- No blockchain/crypto language in the UI — users see "verified," not "on-chain"
