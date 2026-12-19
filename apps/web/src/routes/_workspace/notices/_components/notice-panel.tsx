import { useEffect, useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconAnnouncement,
  IconCalendar,
  IconCheck,
  IconPin,
  IconUser,
  IconUsers,
  PropertyList,
  SidePanel,
  Text,
  useToast,
} from "@repo/ui";

import { ClassChecklist } from "@/routes/_components/forms/fields/class-checklist";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import {
  confirmNotice,
  markNoticeRead,
  setPublished,
  updateNotice,
  type NoticeInput,
} from "../_lib/notices-api";
import { AUDIENCES, type Notice } from "../_lib/types";
import { BodyEditor } from "./body-editor";
import { NoticeReach } from "./notice-reach";
import { StatusTag } from "./notice-tags";
import { useAudienceLabels } from "../_lib/use-audience";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";

const CONFIRM_OPTIONS = [
  { value: "yes", label: "Readers confirm it" },
  { value: "no", label: "Not asked" },
];

const PINNED_OPTIONS = [
  { value: "yes", label: "Pinned to the top" },
  { value: "no", label: "Not pinned" },
];

/** One notice: its details and message changed in place by its author, and the means to publish it. */
export function NoticePanel({
  notice,
  classes,
  onChanged,
  onDelete,
  onClose,
}: {
  notice: Notice;
  classes: SchoolClass[];
  onChanged: (notice: Notice) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const audienceLabels = useAudienceLabels();
  const { enqueueToast } = useToast();
  const fail = useFailureToast();
  const [saving, runBusy] = useBusy();
  const [publishing, setPublishing] = useState(false);
  const editable = notice.canManage;
  const [confirming, setConfirming] = useState(false);

  // Opening a notice is what counts as reading it, for those it is addressed to.
  useEffect(() => {
    if (notice.status !== "draft") markNoticeRead(notice.id).catch(() => undefined);
  }, [notice.id, notice.status]);

  async function confirm() {
    setConfirming(true);
    try {
      onChanged(await confirmNotice(notice.id));
    } catch (failure) {
      fail(failure);
    } finally {
      setConfirming(false);
    }
  }

  const change = async (changes: NoticeInput) => onChanged(await updateNotice(notice.id, changes));

  async function toggleClasses(next: Set<string>) {
    // A guardian notice must reach someone; ticking every class is the same as "every class".
    if (next.size === 0) return fail(new Error(`Choose at least one ${lower(terms.group.one)}.`));
    await runBusy(async () => {
      try {
        await change({ classIds: next.size === classes.length ? [] : [...next] });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  async function publish(published: boolean) {
    setPublishing(true);
    try {
      onChanged(await setPublished(notice.id, published));
      enqueueToast({
        variant: "success",
        children: published
          ? `${terms.notice.one} published`
          : `${terms.notice.one} taken off show`,
        duration: 2000,
      });
    } catch (failure) {
      fail(failure);
    } finally {
      setPublishing(false);
    }
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconAnnouncement size="var(--t-icon-size-md)" />}>
            {terms.notice.one}
          </Chip>
        }
        menu={
          editable
            ? {
                optionsLabel: `${terms.notice.one} options`,
                deleteLabel: `Delete ${lower(terms.notice.one)}`,
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-px_3 slatepencil-pt_3"
          }
        >
          <Heading level={2} size="lg">
            {notice.title}
          </Heading>
          <StatusTag status={notice.status} />
        </div>
        <RecordProperties disabled={!editable} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Title"
            value={notice.title}
            onSave={(title) => change({ title })}
          />
          <SelectProperty
            icon={<IconUsers />}
            label="For"
            value={notice.audience}
            options={AUDIENCES.map((value) => ({ value, label: audienceLabels[value] }))}
            onSave={async (audience) => {
              if (audience) await change({ audience: audience as Notice["audience"] });
            }}
          />
          <SelectProperty
            icon={<IconPin />}
            label="Pinned"
            value={notice.pinned ? "yes" : "no"}
            options={PINNED_OPTIONS}
            onSave={async (next) => change({ pinned: next === "yes" })}
          />
          <SelectProperty
            icon={<IconCheck />}
            label="Confirmation"
            value={notice.requireAcknowledgement ? "yes" : "no"}
            options={CONFIRM_OPTIONS}
            onSave={async (next) => change({ requireAcknowledgement: next === "yes" })}
          />
          <DateProperty
            icon={<IconCalendar />}
            label="Ends on"
            placeholder="No end"
            value={notice.expiresOn}
            display={notice.expiresOn ? formatDate(notice.expiresOn) : null}
            onSave={(expiresOn) => change({ expiresOn })}
          />
        </RecordProperties>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconCalendar />} label="Published" placeholder="Not yet">
            {notice.publishedOn ? formatDate(notice.publishedOn) : null}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUsers />} label="Reaches">
            {notice.reach === 1 ? "1 person" : `${notice.reach} people`}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUser />} label="Written by" placeholder="Unknown">
            {notice.createdByName || null}
          </PropertyList.Property>
        </PropertyList.Root>

        {notice.asksMe ? (
          <DetailSection title="Please confirm">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_3"
              }
            >
              <Text color="secondary">
                {notice.revision > 1
                  ? "The words changed since the last time. Read them again, then confirm."
                  : "Read the message below, then confirm you have."}
              </Text>
              <Button
                variant="solid"
                color="accent"
                loading={confirming}
                onClick={() => void confirm()}
              >
                I have read this
              </Button>
            </div>
          </DetailSection>
        ) : notice.requireAcknowledgement && notice.acknowledgedAt ? (
          <div className={"slatepencil-px_3 slatepencil-pt_2"}>
            <Text color="tertiary">{`You confirmed it on ${formatDate(notice.acknowledgedAt.slice(0, 10))}.`}</Text>
          </div>
        ) : null}

        <DetailSection title="Message">
          <BodyEditor value={notice.body} editable={editable} onSave={(body) => change({ body })} />
        </DetailSection>

        {editable ? <NoticeReach notice={notice} /> : null}

        {notice.audience !== "staff" ? (
          <DetailSection
            title={terms.group.many}
            count={notice.allClasses ? undefined : notice.classes.length}
          >
            <div className={"slatepencil-px_3 slatepencil-pb_1"}>
              <Text color="tertiary">
                {notice.allClasses
                  ? `Goes to every ${lower(terms.group.one)}, including any added later.`
                  : notice.classes.length === 0
                    ? `No ${lower(terms.group.one)} is left, so no ${lower(terms.guardian.one)} is reached.`
                    : `Goes to the ${lower(terms.guardian.many)} of the ticked ${lower(terms.group.many)} only.`}
              </Text>
            </div>
            <ClassChecklist
              classes={classes}
              picked={
                new Set(
                  notice.allClasses
                    ? classes.map((item) => item.id)
                    : notice.classes.map((item) => item.id),
                )
              }
              disabled={!editable || saving}
              onChange={(next) => void toggleClasses(next)}
            />
          </DetailSection>
        ) : null}
      </SidePanel.Body>
      {editable ? (
        <SidePanel.Footer>
          {notice.status === "draft" ? (
            <Button
              variant="solid"
              color="accent"
              loading={publishing}
              onClick={() => void publish(true)}
            >
              Publish
            </Button>
          ) : (
            <Button loading={publishing} onClick={() => void publish(false)}>
              Take off show
            </Button>
          )}
        </SidePanel.Footer>
      ) : null}
    </>
  );
}
