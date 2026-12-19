import type { ComponentProps } from "react";
import Markdown from "react-markdown";

import { Link } from "@repo/ui";

// Model output decides these addresses, so only web and mail links become links.
const SAFE_LINK = /^(?:https?:|mailto:)/i;

function ChatLink({ href, children }: ComponentProps<"a">) {
  if (!href || !SAFE_LINK.test(href)) return <>{children}</>;
  return (
    <Link href={href} target="_blank" rel="noreferrer noopener">
      {children}
    </Link>
  );
}

/** Renders the assistant's Markdown. Raw HTML in a reply is shown as text, never executed. */
export function MarkdownBody({ children }: { children: string }) {
  return <Markdown components={{ a: ChatLink }}>{children}</Markdown>;
}
