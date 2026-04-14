import { ImageResponse } from "next/og";
import { getPublicProfile } from "@/lib/profiles";

export const runtime = "nodejs";
export const alt = "Artemys profile";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

const CREAM = "#FAF7F2";
const INK = "#1F1B16";
const ACCENT = "#E07A5F";
const GOLD = "#F2CC8F";

export default async function OpengraphImage({
  params,
}: {
  params: { handle: string };
}) {
  const profile = await getPublicProfile(params.handle);

  const name = profile?.name ?? "Artemys";
  const handle = profile?.handle ?? params.handle;
  const bio =
    profile?.bio ||
    "A career wallet for people who build things. Show your work. Keep it yours.";
  const avatarUrl = profile?.avatar_url ?? undefined;
  const initial = name.slice(0, 1).toUpperCase() || "A";

  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          background: CREAM,
          color: INK,
          display: "flex",
          padding: 80,
          position: "relative",
          fontFamily: "system-ui, sans-serif",
        }}
      >
        <div
          style={{
            position: "absolute",
            top: 0,
            right: 0,
            width: 420,
            height: 420,
            background: `radial-gradient(circle at 70% 30%, ${GOLD}55, transparent 60%)`,
            display: "flex",
          }}
        />
        <div
          style={{
            position: "absolute",
            bottom: -80,
            left: -60,
            width: 360,
            height: 360,
            background: `radial-gradient(circle, ${ACCENT}22, transparent 65%)`,
            display: "flex",
          }}
        />

        <div
          style={{
            display: "flex",
            flexDirection: "column",
            justifyContent: "space-between",
            flex: 1,
            position: "relative",
          }}
        >
          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 16,
            }}
          >
            <div
              style={{
                fontSize: 28,
                letterSpacing: 6,
                textTransform: "uppercase",
                color: ACCENT,
                display: "flex",
              }}
            >
              Artemys
            </div>
          </div>

          <div style={{ display: "flex", alignItems: "flex-end", gap: 48 }}>
            <div
              style={{
                width: 220,
                height: 220,
                borderRadius: 9999,
                overflow: "hidden",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                background: `${GOLD}66`,
                border: `8px solid ${CREAM}`,
                boxShadow: "0 12px 40px -16px rgba(31,27,22,0.35)",
              }}
            >
              {avatarUrl ? (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  src={avatarUrl}
                  alt={name}
                  width={220}
                  height={220}
                  style={{ objectFit: "cover" }}
                />
              ) : (
                <div
                  style={{
                    fontSize: 120,
                    fontWeight: 700,
                    color: `${INK}B3`,
                    display: "flex",
                  }}
                >
                  {initial}
                </div>
              )}
            </div>

            <div
              style={{
                display: "flex",
                flexDirection: "column",
                maxWidth: 760,
              }}
            >
              <div
                style={{
                  fontSize: 84,
                  fontWeight: 700,
                  lineHeight: 1.02,
                  letterSpacing: -2,
                  display: "flex",
                }}
              >
                {truncate(name, 28)}
              </div>
              <div
                style={{
                  marginTop: 12,
                  fontSize: 34,
                  color: ACCENT,
                  display: "flex",
                }}
              >
                @{handle}
              </div>
              <div
                style={{
                  marginTop: 28,
                  fontSize: 28,
                  lineHeight: 1.35,
                  color: `${INK}CC`,
                  display: "flex",
                  maxWidth: 760,
                }}
              >
                {truncate(bio, 140)}
              </div>
            </div>
          </div>

          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              color: `${INK}80`,
              fontSize: 22,
            }}
          >
            <div style={{ display: "flex", gap: 40 }}>
              <Stat label="Projects" value={profile?.project_count ?? 0} />
              <Stat label="Followers" value={profile?.follower_count ?? 0} />
              <Stat label="Following" value={profile?.following_count ?? 0} />
            </div>
            <div style={{ display: "flex" }}>artemys.xyz/{handle}</div>
          </div>
        </div>
      </div>
    ),
    { ...size },
  );
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div style={{ display: "flex", flexDirection: "column" }}>
      <span
        style={{
          fontSize: 16,
          letterSpacing: 4,
          textTransform: "uppercase",
          color: "#B8B0A8",
          display: "flex",
        }}
      >
        {label}
      </span>
      <span
        style={{
          fontSize: 32,
          fontWeight: 600,
          color: INK,
          marginTop: 4,
          display: "flex",
        }}
      >
        {value}
      </span>
    </div>
  );
}

function truncate(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, max - 1).trimEnd()}…`;
}
