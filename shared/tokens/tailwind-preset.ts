import { colors, radius, spacing } from './colors';
import { fontVars } from './typography';

/**
 * Tailwind preset consumed by `web/tailwind.config.ts`. Font families read from
 * CSS variables defined by `next/font/google` in `web/app/layout.tsx`.
 *
 * Exported untyped (`tailwindcss` is not a dep of `shared/`) — the consuming
 * Tailwind config casts to `Config` at use.
 */
const preset = {
  theme: {
    extend: {
      colors: {
        bg: colors.bg,
        card: colors.card,
        input: colors.input,
        cream: colors.cream,
        terracotta: colors.terracotta,
        accent: colors.accent,
        'accent-hover': colors.accentHover,
        'accent-soft': colors.accentSoft,
        gold: colors.gold,
        ink: colors.ink,
        verified: colors.verified,
        liked: colors.liked,
        border: colors.border,
        'border-light': colors.borderLight,
        text: {
          DEFAULT: colors.text.primary,
          primary: colors.text.primary,
          secondary: colors.text.secondary,
          tertiary: colors.text.tertiary,
        },
      },
      spacing: {
        xs: `${spacing.xs}px`,
        sm: `${spacing.sm}px`,
        md: `${spacing.md}px`,
        lg: `${spacing.lg}px`,
        xl: `${spacing.xl}px`,
        xxl: `${spacing.xxl}px`,
      },
      borderRadius: {
        sm: `${radius.sm}px`,
        md: `${radius.md}px`,
        lg: `${radius.lg}px`,
        xl: `${radius.xl}px`,
        full: `${radius.full}px`,
      },
      fontFamily: {
        display: [`var(${fontVars.display})`, 'ui-sans-serif', 'system-ui'],
        serif: [`var(${fontVars.serif})`, 'ui-serif', 'Georgia'],
        sans: [`var(${fontVars.sans})`, 'ui-sans-serif', 'system-ui'],
        script: [`var(${fontVars.script})`, 'cursive'],
      },
    },
  },
};

export default preset;
