import { Chip, Heading, IconSchedule, Text } from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";

/** The top of a lesson panel for someone who may only read it: where and when, and what it is. */
export function LessonReadHeader({
  title,
  heading,
  detail,
  onClose,
}: {
  /** The chip in the top bar, "Monday · Period 1". */
  title: string;
  heading: string;
  /** The line under the heading: the group and the time. */
  detail: string;
  onClose: () => void;
}) {
  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconSchedule size="var(--t-icon-size-md)" />}>
            {title}
          </Chip>
        }
        onClose={onClose}
      />
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_3 slatepencil-pt_3"
        }
      >
        <Heading level={2} size="lg">
          {heading}
        </Heading>
        <Text color="tertiary">{detail}</Text>
      </div>
    </>
  );
}
