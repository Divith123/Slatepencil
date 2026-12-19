import { useState } from "react";

import { Button, Checkbox, DatePicker, DetailSection, Form, Input, Text, Textarea } from "@repo/ui";

import { ClassChecklist } from "@/routes/_components/forms/fields/class-checklist";
import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { createNotice } from "../_lib/notices-api";
import { AUDIENCES, type Notice, type NoticeAudience } from "../_lib/types";
import { useAudienceLabels } from "../_lib/use-audience";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { useDateOrder } from "@/lib/time/date-format-context";
import type { SchoolClass } from "@/lib/directory/classes";

/** Writes a notice, to keep as a draft or to publish at once. */
export function NewNoticePanel({
  classes,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  onCreated: (notice: Notice) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const terms = useTerms();
  const audienceLabels = useAudienceLabels();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [audience, setAudience] = useState<NoticeAudience>("all");
  const [picked, setPicked] = useState<ReadonlySet<string>>(
    new Set(classes.map((item) => item.id)),
  );
  const [expiresOn, setExpiresOn] = useState<string | null>(null);
  const [confirm, setConfirm] = useState(false);
  const { busy, runBusy, error, setError, firstRef: titleRef } = useFormState();

  async function save(publish: boolean) {
    if (title.trim() === "") return setError(`Give the ${lower(terms.notice.one)} a title.`);
    if (publish && body.trim() === "") return setError("Write the message before publishing it.");
    if (audience !== "staff" && classes.length > 0 && picked.size === 0) {
      return setError(`Choose at least one ${lower(terms.group.one)}.`);
    }
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createNotice(
            {
              title,
              body,
              audience,
              // Every class ticked is "every class", so classes added later are included.
              classIds: picked.size === classes.length ? [] : [...picked],
              expiresOn,
              requireAcknowledgement: confirm,
            },
            publish,
          ),
        );
      } catch (failure) {
        setError(
          failure instanceof Error
            ? failure.message
            : `The ${lower(terms.notice.one)} could not be saved.`,
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${lower(terms.notice.one)}`}
      submitLabel="Publish"
      busy={busy}
      error={error}
      secondary={
        <Button type="button" disabled={busy} onClick={() => void save(false)}>
          Save draft
        </Button>
      }
      onSubmit={() => void save(true)}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="notice-title" label="Title">
          <Input
            ref={titleRef}
            autoComplete="off"
            aria-label={`${terms.notice.one} title`}
            placeholder="Sports day on Friday"
            value={title}
            onValueChange={(next) => {
              setTitle(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="notice-audience" label="For">
          <OptionSelect
            label={`Who the ${lower(terms.notice.one)} is for`}
            value={audience}
            options={AUDIENCES.map((value) => ({ value, label: audienceLabels[value] }))}
            onChange={(next) => next && setAudience(next as NoticeAudience)}
          />
        </Form.Item>
        <Form.Item field="notice-expiresOn" label="Ends on">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Last day it is shown"
            placeholder="No end"
            value={expiresOn}
            onChange={setExpiresOn}
          />
        </Form.Item>
      </div>

      <div className={"slatepencil-px_3 slatepencil-pb_3"}>
        <Checkbox variant="soft" checked={confirm} onCheckedChange={setConfirm}>
          Ask readers to confirm they have read it
        </Checkbox>
      </div>

      <DetailSection title="Message">
        <div className={"slatepencil-px_3"}>
          <Textarea
            resize="auto"
            maxRows={14}
            aria-label="Message"
            placeholder="What do you want people to know?"
            value={body}
            onValueChange={(next) => {
              setBody(next);
              setError(null);
            }}
          />
        </div>
      </DetailSection>

      {audience !== "staff" ? (
        <DetailSection title={terms.group.many} count={picked.size}>
          <div className={"slatepencil-px_3 slatepencil-pb_1"}>
            <Text color="tertiary">{`Untick the ${lower(terms.group.many)} whose ${lower(terms.guardian.many)} should not get it.`}</Text>
          </div>
          <ClassChecklist classes={classes} picked={picked} onChange={setPicked} />
        </DetailSection>
      ) : null}
    </FormPanel>
  );
}
