import { Tag } from "@repo/ui";

import { STAGE_COLORS, STAGE_LABELS } from "../_lib/format";
import type { ApplicantStage } from "../_lib/types";

/** Where an application stands, as a coloured tag. */
export function StageTag({ stage }: { stage: ApplicantStage }) {
  return (
    <Tag color={STAGE_COLORS[stage]} weight="medium">
      {STAGE_LABELS[stage]}
    </Tag>
  );
}
