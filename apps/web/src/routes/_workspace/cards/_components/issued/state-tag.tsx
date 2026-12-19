import { Tag } from "@repo/ui";

import type { CardState } from "@/lib/domain/cards";

const STATE: Record<CardState, { label: string; color: "green" | "sky" | "gray" | "red" }> = {
  upcoming: { label: "Starts later", color: "sky" },
  active: { label: "In force", color: "green" },
  expired: { label: "Expired", color: "gray" },
  revoked: { label: "Withdrawn", color: "red" },
};

/** Where a card stands. Red is only for a card that has been withdrawn. */
export function CardStateTag({ state }: { state: CardState }) {
  return (
    <Tag color={STATE[state].color} weight="medium">
      {STATE[state].label}
    </Tag>
  );
}
