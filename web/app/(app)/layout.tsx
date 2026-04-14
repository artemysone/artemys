import { redirect } from "next/navigation";
import { getUserAppPath } from "@/lib/app-path";
import { createClient } from "@/lib/supabase/server";

export const dynamic = "force-dynamic";

export default async function AppLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();

  if (!user) redirect("/login");

  const appPath = await getUserAppPath(user.id);
  if (appPath === "/onboarding/avatar") redirect(appPath);

  return <>{children}</>;
}
