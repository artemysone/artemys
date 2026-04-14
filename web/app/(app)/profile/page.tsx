import { redirect } from "next/navigation";
import { getUserHandle } from "@/lib/app-path";
import { ProfilePageView } from "@/components/profile/ProfilePageView";
import { createClient } from "@/lib/supabase/server";

export default async function ProfilePage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  const handle = await getUserHandle(user.id);
  if (!handle) redirect("/onboarding/avatar");

  return <ProfilePageView handle={handle} />;
}
