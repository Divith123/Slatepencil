import { Text } from "@repo/ui";

import { TimetableGrid } from "../../../_workspace/timetable/_components/timetable-grid";
import { cellKey } from "../../../_workspace/timetable/_lib/types";
import { placeOf, type ParentTimetable } from "../../_lib/types";
import { PortalEmpty } from "../shell/portal-empty";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** A child's week of lessons, read-only. The grid takes the whole width, as the school's own timetable does. */
export function TimetableView({ data }: { data: ParentTimetable }) {
  const terms = useTerms();
  const { child, periods, days, lessons } = data;
  const byCell = new Map(lessons.map((lesson) => [cellKey(lesson.day, lesson.periodId), lesson]));

  if (!data.placed) {
    return (
      <PortalEmpty
        mascot="frog"
        title={`Not in a ${lower(terms.group.one)} yet`}
        description={`The timetable appears once the ${lower(terms.institution.one)} places your child in a ${lower(terms.group.one)}.`}
      />
    );
  }
  if (periods.length === 0 || lessons.length === 0) {
    return (
      <PortalEmpty
        mascot="crt"
        title="No timetable yet"
        description={`The ${lower(terms.institution.one)} has not set up this ${lower(terms.group.one)}'s week.`}
      />
    );
  }

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div className={"slatepencil-px_4 slatepencil-py_3"}>
        <Text color="tertiary">{`Week of ${placeOf(child, terms)}`}</Text>
      </div>
      <TimetableGrid
        label={`Timetable of ${child.name}`}
        days={days}
        periods={periods}
        cellAt={(day, period) => {
          const lesson = byCell.get(cellKey(day, period.id));
          if (!lesson) return null;
          const detail = [lesson.teacher, lesson.room].filter(Boolean).join(" · ");
          return { primary: lesson.subject, secondary: detail || undefined };
        }}
      />
    </div>
  );
}
