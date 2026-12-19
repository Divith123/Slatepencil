import { IconPin, OverflowingTextWithTooltip, Tag } from "@repo/ui";

import {
  AUDIENCE_COLORS,
  STATUS_COLORS,
  STATUS_LABELS,
  type NoticeAudience,
  type NoticeStatus,
} from "../_lib/types";
import { useAudienceLabels } from "../_lib/use-audience";

export function AudienceTag({ audience }: { audience: NoticeAudience }) {
  const audienceLabels = useAudienceLabels();
  return (
    <Tag color={AUDIENCE_COLORS[audience]} weight="medium" overflow="keep">
      {audienceLabels[audience]}
    </Tag>
  );
}

export function StatusTag({ status }: { status: NoticeStatus }) {
  return (
    <Tag color={STATUS_COLORS[status]} weight="medium" overflow="keep">
      {STATUS_LABELS[status]}
    </Tag>
  );
}

/** The title of a notice, with a pin in front of it when it is pinned. */
export function NoticeTitle({ title, pinned }: { title: string; pinned: boolean }) {
  return (
    <>
      {pinned ? <IconPin size="var(--t-icon-size-md)" aria-label="Pinned" /> : null}
      <OverflowingTextWithTooltip text={title} />
    </>
  );
}
