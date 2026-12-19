import { useCallback, useEffect, useState, type ReactNode } from "react";

import {
  Button,
  IconCalendar,
  IconCash,
  IconCertificate,
  IconComment,
  IconEdit,
  IconFile,
  IconKey,
  IconCheck,
  IconMail,
  IconTask,
  IconUser,
  IconUserPlus,
  IconUsers,
  Text,
  type IconComponent,
} from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchTimeline, type Activity, type RecordRef } from "../data/activity-api";
import { TimelineItem } from "./timeline-item";
import { useBusy } from "@/lib/ui/busy";

const ICONS: [prefix: string, icon: IconComponent][] = [
  ["student.created", IconUserPlus],
  ["student.moved_up", IconCheck],
  ["staff.created", IconUserPlus],
  ["applicant.created", IconUserPlus],
  ["applicant.enrolled", IconCheck],
  ["applicant.", IconEdit],
  ["staff.invit", IconMail],
  ["staff.", IconEdit],
  ["student.", IconEdit],
  ["guardian.", IconUsers],
  ["portal.", IconKey],
  ["fee.", IconCash],
  ["attendance.", IconTask],
  ["note.", IconComment],
  ["task.", IconTask],
  ["meeting.", IconCalendar],
  ["file.", IconFile],
  ["certificate.", IconCertificate],
];

/** The mark in front of an entry, by what kind of thing happened. */
const iconFor = (kind: string): IconComponent =>
  ICONS.find(([prefix]) => kind.startsWith(prefix))?.[1] ?? IconUser;

function Entry({ entry }: { entry: Activity }): ReactNode {
  // The API says each line in the institution's words; it is shown as it comes.
  const line = entry.summary;
  const changes = entry.details.changes ?? [];
  return (
    <TimelineItem icon={iconFor(entry.kind)} at={entry.createdAt}>
      <Text render={<span className={"slatepencil-ov-wrap_break-word"} />}>
        {entry.actorName ? (
          <>
            <Text weight="medium" render={<span />}>
              {entry.actorName}
            </Text>{" "}
          </>
        ) : null}
        <Text color="secondary" render={<span />}>
          {entry.actorName ? line : line.charAt(0).toUpperCase() + line.slice(1)}
        </Text>
      </Text>
      {changes.length > 1
        ? changes.map((change) => (
            <Text
              key={change.label}
              color="tertiary"
              render={<span className={"slatepencil-ov-wrap_break-word"} />}
            >
              {`${change.label}: ${change.from || "empty"} → ${change.to || "empty"}`}
            </Text>
          ))
        : null}
    </TimelineItem>
  );
}

/** Everything that has happened to a record, newest first, as the school's people and the system did it. */
export function TimelineTab({ record, refreshKey }: { record: RecordRef; refreshKey: number }) {
  const [entries, setEntries] = useState<Activity[]>([]);
  const [hasMore, setHasMore] = useState(false);
  const [status, setStatus] = useState<"loading" | "ready" | "failed">("loading");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const fail = useFailureToast();

  const load = useCallback(async () => {
    try {
      const page = await fetchTimeline(record);
      setEntries(page.activity);
      setHasMore(page.hasMore);
      setStatus("ready");
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : "The timeline could not be loaded.");
      setStatus("failed");
    }
  }, [record]);

  // Opened again whenever something was added, changed or removed on another tab.
  useEffect(() => {
    void load();
  }, [load, refreshKey]);

  async function older() {
    const last = entries[entries.length - 1];
    if (!last) return;
    await runBusy(async () => {
      try {
        const page = await fetchTimeline(record, last.createdAt);
        setEntries((current) => [
          ...current,
          ...page.activity.filter((item) => !current.some((kept) => kept.id === item.id)),
        ]);
        setHasMore(page.hasMore);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (status !== "ready") return <PanelPlaceholder error={error} />;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"
      }
    >
      {entries.length === 0 ? (
        <EmptyList
          mascot="dino"
          title="Nothing yet"
          description="What happens to this record is listed here."
        />
      ) : (
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0"
          }
          aria-label="Timeline"
        >
          {entries.map((entry) => (
            <Entry key={entry.id} entry={entry} />
          ))}
        </ul>
      )}
      {hasMore ? (
        <div className={"slatepencil-d_flex slatepencil-jc_center"}>
          <Button size="sm" loading={busy} onClick={() => void older()}>
            Show earlier
          </Button>
        </div>
      ) : null}
    </div>
  );
}
