/**
 * Native (Expo) font family names — match the keys loaded via @expo-google-fonts.
 * Web consumes font families via CSS variables (see `fontVars`) set by next/font.
 */
export const fonts = {
  display: 'BricolageGrotesque_600SemiBold',
  displayMedium: 'BricolageGrotesque_500Medium',
  displayRegular: 'BricolageGrotesque_400Regular',
  serif: 'SourceSerif4_600SemiBold',
  serifBold: 'SourceSerif4_700Bold',
  serifRegular: 'SourceSerif4_400Regular',
  body: 'DMSans_400Regular',
  bodyMedium: 'DMSans_500Medium',
  bodySemiBold: 'DMSans_600SemiBold',
  brandScript: 'Corinthia_400Regular',
} as const;

/**
 * CSS variable names used on web. `web/app/layout.tsx` assigns these via
 * `next/font/google`, and the Tailwind preset reads them in `fontFamily`.
 */
export const fontVars = {
  display: '--font-bricolage',
  serif: '--font-source-serif',
  sans: '--font-dm-sans',
  script: '--font-corinthia',
} as const;
