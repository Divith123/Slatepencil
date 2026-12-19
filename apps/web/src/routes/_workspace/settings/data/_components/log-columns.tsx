import { IconCalendarTime, IconUser } from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { formatDay } from "@/lib/time/dates";

/** An entry of one of the page's logs: who did it, and the day and time it happened there. */
interface Logged {
  byName: string;
  on: string;
  time: string;
}

/** The who and when columns every log on the page ends with. They sort by `by` and `when`. */
export function whoAndWhen<Entry extends Logged>(byLabel: string): GridColumn<Entry>[] {
  return [
    {
      id: "by",
      label: byLabel,
      icon: <IconUser />,
      width: 146,
      tone: "secondary",
      sortKey: "by",
      render: (entry) => entry.byName,
    },
    {
      id: "when",
      label: "When",
      icon: <IconCalendarTime />,
      width: 156,
      tone: "secondary",
      sortKey: "when",
      render: (entry) => `${formatDay(entry.on)}, ${entry.time}`,
    },
  ];
}
