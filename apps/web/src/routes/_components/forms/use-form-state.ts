import { useEffect, useRef, useState } from "react";

import { useBusy } from "@/lib/ui/busy";

/** What a form in the side panel keeps: whether it is sending (`runBusy` runs the send), why it was refused, and its first field, which takes the cursor. */
export function useFormState() {
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const firstRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    firstRef.current?.focus();
  }, []);

  return { busy, runBusy, error, setError, firstRef };
}
