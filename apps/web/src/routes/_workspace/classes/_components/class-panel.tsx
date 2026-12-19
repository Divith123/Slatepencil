import { useRef, useState } from "react";

import {
  Chip,
  DetailSection,
  EditableText,
  Heading,
  IconPlus,
  IconSchool,
  IconTag,
  Input,
  LightIconButton,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordProperties, SelectProperty } from "@/routes/_components/records/record-properties";
import { addSections, removeSection, updateClass, updateSection } from "../_lib/classes-api";
import { splitList } from "../_lib/plan";
import { findStage, stageChoices } from "../_lib/stages";
import { SectionRow } from "./section-row";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";

/** The open class: its name, its stage, and its sections with their class teachers. */
export function ClassPanel({
  showStage,
  item,
  members,
  canManage,
  justAdded,
  onChange,
  onDelete,
  onClose,
}: {
  /** Whether to offer the stage of schooling; a programme or a course has none. */
  showStage: boolean;
  item: SchoolClass;
  members: Member[];
  canManage: boolean;
  /** The class was just added with a suggested name, so the name starts selected for typing. */
  justAdded: boolean;
  onChange: (next: SchoolClass) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [adding, setAdding] = useState(false);
  const [newSections, setNewSections] = useState("");
  const addRef = useRef<HTMLInputElement>(null);
  const stage = findStage(item.stage, terms);

  const fail = useFailureToast();

  async function apply(action: () => Promise<SchoolClass>) {
    onChange(await action());
  }

  async function submitSections() {
    const names = splitList(newSections);
    if (names.length === 0) {
      setAdding(false);
      return;
    }
    try {
      await apply(() => addSections(item.id, names));
      setNewSections("");
      addRef.current?.focus();
    } catch (failure) {
      fail(failure);
    }
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconSchool size="var(--t-icon-size-md)" />}>
            {item.name}
          </Chip>
        }
        menu={
          canManage
            ? {
                optionsLabel: `${terms.group.one} options`,
                deleteLabel: `Delete ${lower(terms.group.one)}`,
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_2 slatepencil-pt_3"}>
          <EditableText
            key={item.id}
            initialMode={justAdded ? "editing" : "reading"}
            disabled={!canManage}
            value={item.name}
            label={`${terms.group.one} name`}
            onSave={(name) => apply(() => updateClass(item.id, { name }))}
            onError={fail}
          >
            <Heading level={2} size="lg">
              {item.name}
            </Heading>
          </EditableText>
        </div>

        {showStage ? (
          <RecordProperties disabled={!canManage} onError={fail}>
            <SelectProperty
              icon={<IconTag />}
              label="Stage"
              placeholder="Set stage"
              value={item.stage}
              options={stageChoices(terms).map((entry) => ({
                value: entry.id,
                label: entry.label,
              }))}
              noneLabel="No stage"
              onSave={(next) => apply(() => updateClass(item.id, { stage: next }))}
            >
              {stage ? (
                <Tag color={stage.color} weight="medium">
                  {stage.label}
                </Tag>
              ) : null}
            </SelectProperty>
          </RecordProperties>
        ) : null}

        <DetailSection
          title={terms.section.many}
          count={item.sections.length}
          action={
            canManage ? (
              <LightIconButton
                size="sm"
                emphasis="subtle"
                aria-label={`Add ${lower(terms.section.one)}`}
                onClick={() => setAdding(true)}
              >
                <IconPlus />
              </LightIconButton>
            ) : undefined
          }
        >
          {item.sections.map((section) => (
            <SectionRow
              key={section.id}
              section={section}
              members={members}
              canManage={canManage}
              onError={fail}
              onRename={(name) => apply(() => updateSection(section.id, { name }))}
              onTeacherChange={(memberId) =>
                apply(() => updateSection(section.id, { classTeacherId: memberId }))
              }
              onCapacityChange={(capacity) => apply(() => updateSection(section.id, { capacity }))}
              onRemove={() => void apply(() => removeSection(section.id)).catch(fail)}
            />
          ))}
          {item.sections.length === 0 && !adding ? (
            <div className={"slatepencil-px_3"}>
              <Text color="tertiary">{`No ${lower(terms.section.many)} yet`}</Text>
            </div>
          ) : null}
          {adding ? (
            <div className={"slatepencil-px_3 slatepencil-pt_1"}>
              <Input
                ref={addRef}
                size="sm"
                autoComplete="off"
                aria-label={`New ${lower(terms.section.many)}`}
                placeholder={terms.sectionExample}
                value={newSections}
                onValueChange={setNewSections}
                onBlur={() => {
                  if (newSections.trim() === "") setAdding(false);
                }}
                onKeyDown={(event) => {
                  if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
                  if (event.key === "Enter") {
                    event.preventDefault();
                    void submitSections();
                  } else if (event.key === "Escape") {
                    event.stopPropagation();
                    setNewSections("");
                    setAdding(false);
                  }
                }}
              />
            </div>
          ) : null}
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
