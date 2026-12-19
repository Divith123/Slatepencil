import { useCallback, useEffect, useState, type ReactNode } from "react";

import {
  IconAlignLeft,
  IconCalendar,
  IconComment,
  IconFile,
  IconTask,
  IconClock,
  TabList,
  Tag,
  type IconComponent,
} from "@repo/ui";

import { useTabParam } from "../../layout/module/use-tab-param";
import { fetchSummary, type RecordRef, type Summary } from "./data/activity-api";
import { FilesTab } from "./tabs/files-tab";
import { type Invitee } from "./editing/meeting-form";
import { MeetingsTab } from "./tabs/meetings-tab";
import { NotesTab } from "./tabs/notes-tab";
import { TasksTab } from "./tabs/tasks-tab";
import { TimelineTab } from "./tabs/timeline-tab";

/** One section of a record that only that kind of record has: guardians, the application, access. */
export interface RecordSection {
  id: string;
  label: string;
  icon: IconComponent;
  content: ReactNode;
  /** Shown beside the label when the section counts its items. */
  count?: number;
}

function Counted({ label, count }: { label: string; count: number }) {
  return (
    <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
      {label}
      {count > 0 ? (
        <Tag color="gray" weight="medium" overflow="keep">
          {count}
        </Tag>
      ) : null}
    </span>
  );
}

/** Shared empty list, so the default prop keeps one stable reference across renders. */
const NO_SECTIONS: readonly RecordSection[] = [];

/** What the record is made of: the tabs every record has, and the ones only this kind has. */
export function RecordTabs({
  record,
  canEdit,
  people,
  details,
  sections = NO_SECTIONS,
}: {
  record: RecordRef;
  canEdit: boolean;
  /** Who a meeting can invite with one click. */
  people: Invitee[];
  details?: ReactNode;
  /** What makes this record itself, shown before the tabs every record shares. */
  sections?: readonly RecordSection[];
}) {
  const ids = [
    ...(details ? ["details"] : []),
    ...sections.map((section) => section.id),
    "timeline",
    "notes",
    "tasks",
    "files",
    "meetings",
  ];
  // The record's own section leads; a panel that shows the fields leads with them.
  const [tab, select] = useTabParam(ids, details ? "details" : sections[0]?.id);
  const [summary, setSummary] = useState<Summary | null>(null);
  // Bumped whenever a tab changes something, so the timeline and the counts catch up.
  const [revision, setRevision] = useState(0);

  const refresh = useCallback(() => setRevision((current) => current + 1), []);

  useEffect(() => {
    let current = true;
    fetchSummary(record)
      .then((loaded) => {
        if (current) setSummary(loaded);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [record, revision]);

  const section = sections.find((candidate) => candidate.id === tab);
  const tabs: { id: string; label: ReactNode; icon?: IconComponent }[] = [
    ...(details ? [{ id: "details", label: "Details", icon: IconAlignLeft as IconComponent }] : []),
    ...sections.map((candidate) => ({
      id: candidate.id,
      label: candidate.count ? (
        <Counted label={candidate.label} count={candidate.count} />
      ) : (
        candidate.label
      ),
      icon: details ? undefined : candidate.icon,
    })),
    { id: "timeline", label: "Timeline", icon: IconClock },
    {
      id: "notes",
      label: <Counted label="Notes" count={summary?.notes ?? 0} />,
      icon: IconComment,
    },
    {
      id: "tasks",
      label: <Counted label="Tasks" count={summary?.openTasks ?? 0} />,
      icon: IconTask,
    },
    { id: "files", label: <Counted label="Files" count={summary?.files ?? 0} />, icon: IconFile },
    {
      id: "meetings",
      label: <Counted label="Meetings" count={summary?.upcomingMeetings ?? 0} />,
      icon: IconCalendar,
    },
  ];

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <TabList
        aria-label="Record"
        value={tab}
        onValueChange={select}
        // In the narrow panel the labels alone fit on one line; the page has room for the pictures too.
        tabs={tabs.map(({ id, label, icon }) => ({ id, label, icon }))}
      />
      <div
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
        }
      >
        {tab === "details" ? details : null}
        {section ? section.content : null}
        {tab === "timeline" ? <TimelineTab record={record} refreshKey={revision} /> : null}
        {tab === "notes" ? (
          <NotesTab record={record} canEdit={canEdit} onChanged={refresh} />
        ) : null}
        {tab === "tasks" ? (
          <TasksTab record={record} canEdit={canEdit} onChanged={refresh} />
        ) : null}
        {tab === "files" ? (
          <FilesTab record={record} canEdit={canEdit} onChanged={refresh} />
        ) : null}
        {tab === "meetings" ? (
          <MeetingsTab record={record} canEdit={canEdit} people={people} onChanged={refresh} />
        ) : null}
      </div>
    </div>
  );
}
