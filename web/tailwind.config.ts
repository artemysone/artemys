import type { Config } from "tailwindcss";
import sharedPreset from "../shared/tokens/tailwind-preset";

const config: Config = {
  presets: [sharedPreset as unknown as Config],
  content: [
    "./app/**/*.{ts,tsx}",
    "./components/**/*.{ts,tsx}",
    "../shared/**/*.{ts,tsx}",
  ],
  plugins: [],
};

export default config;
