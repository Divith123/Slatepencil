import { useEffect, useState } from "react";

import {
  Avatar,
  Chip,
  DetailSection,
  Heading,
  IconCalendar,
  OverflowingTextWithTooltip,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { StudentIdentity } from "@/routes/_components/records/student-identity";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchHistory } from "../../_lib/attendance-api";
import { STATUS_LABELS, type AttendanceHistory } from "../../_lib/types";
import { CorrectionsList } from "../register/corrections-list";
import { PercentTag, StatusTag } from "../status-tags";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/** One student's marks over the period of the report, newest first. */
export function StudentAttendancePanel({
  studentId,
  from,
  to,
  onClose,
}: {
  studentId: string;
  from: string;
  to: string;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const [history, setHistory] = useState<AttendanceHistory | null>(null);
  const [failed, setFailed] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    fetchHistory(studentId, from, to)
      .then((loaded) => {
        if (current) setHistory(loaded);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error ? failure.message : "The attendance could not be loaded.",
          );
        }
      });
    return () => {
      current = false;
    };
  }, [studentId, from, to]);

  const name = history ? fullName(history.student) : "";

  return (
    <>
      <RecordPanelTopBar
        chip={
          history ? (
            <Chip
              variant="soft"
              startElement={
                <Avatar colorSeed={history.student.id} name={name} shape="circle" size="xs" />
              }
            >
              {name}
            </Chip>
          ) : null
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!history ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <>
            <div
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-px_3 slatepencil-pt_3"
              }
            >
              <Heading level={2} size="lg">
                {name}
              </Heading>
              <PercentTag percent={history.counts.percent} />
            </div>
            <PropertyList.Root>
              <StudentIdentity
                className={history.student.className}
                sectionName={history.student.sectionName}
                admissionNumber={history.student.admissionNumber}
              />
              <PropertyList.Property icon={<IconCalendar />} label="Dates">
                {`${formatDate(history.from)} to ${formatDate(history.to)}`}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconCalendar />} label="Days marked">
                {history.counts.marked}
              </PropertyList.Property>
            </PropertyList.Root>

            <DetailSection title="Marks" count={history.records.length}>
              {history.records.map((record) => (
                <div
                  key={record.date}
                  className={
                    "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
                  }
                >
                  <div
                    className={
                      "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5"
                    }
                  >
                    <Text weight="medium">{formatDate(record.date)}</Text>
                    {record.note ? (
                      <Text color="tertiary" render={<div className={"slatepencil-min-w_0px"} />}>
                        <OverflowingTextWithTooltip text={record.note} />
                      </Text>
                    ) : null}
                  </div>
                  <StatusTag status={record.status} />
                </div>
              ))}
              {history.records.length === 0 ? (
                <div className={"slatepencil-px_3"}>
                  <Text color="tertiary">Nothing was marked on these dates</Text>
                </div>
              ) : (
                <div className={"slatepencil-px_3 slatepencil-pt_1"}>
                  <Text color="tertiary">
                    {`Late counts as present. ${STATUS_LABELS.leave} counts as away.`}
                  </Text>
                </div>
              )}
            </DetailSection>

            <CorrectionsList
              changes={history.changes.map((change) => ({
                ...change,
                studentId: "",
                studentName: "",
                priorNote: "",
                newNote: "",
              }))}
              total={history.changes.length}
              formatDate={formatDate}
            />
          </>
        )}
      </SidePanel.Body>
    </>
  );
}
