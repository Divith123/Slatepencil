import {
  Chip,
  Heading,
  IconAlignLeft,
  IconBook,
  IconSchedule,
  Icon123,
  PropertyList,
  SidePanel,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordProperties, TextProperty } from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { updateSubject } from "../../_lib/timetable-api";
import type { Subject } from "../../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** One subject, editable in place. */
export function SubjectPanel({
  subject,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  subject: Subject;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: (subject: Subject) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const change = async (changes: { name?: string; code?: string }) =>
    onChanged(await updateSubject(subject.id, changes));

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBook size="var(--t-icon-size-md)" />}>
            {subject.name}
          </Chip>
        }
        menu={
          canDelete
            ? {
                optionsLabel: `${terms.subject.one} options`,
                deleteLabel: `Remove ${lower(terms.subject.one)}`,
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {subject.name}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={subject.name}
            onSave={(name) => change({ name })}
          />
          <TextProperty
            icon={<Icon123 />}
            label="Code"
            placeholder="Set a short code"
            value={subject.code}
            onSave={(code) => change({ code })}
          />
        </RecordProperties>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconSchedule />} label="Lessons">
            {subject.lessons === 0 ? "None set" : `${subject.lessons} a week`}
          </PropertyList.Property>
        </PropertyList.Root>
      </SidePanel.Body>
    </>
  );
}
