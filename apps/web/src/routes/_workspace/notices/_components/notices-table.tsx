import { useMemo } from "react";

import {
  IconAlignLeft,
  IconCalendar,
  IconCheck,
  IconSchool,
  IconSend,
  IconTag,
  IconUser,
  IconUsers,
  OverflowingTextWithTooltip,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import type { Notice } from "../_lib/types";
import { AudienceTag, NoticeTitle, StatusTag } from "./notice-tags";

/** "All classes", or the names of the classes a notice is for. */
const classesOf = (notice: Notice, everyone: string): string =>
  notice.audience === "staff"
    ? ""
    : notice.allClasses
      ? everyone
      : notice.classes.map((item) => item.name).join(", ");

export function NoticesTable({
  notices,
  total,
  noun,
  openId,
  hasMore,
  onOpen,
  onEndReached,
  pending,
}: {
  notices: Notice[];
  total: number;
  /** What the notices are called here, lower case, for the count under the table. */
  noun: string;
  openId: string | null;
  hasMore: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
  /** The rows are being replaced by a search or filter. */
  pending?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const columns = useMemo<GridColumn<Notice>[]>(
    () => [
      {
        id: "title",
        label: "Title",
        icon: <IconAlignLeft />,
        width: 280,
        primary: true,
        render: (notice) => <NoticeTitle title={notice.title} pinned={notice.pinned} />,
      },
      {
        id: "audience",
        label: "Audience",
        icon: <IconUsers />,
        width: 120,
        render: (notice) => <AudienceTag audience={notice.audience} />,
      },
      {
        id: "classes",
        label: terms.group.many,
        icon: <IconSchool />,
        width: 190,
        tone: "secondary",
        render: (notice) => (
          <OverflowingTextWithTooltip text={classesOf(notice, `All ${lower(terms.group.many)}`)} />
        ),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 120,
        render: (notice) => <StatusTag status={notice.status} />,
      },
      {
        id: "confirm",
        label: "Confirmation",
        icon: <IconCheck />,
        width: 150,
        tone: "secondary",
        render: (notice) => (notice.requireAcknowledgement ? "Readers confirm" : "Not asked"),
      },
      {
        id: "published",
        label: "Published",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (notice) => formatDate(notice.publishedOn),
      },
      {
        id: "reach",
        label: "Reach",
        icon: <IconSend />,
        width: 100,
        tone: "secondary",
        render: (notice) => notice.reach,
      },
      {
        id: "author",
        label: "Author",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (notice) => <OverflowingTextWithTooltip text={notice.createdByName} />,
      },
    ],
    [terms, formatDate],
  );

  return (
    <DataGrid
      label={terms.notice.many}
      storageKey="notices"
      columns={columns}
      rows={notices}
      rowName={(notice) => notice.title}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={noun}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
