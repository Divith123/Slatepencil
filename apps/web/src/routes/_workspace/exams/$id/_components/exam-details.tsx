import {
  DetailSection,
  Heading,
  IconAlignLeft,
  IconCalendar,
  IconSchool,
  IconTag,
  PropertyList,
  Text,
} from "@repo/ui";

import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { SCALE_LABELS, progressText, publishHint } from "../../_lib/format";
import type { ExamRecord } from "../../_lib/use-exam";
import type { ExamDetail, ScaleId } from "../../_lib/types";
import { ExamStatusTag } from "../../_components/exam-tag";

const SCALE_OPTIONS = (Object.keys(SCALE_LABELS) as ScaleId[]).map((value) => ({
  value,
  label: SCALE_LABELS[value],
}));

/**
 * What is kept on an exam, editable in place while the results are a draft, and where the marking
 * stands: how many marks are in and, if the results cannot be published yet, what is missing.
 */
export function ExamDetails({
  exam,
  record,
  canEdit,
}: {
  exam: ExamDetail;
  record: ExamRecord;
  canEdit: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const published = exam.status === "published";
  const hint = publishHint(exam.progress, {
    subject: lower(terms.subject.many),
    person: lower(terms.person.many),
  });

  return (
    <>
      <div className={"slatepencil-px_3 slatepencil-pt_3"}>
        <Heading level={2} size="lg">
          {exam.name}
        </Heading>
      </div>
      <RecordProperties disabled={!canEdit || published || exam.locked} onError={record.fail}>
        <TextProperty
          icon={<IconAlignLeft />}
          label="Name"
          value={exam.name}
          onSave={(name) => (name.trim() === "" ? Promise.resolve() : record.change({ name }))}
        />
        <PropertyList.Property icon={<IconSchool />} label={terms.group.one}>
          {exam.className}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label={terms.academicYear.one}>
          {exam.yearName}
        </PropertyList.Property>
        <DateProperty
          icon={<IconCalendar />}
          label="Starts"
          value={exam.startDate}
          display={exam.startDate ? formatDate(exam.startDate) : null}
          onSave={(startDate) => record.change({ startDate })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Ends"
          value={exam.endDate}
          display={exam.endDate ? formatDate(exam.endDate) : null}
          onSave={(endDate) => record.change({ endDate })}
        />
        <SelectProperty
          icon={<IconTag />}
          label="Grading"
          value={exam.gradeScale}
          options={SCALE_OPTIONS}
          onSave={async (next) => {
            if (next !== null) await record.change({ gradeScale: next });
          }}
        />
      </RecordProperties>

      <DetailSection title="Results">
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
          }
        >
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
            <ExamStatusTag status={exam.status} />
            <Text color="secondary">{progressText(exam.progress)}</Text>
          </div>
          {exam.locked ? (
            <Text color="tertiary">
              {exam.yearName} is closed, so this {lower(terms.exam.one)} can no longer be changed.
              Reopen the year in Settings to correct it.
            </Text>
          ) : published ? (
            <Text color="tertiary">
              {terms.parent.many} can see these results. Take them back to a draft to change a mark.
            </Text>
          ) : hint ? (
            <Text color="tertiary">{hint}</Text>
          ) : (
            <Text color="tertiary">Every mark is in. Publish the results when you are ready.</Text>
          )}
        </div>
      </DetailSection>
    </>
  );
}
