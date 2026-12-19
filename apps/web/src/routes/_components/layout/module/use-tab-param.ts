import { useEffect, useRef, useState } from "react";

import { replaceSearchParams } from "@/lib/browser/search-params";

/**
 * The chosen tab of a page, kept in the address (`?tab=`) so a reload or a shared link opens the
 * same one, without a round trip to the server when switching. An unknown `initial` is the first.
 */
export function useTabParam(ids: readonly string[], initial?: string) {
  const first = ids[0] ?? "";
  const known = ids.join("\0");
  const [tab, setTab] = useState(initial && ids.includes(initial) ? initial : first);
  const touched = useRef(false);

  // The address is read after the first render, so the server and the first client render agree.
  // Once a tab has been chosen, what the address said at the start no longer speaks.
  useEffect(() => {
    if (touched.current) return;
    const wanted = new URLSearchParams(window.location.search).get("tab");
    if (wanted && known.split("\0").includes(wanted)) setTab(wanted);
  }, [known]);

  function select(next: string) {
    touched.current = true;
    setTab(next);
    replaceSearchParams({ tab: next });
  }

  return [tab, select] as const;
}
