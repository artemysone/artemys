"use client";

import { useEffect, useState } from "react";

function formatNow() {
  return new Date().toLocaleTimeString([], {
    hour: "numeric",
    minute: "2-digit",
  });
}

export function StatusBarClock() {
  const [time, setTime] = useState<string | null>(null);

  useEffect(() => {
    setTime(formatNow());
    const id = setInterval(() => setTime(formatNow()), 15_000);
    return () => clearInterval(id);
  }, []);

  return <span suppressHydrationWarning>{time ?? "9:41"}</span>;
}
