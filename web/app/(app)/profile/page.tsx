import { redirect } from "next/navigation";
import { getUserProfilePath } from "@/lib/app-path";
import { createClient } from "@/lib/supabase/server";

export default async function ProfilePage() {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) return null;

  redirect(await getUserProfilePath(user.id));
}
