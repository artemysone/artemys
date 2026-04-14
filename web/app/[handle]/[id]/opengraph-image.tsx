import { ImageResponse } from "next/og";
import { getPublicProjectDetail, isUuid } from "@/lib/project";

export const runtime = "nodejs";
export const alt = "Project on Artemys";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

const CREAM = "#FAF7F2";
const INK = "#1F1B16";
const ACCENT = "#E07A5F";
const GOLD = "#F2CC8F";

export default async function OpengraphImage({
  params,
}: {
  params: { handle: string; id: string };
}) {
  if (!isUuid(params.id)) return fallback();
  const project = await getPublicProjectDetail(params.id);
  if (!project) return fallback();

  const backgroundMedia =
    project.thumbnail_url ??
    project.media.find((m) => m.media_type === "image")?.media_url ??
    (project.media_type === "image" ? project.media_url : null);

  const title = truncate(project.title, 72);
  const author = project.author;
  const stack = project.tech_stack.slice(0, 4);

  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          background: CREAM,
          color: INK,
          display: "flex",
          position: "relative",
          fontFamily: "system-ui, sans-serif",
        }}
      >
        {backgroundMedia ? (
          <div
            style={{
              position: "absolute",
              inset: 0,
              display: "flex",
            }}
          >
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src={backgroundMedia}
              alt=""
              width={1200}
              height={630}
              style={{
                width: "100%",
                height: "100%",
                objectFit: "cover",
                filter: "blur(24px) saturate(1.1)",
                transform: "scale(1.15)",
              }}
            />
            <div
              style={{
                position: "absolute",
                inset: 0,
                background:
                  "linear-gradient(180deg, rgba(250,247,242,0.55) 0%, rgba(250,247,242,0.92) 100%)",
                display: "flex",
              }}
            />
          </div>
        ) : (
          <>
            <div
              style={{
                position: "absolute",
                top: -80,
                right: -40,
                width: 460,
                height: 460,
                background: `radial-gradient(circle, ${GOLD}66, transparent 65%)`,
                display: "flex",
              }}
            />
            <div
              style={{
                position: "absolute",
                bottom: -120,
                left: -80,
                width: 400,
                height: 400,
                background: `radial-gradient(circle, ${ACCENT}33, transparent 65%)`,
                display: "flex",
              }}
            />
          </>
        )}

        <div
          style={{
            position: "relative",
            padding: 80,
            display: "flex",
            flexDirection: "column",
            justifyContent: "space-between",
            flex: 1,
          }}
        >
          <div
            style={{
              fontSize: 26,
              letterSpacing: 6,
              textTransform: "uppercase",
              color: ACCENT,
              display: "flex",
            }}
          >
            Artemys
          </div>

          <div style={{ display: "flex", flexDirection: "column" }}>
            <div
              style={{
                fontSize: 82,
                fontWeight: 700,
                lineHeight: 1.05,
                letterSpacing: -1.5,
                color: INK,
                display: "flex",
                maxWidth: 1040,
              }}
            >
              {title}
            </div>

            {project.description ? (
              <div
                style={{
                  marginTop: 20,
                  fontSize: 28,
                  lineHeight: 1.3,
                  color: `${INK}B3`,
                  display: "flex",
                  maxWidth: 960,
                }}
              >
                {truncate(project.description, 140)}
              </div>
            ) : null}
          </div>

          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "flex-end",
            }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 18 }}>
              <div
                style={{
                  width: 72,
                  height: 72,
                  borderRadius: 9999,
                  overflow: "hidden",
                  background: `${GOLD}66`,
                  border: `4px solid ${CREAM}`,
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                }}
              >
                {author.avatar_url ? (
                  // eslint-disable-next-line @next/next/no-img-element
                  <img
                    src={author.avatar_url}
                    alt={author.name}
                    width={72}
                    height={72}
                    style={{ objectFit: "cover" }}
                  />
                ) : (
                  <div
                    style={{
                      fontSize: 36,
                      fontWeight: 700,
                      color: `${INK}B3`,
                      display: "flex",
                    }}
                  >
                    {author.name.slice(0, 1).toUpperCase()}
                  </div>
                )}
              </div>
              <div style={{ display: "flex", flexDirection: "column" }}>
                <span
                  style={{
                    fontSize: 26,
                    fontWeight: 600,
                    color: INK,
                    display: "flex",
                  }}
                >
                  {author.name}
                </span>
                <span
                  style={{
                    fontSize: 20,
                    color: ACCENT,
                    marginTop: 2,
                    display: "flex",
                  }}
                >
                  @{author.handle}
                </span>
              </div>
            </div>

            {stack.length > 0 ? (
              <div style={{ display: "flex", gap: 10, flexWrap: "wrap" }}>
                {stack.map((item) => (
                  <span
                    key={item}
                    style={{
                      fontSize: 18,
                      padding: "8px 16px",
                      borderRadius: 9999,
                      background: "#FFFFFFCC",
                      border: "1px solid #E8E2D9",
                      color: `${INK}CC`,
                      display: "flex",
                    }}
                  >
                    {item}
                  </span>
                ))}
              </div>
            ) : null}
          </div>
        </div>
      </div>
    ),
    { ...size },
  );
}

function fallback() {
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          background: CREAM,
          color: INK,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          fontFamily: "system-ui, sans-serif",
          fontSize: 64,
        }}
      >
        Artemys
      </div>
    ),
    { ...size },
  );
}

function truncate(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, max - 1).trimEnd()}…`;
}
