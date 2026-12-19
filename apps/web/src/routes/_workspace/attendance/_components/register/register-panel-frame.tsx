import { useEffect, type ReactNode } from "react";

import {
  Button,
  Chip,
  Heading,
  IconTask,
  InlineBanner,
  LightButton,
  SidePanel,
  Text,
} from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { CorrectionsList } from "./corrections-list";
import { ReasonDialog } from "./reason-dialog";
import { RegisterMarking } from "./register-marking";
import type { EditableRegister, RegisterEditing } from "./use-register-editing";
import { formatStamp } from "@/lib/time/dates";

export interface FramedRegister extends EditableRegister {
  workingDay: boolean;
  postedBy: { name: string; at: string } | null;
  correctedBy: { name: string; at: string } | null;
}

/** The side panel the day's register and a lesson's share; its children are the lines under the title. */
export function RegisterPanelFrame<R extends FramedRegister>({
  editing,
  title,
  canEdit,
  onDirtyChange,
  onClose,
  children,
}: {
  editing: RegisterEditing<R>;
  title: string;
  canEdit: boolean;
  onDirtyChange: (dirty: boolean) => void;
  onClose: () => void;
  children: ReactNode;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const { register, failed, draft, conflict, askingReason, busy, dirty } = editing;

  useEffect(() => {
    onDirtyChange(dirty);
    return () => onDirtyChange(false);
  }, [dirty, onDirtyChange]);

  return (
    <>
      <RecordPanelTopBar
        chip={
          register ? (
            <Chip variant="soft" startElement={<IconTask size="var(--t-icon-size-md)" />}>
              {title}
            </Chip>
          ) : null
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!register ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_3 slatepencil-pt_3"
              }
            >
              <Heading level={2} size="lg">
                {title}
              </Heading>
              {children}
              {register.postedBy ? (
                <Text color="tertiary">
                  {`Taken by ${register.postedBy.name} on ${formatStamp(register.postedBy.at)}`}
                </Text>
              ) : null}
              {register.correctedBy ? (
                <Text color="tertiary">
                  {`Last corrected by ${register.correctedBy.name} on ${formatStamp(register.correctedBy.at)}${register.corrections > 1 ? ` · ${register.corrections} corrections` : ""}`}
                </Text>
              ) : null}
            </div>

            {conflict ? (
              <div className={"slatepencil-px_3 slatepencil-pt_3"}>
                <InlineBanner placement="embedded" status="warning">
                  Someone else saved this register while it was open; the marks shown are theirs, so
                  mark again and save.
                </InlineBanner>
              </div>
            ) : null}

            {!register.workingDay ? (
              <div className={"slatepencil-px_3 slatepencil-pt_3"}>
                <InlineBanner placement="embedded" status="warning">
                  {`This is not a working day for your ${lower(terms.institution.one)}.`}
                </InlineBanner>
              </div>
            ) : null}

            {register.students.length === 0 ? (
              <div className={"slatepencil-px_3 slatepencil-pt_4"}>
                <Text color="tertiary">{`There are no ${lower(terms.person.many)} in this ${lower(terms.section.one)} yet.`}</Text>
              </div>
            ) : (
              <>
                <RegisterMarking
                  students={register.students}
                  draft={draft}
                  canEdit={canEdit}
                  onMark={editing.onMark}
                  onMarkAllPresent={editing.onMarkAllPresent}
                />
                <div className={"slatepencil-py_3"}>
                  <CorrectionsList
                    changes={register.changes}
                    total={register.corrections}
                    formatDate={formatDate}
                  />
                </div>
              </>
            )}
          </>
        )}
      </SidePanel.Body>
      {canEdit && register && register.students.length > 0 ? (
        <SidePanel.Footer>
          <LightButton disabled={!dirty || busy} onClick={editing.undo}>
            Undo changes
          </LightButton>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={!dirty}
            onClick={() => editing.commit()}
          >
            Save attendance
          </Button>
        </SidePanel.Footer>
      ) : null}
      <ReasonDialog
        open={askingReason}
        busy={busy}
        onSubmit={editing.commit}
        onClose={editing.dismissReason}
      />
    </>
  );
}
