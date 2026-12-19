import { DetailSection, Heading, IconAlignLeft, IconCalendar, Text } from "@repo/ui";

import {
  DateProperty,
  RecordProperties,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { isLocked } from "../../_lib/types";
import type { YearRecord } from "../../_lib/use-year";
import { YearTag } from "../year-tag";

/** Said under the status, in words for someone who has never heard of a lifecycle. */
function explain(year: YearRecord["year"], one: string, say: (text: string) => string): string {
  if (year.status === "upcoming") {
    return `Not started. Start it when the ${one} begins: everyone is moved up, and it becomes the one running.`;
  }
  if (year.status === "current") {
    return say(`This is the ${one} running. {Exam.many} made now are filed under it.`);
  }
  if (year.status === "archived") return `Put away. It can be restored from the list of ${one}s.`;
  return isLocked(year)
    ? say(
        "Closed. Its {exam.many}, marks and {reportCard.many} cannot be changed. Reopen it to correct something.",
      )
    : `Reopened, so that something can be corrected. Close it again when that is done.`;
}

/** What is kept on an academic year, editable in place until it is closed. */
export function YearDetails({ record }: { record: YearRecord }) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const say = usePhrase();
  const { year, fail, change } = record;
  const locked = isLocked(year) || year.status === "archived";
  const one = lower(terms.academicYear.one);

  return (
    <>
      <div className={"slatepencil-px_3 slatepencil-pt_3"}>
        <Heading level={2} size="lg">
          {year.name}
        </Heading>
      </div>
      <RecordProperties disabled={locked} onError={fail}>
        <TextProperty
          icon={<IconAlignLeft />}
          label="Name"
          value={year.name}
          onSave={(name) => (name.trim() === "" ? Promise.resolve() : change({ name }))}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Starts"
          value={year.startDate}
          display={formatDate(year.startDate)}
          onSave={(startDate) => (startDate ? change({ startDate }) : Promise.resolve())}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Ends"
          value={year.endDate}
          display={formatDate(year.endDate)}
          onSave={(endDate) => (endDate ? change({ endDate }) : Promise.resolve())}
        />
      </RecordProperties>
      <DetailSection title="Status">
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
          }
        >
          <div>
            <YearTag status={year.status} />
          </div>
          <Text color="tertiary">{explain(year, one, say)}</Text>
        </div>
      </DetailSection>
    </>
  );
}
