import { lazy, Suspense } from "react";

const MarkdownBody = lazy(() =>
  import("./markdown-body").then((module) => ({ default: module.MarkdownBody })),
);

/**
 * Renders the assistant's Markdown. The renderer is fetched on first use; until it arrives the
 * reply shows as plain text, so nothing is missing from the page and nothing jumps.
 */
export function ChatMarkdown({ children }: { children: string }) {
  return (
    <Suspense fallback={<span className={"slatepencil-white-space_pre-wrap"}>{children}</span>}>
      <MarkdownBody>{children}</MarkdownBody>
    </Suspense>
  );
}
