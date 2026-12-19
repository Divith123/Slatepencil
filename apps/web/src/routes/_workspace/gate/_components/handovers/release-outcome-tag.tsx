import { Tag } from "@repo/ui";

import type { ReleaseDto } from "@/lib/domain/gate";

/** Where a handover stands, in a colour that means the same thing on every screen. */
export function ReleaseOutcomeTag({ release }: { release: ReleaseDto }) {
  if (release.outcome === "held") {
    return (
      <Tag color="amber" weight="medium">
        Waiting for a supervisor
      </Tag>
    );
  }
  if (release.outcome === "refused") {
    return (
      <Tag color="red" weight="medium">
        {release.reason === "barred" ? "Barred, turned away" : "Not handed over"}
      </Tag>
    );
  }
  return release.returnedAt ? (
    <Tag color="gray" weight="medium">
      Back
    </Tag>
  ) : (
    <Tag color="green" weight="medium">
      Handed over
    </Tag>
  );
}
