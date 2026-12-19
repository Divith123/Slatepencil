import { useEffect, useState } from "react";

import { IconCheck, IconCopy, LightIconButton } from "@repo/ui";

/** Puts text on the clipboard and says so for a moment, since the page does not change. */
export function CopyButton({ text, label }: { text: string; label: string }) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 2000);
    return () => clearTimeout(timer);
  }, [copied]);

  return (
    <LightIconButton
      aria-label={copied ? "Copied" : label}
      tooltip={copied ? "Copied" : label}
      onClick={() => {
        void navigator.clipboard.writeText(text).then(() => setCopied(true));
      }}
    >
      {copied ? <IconCheck /> : <IconCopy />}
    </LightIconButton>
  );
}
