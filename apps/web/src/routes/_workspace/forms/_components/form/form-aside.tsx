import { asksConsent, describeRetention, type FormDetailDto } from "@/lib/domain/forms";
import {
  Button,
  IconCalendar,
  IconCheckbox,
  IconClock,
  IconDownload,
  IconEyeOff,
  IconSend,
  IconUser,
  IconUsersGroup,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { plural } from "@/lib/format/plural";
import { usePhrase } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { FORM_STATUS, kindLabel } from "../../_lib/format";
import { csvPath } from "../../_lib/forms-api";

/**
 * The left column of a form: where it stands and what can be done to it. What can be done depends
 * on where it stands: a draft is sent, a form that is out is closed, a closed one is opened.
 */
export function FormAside({
  form,
  busy,
  dirty,
  blocker,
  canErase,
  onPublish,
  onClose,
  onReopen,
  onDelete,
  onErase,
}: {
  form: FormDetailDto;
  busy: boolean;
  dirty: boolean;
  /** The first thing that stops it being sent, or null when nothing does. */
  blocker: string | null;
  canErase: boolean;
  onPublish: () => void;
  onClose: () => void;
  onReopen: () => void;
  onDelete: () => void;
  onErase: () => void;
}) {
  const say = usePhrase();
  const formatDate = useFormatDate();
  const status = FORM_STATUS[form.status];
  const sent = form.version > 0;
  const toSend = form.status === "draft" || form.unpublishedChanges;
  const ICON = "var(--t-icon-size-md)";

  return (
    <>
      <AsideHeading title={form.name}>
        <Tag color={status.color} weight="medium">
          {status.label}
        </Tag>
        <Tag color="gray" weight="medium">
          {kindLabel(form.kind)}
        </Tag>
        {sent ? <Tag color="gray" weight="medium">{`Version ${form.version}`}</Tag> : null}
        {form.unpublishedChanges ? (
          <Tag color="amber" weight="medium">
            Changes not sent
          </Tag>
        ) : null}
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconUsersGroup />} label="Goes to">
          {form.allClasses
            ? say("Every {person}'s {guardian.many}")
            : form.classes.map((one) => one.name).join(", ") || "Nobody yet"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCheckbox />} label="Answered">
          {sent ? `${form.answered} of ${form.recipients}` : "Not sent yet"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Open until">
          {form.closesOn ? formatDate(form.closesOn) : "No end"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconClock />} label="Kept for">
          {describeRetention(form.retentionDays)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconEyeOff />} label="Anonymous">
          {form.anonymous ? "Yes" : "No"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCheckbox />} label="Consent">
          {asksConsent(form) ? "Yes" : "No"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconUser />} label="Written by">
          {form.createdByName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconSend />} label="Questions">
          {plural(form.questionCount, "question")}
        </PropertyList.Property>
      </PropertyList.Root>

      {form.canManage ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-p_3"
          }
        >
          {toSend ? (
            <>
              <Button
                variant="solid"
                color="accent"
                loading={busy}
                disabled={blocker !== null}
                startIcon={<IconSend size={ICON} />}
                onClick={onPublish}
              >
                {sent ? "Send the changes" : "Send form"}
              </Button>
              {blocker ? <Text color="tertiary">{blocker}</Text> : null}
              {dirty && blocker === null ? (
                <Text color="tertiary">Unsaved changes are saved as it is sent.</Text>
              ) : null}
            </>
          ) : null}
          {form.status === "open" ? (
            <Button variant="outline" disabled={busy} onClick={onClose}>
              Stop taking answers
            </Button>
          ) : null}
          {form.status === "closed" ? (
            <Button variant="outline" disabled={busy} onClick={onReopen}>
              Take answers again
            </Button>
          ) : null}
          {form.answered > 0 ? (
            <Button
              href={csvPath(form.id)}
              download
              variant="ghost"
              startIcon={<IconDownload size={ICON} />}
            >
              Download answers
            </Button>
          ) : null}
          {canErase && form.answered > 0 ? (
            <Button variant="ghost" color="danger" disabled={busy} onClick={onErase}>
              Erase all answers
            </Button>
          ) : null}
          <Button variant="ghost" color="danger" disabled={busy} onClick={onDelete}>
            Delete form
          </Button>
        </div>
      ) : (
        <div className={"slatepencil-p_3"}>
          <Text color="tertiary">
            Only whoever wrote this form, and the people they name, can read its answers.
          </Text>
        </div>
      )}
    </>
  );
}
