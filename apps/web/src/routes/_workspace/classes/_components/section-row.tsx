import { cx } from "@repo/ui/class-names";
import { useState } from "react";

import {
  Avatar,
  EditableText,
  IconButton,
  IconEdit,
  IconTrash,
  OverflowingTextWithTooltip,
  Select,
  Tag,
  Text,
} from "@repo/ui";

import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { Section } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";

const NO_TEACHER = "none";

/** One section of the open class: its name, its class teacher, and what can be done to it. */
export function SectionRow({
  section,
  members,
  canManage,
  onRename,
  onTeacherChange,
  onCapacityChange,
  onRemove,
  onError,
}: {
  section: Section;
  members: Member[];
  canManage: boolean;
  onRename: (name: string) => Promise<void>;
  onTeacherChange: (memberId: string | null) => Promise<void>;
  /** Saves the limit as typed; empty removes it. */
  onCapacityChange: (capacity: string | null) => Promise<void>;
  onRemove: () => void;
  onError: (failure: unknown) => void;
}) {
  const terms = useTerms();
  const [renaming, setRenaming] = useState(false);
  const items = [
    { value: NO_TEACHER, label: `No ${lower(terms.lead.one)}` },
    ...members.map((member) => ({ value: member.id, label: member.name })),
  ];

  return (
    <div
      className={cx(
        "group",
        "slatepencil-d_flex slatepencil-min-h_32px slatepencil-ai_center slatepencil-gap_2 slatepencil-px_3 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter focusWithin:slatepencil-bg-c_background.transparent.lighter",
      )}
    >
      <div className={"slatepencil-w_96px slatepencil-flex-sh_0"}>
        {renaming ? (
          <EditableText
            initialMode="editing"
            value={section.name}
            label={`${terms.section.one} name`}
            onSave={onRename}
            onError={onError}
            onFinish={() => setRenaming(false)}
          >
            <Tag color="gray" weight="medium">
              {section.name}
            </Tag>
          </EditableText>
        ) : (
          <Tag color="gray" weight="medium">
            {section.name}
          </Tag>
        )}
      </div>
      <div className={"slatepencil-min-w_0px slatepencil-flex_1"}>
        {canManage ? (
          <Select.Root
            value={section.classTeacher?.id ?? NO_TEACHER}
            items={items}
            onValueChange={(value) =>
              void onTeacherChange(value === NO_TEACHER ? null : String(value)).catch(onError)
            }
          >
            <Select.Trigger
              size="sm"
              aria-label={`${terms.lead.one} of ${lower(terms.section.one)} ${section.name}`}
            >
              <Select.Value />
            </Select.Trigger>
            <Select.Popup>
              {items.map((option) => (
                <Select.Item
                  key={option.value}
                  value={option.value}
                  startIcon={
                    option.value === NO_TEACHER ? undefined : (
                      <Avatar
                        colorSeed={option.value}
                        name={option.label}
                        shape="circle"
                        size="sm"
                      />
                    )
                  }
                >
                  {option.label}
                </Select.Item>
              ))}
            </Select.Popup>
          </Select.Root>
        ) : (
          <Text color={section.classTeacher ? "primary" : "tertiary"}>
            <OverflowingTextWithTooltip
              text={section.classTeacher?.name ?? `No ${lower(terms.lead.one)}`}
            />
          </Text>
        )}
      </div>
      <div className={"slatepencil-w_96px slatepencil-flex-sh_0"}>
        <EditableText
          // Emptying the box is how the limit is taken away.
          whenEmpty="allow"
          disabled={!canManage}
          value={section.capacity === null ? "" : String(section.capacity)}
          label={`Places in ${lower(terms.section.one)} ${section.name}`}
          onSave={(value) => onCapacityChange(value.trim() === "" ? null : value.trim())}
          onError={onError}
        >
          <Text color="tertiary">
            {section.capacity === null
              ? "No limit"
              : `${section.studentCount} / ${section.capacity}`}
          </Text>
        </EditableText>
      </div>
      {canManage ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-op_0% slatepencil-trs-prop_opacity slatepencil-trs-tmf_outPractical slatepencil-trs-dur_short [@media_(hover:_hover)]:[&:is(:where(.group):hover_*)]:slatepencil-op_100% [&:is(:where(.group):focus-within_*)]:slatepencil-op_100% mdDown:slatepencil-op_100%"
          }
        >
          <IconButton
            aria-label={`Rename ${lower(terms.section.one)} ${section.name}`}
            variant="ghost"
            size="sm"
            onClick={() => setRenaming(true)}
          >
            <IconEdit />
          </IconButton>
          <IconButton
            aria-label={`Remove ${lower(terms.section.one)} ${section.name}`}
            variant="ghost"
            size="sm"
            onClick={onRemove}
          >
            <IconTrash />
          </IconButton>
        </div>
      ) : null}
    </div>
  );
}
