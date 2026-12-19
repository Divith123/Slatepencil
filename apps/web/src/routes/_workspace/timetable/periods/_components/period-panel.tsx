import {
  Chip,
  Heading,
  IconAlignLeft,
  IconClock,
  IconTag,
  IconSchedule,
  PropertyList,
  SidePanel,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { updatePeriod, type PeriodInput } from "../../_lib/timetable-api";
import type { Period } from "../../_lib/types";
import { KIND_OPTIONS, kindOf } from "./period-fields";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** One slot of the school day, editable in place. */
export function PeriodPanel({
  period,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  period: Period;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: (period: Period) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const change = async (changes: PeriodInput) => onChanged(await updatePeriod(period.id, changes));

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconClock size="var(--t-icon-size-md)" />}>
            {period.name}
          </Chip>
        }
        menu={
          canDelete
            ? {
                optionsLabel: `${terms.period.one} options`,
                deleteLabel: `Remove ${lower(terms.period.one)}`,
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {period.name}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={period.name}
            onSave={(name) => change({ name })}
          />
          <TextProperty
            icon={<IconClock />}
            label="Starts"
            placeholder="HH:MM"
            value={period.startTime}
            onSave={(startTime) => change({ startTime })}
          />
          <TextProperty
            icon={<IconClock />}
            label="Ends"
            placeholder="HH:MM"
            value={period.endTime}
            onSave={(endTime) => change({ endTime })}
          />
          <SelectProperty
            icon={<IconTag />}
            label="Type"
            value={kindOf(period.isBreak)}
            options={KIND_OPTIONS}
            onSave={async (kind) => change({ isBreak: kind === "break" })}
          />
        </RecordProperties>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconSchedule />} label="Lessons">
            {period.lessons === 0 ? "None set" : `${period.lessons} a week`}
          </PropertyList.Property>
        </PropertyList.Root>
      </SidePanel.Body>
    </>
  );
}
