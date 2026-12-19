import { useState } from "react";

import {
  Button,
  Card,
  Heading,
  IconCheck,
  IconCircleOff,
  IconClock,
  IconEdit,
  IconPlus,
  IconTrash,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { formatDayShort } from "@/lib/time/dates";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  createMeeting,
  deleteMeeting,
  fetchMeetings,
  updateMeeting,
  type Meeting,
  type RecordRef,
} from "../data/activity-api";
import { MeetingForm, personKey, type Invitee } from "../editing/meeting-form";
import { TabActions } from "../editing/tab-actions";
import { useCollection } from "../data/use-collection";

const timeRange = (meeting: Meeting) => `${meeting.startTime} – ${meeting.endTime}`;

function MeetingCard({
  meeting,
  canEdit,
  onEdit,
  onStatus,
  onDelete,
}: {
  meeting: Meeting;
  canEdit: boolean;
  onEdit: () => void;
  onStatus: (status: "completed" | "cancelled" | "scheduled") => void;
  onDelete: () => void;
}) {
  const { status } = meeting;
  return (
    <Card.Root width="full">
      <Card.Content className="group">
        <article
          aria-label={meeting.title}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2"
            }
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
              }
            >
              <Heading level={4} size="sm">
                {meeting.title}
              </Heading>
              <Text
                color="tertiary"
                render={
                  <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"} />
                }
              >
                <IconClock size="var(--t-icon-size-md)" />
                {`${formatDayShort(meeting.heldOn)} · ${timeRange(meeting)}`}
              </Text>
              {meeting.location ? <Text color="tertiary">{meeting.location}</Text> : null}
            </div>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-gap_1"
              }
            >
              {status === "cancelled" ? (
                <Tag color="red" weight="medium" overflow="keep">
                  Cancelled
                </Tag>
              ) : status === "completed" ? (
                <Tag color="green" weight="medium" overflow="keep">
                  Held
                </Tag>
              ) : null}
              {canEdit && meeting.canManage ? (
                <RowActionsMenu
                  label={`Options for ${meeting.title}`}
                  actions={[
                    {
                      id: "edit",
                      label: "Edit",
                      icon: <IconEdit size="var(--t-icon-size-md)" />,
                      onSelect: onEdit,
                    },
                    ...(status === "scheduled"
                      ? [
                          {
                            id: "held",
                            label: "Mark as held",
                            icon: <IconCheck size="var(--t-icon-size-md)" />,
                            onSelect: () => onStatus("completed"),
                          },
                          {
                            id: "cancel",
                            label: "Cancel meeting",
                            icon: <IconCircleOff size="var(--t-icon-size-md)" />,
                            onSelect: () => onStatus("cancelled"),
                          },
                        ]
                      : [
                          {
                            id: "again",
                            label: "Schedule again",
                            icon: <IconClock size="var(--t-icon-size-md)" />,
                            onSelect: () => onStatus("scheduled"),
                          },
                        ]),
                    {
                      id: "delete",
                      label: "Delete",
                      danger: true,
                      icon: <IconTrash size="var(--t-icon-size-md)" />,
                      onSelect: onDelete,
                    },
                  ]}
                />
              ) : null}
            </div>
          </div>
          {meeting.attendees.length > 0 ? (
            <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1"}>
              {meeting.attendees.map((person) => (
                <Tag key={personKey(person)} color="gray" weight="medium" overflow="keep">
                  {person.role ? `${person.name} · ${person.role}` : person.name}
                </Tag>
              ))}
            </div>
          ) : null}
          {meeting.notes ? (
            <Text
              color="secondary"
              render={
                <p
                  className={
                    "slatepencil-m_0 slatepencil-ov-wrap_break-word slatepencil-white-space_pre-wrap"
                  }
                />
              }
            >
              {meeting.notes}
            </Text>
          ) : null}
        </article>
      </Card.Content>
    </Card.Root>
  );
}

/** Meetings about a record: those still to come first, then the ones that are past, with their minutes. */
export function MeetingsTab({
  record,
  canEdit,
  people,
  onChanged,
}: {
  record: RecordRef;
  canEdit: boolean;
  /** Who can be invited with one click: the record's own people, such as a student's guardians. */
  people: Invitee[];
  onChanged: () => void;
}) {
  const meetings = useCollection<Meeting>(() => fetchMeetings(record));
  const [editing, setEditing] = useState<string | "new" | null>(null);
  const fail = useFailureToast();
  const removal = useRemoval<Meeting>({
    remove: (meeting) => deleteMeeting(record, meeting.id),
    onRemoved: (meeting) => {
      meetings.drop(meeting.id);
      onChanged();
    },
  });

  async function setStatus(meeting: Meeting, status: "completed" | "cancelled" | "scheduled") {
    try {
      await updateMeeting(record, meeting.id, { status });
      await meetings.reload();
      onChanged();
    } catch (failure) {
      fail(failure);
    }
  }

  if (meetings.status !== "ready") return <PanelPlaceholder error={meetings.error} />;

  const upcoming = meetings.items.filter((meeting) => meeting.phase === "upcoming");
  const past = meetings.items.filter((meeting) => meeting.phase === "past");

  const list = (items: Meeting[], title: string) =>
    items.length === 0 ? null : (
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        <Text color="tertiary" weight="medium">
          {title}
        </Text>
        {items.map((meeting) =>
          editing === meeting.id ? (
            <MeetingForm
              key={meeting.id}
              initial={meeting}
              people={people}
              onCancel={() => setEditing(null)}
              onSave={async (input) => {
                await updateMeeting(record, meeting.id, input);
                setEditing(null);
                await meetings.reload();
                onChanged();
              }}
            />
          ) : (
            <MeetingCard
              key={meeting.id}
              meeting={meeting}
              canEdit={canEdit}
              onEdit={() => setEditing(meeting.id)}
              onStatus={(status) => void setStatus(meeting, status)}
              onDelete={() => removal.ask(meeting)}
            />
          ),
        )}
      </div>
    );

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"
      }
    >
      {canEdit && editing !== "new" && meetings.items.length > 0 ? (
        <TabActions>
          <Button
            size="sm"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => setEditing("new")}
          >
            Schedule
          </Button>
        </TabActions>
      ) : null}
      {editing === "new" ? (
        <MeetingForm
          people={people}
          onCancel={() => setEditing(null)}
          onSave={async (input) => {
            await createMeeting(record, input);
            setEditing(null);
            await meetings.reload();
            onChanged();
          }}
        />
      ) : null}
      {meetings.items.length === 0 && editing !== "new" ? (
        <EmptyList
          mascot="otter"
          title="No meetings yet"
          description="Meetings and other talks about this record are kept here."
          actions={[canEdit && { label: "Schedule a meeting", onClick: () => setEditing("new") }]}
        />
      ) : null}
      {list(upcoming, "Upcoming")}
      {list(past, "Past")}
      <ConfirmDialog
        {...removal.dialog(
          "Delete this meeting?",
          (meeting) => `“${meeting.title}” will be deleted for good.`,
          "Delete",
        )}
      />
    </div>
  );
}
