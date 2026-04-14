import type { Metadata } from "next";
import {
  Bricolage_Grotesque,
  Corinthia,
  DM_Sans,
  Source_Serif_4,
} from "next/font/google";
import "./globals.css";

const bricolage = Bricolage_Grotesque({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
  variable: "--font-bricolage",
  display: "swap",
});

const sourceSerif = Source_Serif_4({
  subsets: ["latin"],
  weight: ["400", "600", "700"],
  variable: "--font-source-serif",
  display: "swap",
});

const dmSans = DM_Sans({
  subsets: ["latin"],
  weight: ["400", "500", "600"],
  variable: "--font-dm-sans",
  display: "swap",
});

const corinthia = Corinthia({
  subsets: ["latin"],
  weight: ["400", "700"],
  variable: "--font-corinthia",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Artemys — Career Wallet for Builders",
  description:
    "A project-first gallery where builders showcase their work. Verified, portable, built on Base.",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html
      lang="en"
      className={`${bricolage.variable} ${sourceSerif.variable} ${dmSans.variable} ${corinthia.variable}`}
    >
      <body className="font-sans antialiased">{children}</body>
    </html>
  );
}
