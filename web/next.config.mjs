import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  experimental: {
    // `web/` imports design tokens from `../shared/`. Widen the trace root so
    // Next and Vercel include those files in the deployed bundle.
    outputFileTracingRoot: path.join(__dirname, '..'),
  },
};

export default nextConfig;
