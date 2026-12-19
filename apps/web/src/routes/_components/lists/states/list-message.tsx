import type { ReactNode } from "react";

import { Mascot, Text, type MascotName } from "@repo/ui";

/**
 * A line in the middle of a list page that says why there is no table: nothing matches, or the list
 * could not be read. Above it the pug that found nothing, or the toaster that did not work, unless
 * the page names a character of its own.
 */
export function ListMessage({
  tone = "tertiary",
  mascot = tone === "danger" ? "toaster" : "pug",
  children,
}: {
  tone?: "tertiary" | "danger";
  mascot?: MascotName;
  children: ReactNode;
}) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ai_center slatepencil-jc_center slatepencil-gap_3 slatepencil-p_6"
      }
    >
      <Mascot name={mascot} size={140} />
      <Text color={tone} role={tone === "danger" ? "alert" : undefined}>
        {children}
      </Text>
    </div>
  );
}

/** What a list page shows in place of its table when it has no rows to show: why it could not load, or that nothing matches. */
export function ListFallback({ error, noMatch }: { error: string | null; noMatch: string }) {
  return error ? (
    <ListMessage tone="danger">{error}</ListMessage>
  ) : (
    <ListMessage>{noMatch}</ListMessage>
  );
}
