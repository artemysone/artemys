import type { Metadata } from "next";
import { ProfilePageView } from "@/components/profile/ProfilePageView";
import { getPublicProfile } from "@/lib/profiles";

export const revalidate = 60;

type Params = { handle: string };

export async function generateMetadata({
  params,
}: {
  params: Params;
}): Promise<Metadata> {
  const profile = await getPublicProfile(params.handle);
  if (!profile) {
    return { title: "Not found — Artemys" };
  }
  const title = `${profile.name} (@${profile.handle}) — Artemys`;
  const description = profile.bio
    ? profile.bio
    : `${profile.name} is building on Artemys. See their projects.`;
  const url = `/${profile.handle}`;

  return {
    title,
    description,
    openGraph: {
      type: "profile",
      title,
      description,
      url,
      siteName: "Artemys",
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
    },
  };
}

export default async function ProfilePage({ params }: { params: Params }) {
  return <ProfilePageView handle={params.handle} />;
}
