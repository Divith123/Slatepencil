import { useRouter } from "@/lib/nav";
import { useEffect, useMemo, useRef, useState } from "react";

import type { CaseCountsDto, CaseDto, CaseListDto } from "@/lib/domain/workflows";
import {
  IconAlignLeft,
  IconClock,
  IconTarget,
  IconUser,
  IconUsersGroup,
  SearchInput,
  Section,
  Text,
} from "@repo/ui";

import { CaseStateTag, stepLine } from "@/routes/_components/workflows/case-state";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { relativeTime } from "@/lib/time/dates";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchCases } from "../_lib/workflows-api";

const VIEWS = [
  { value: "", label: "Every request" },
  { value: "stalled", label: "Stuck" },
  { value: "pending", label: "Waiting" },
  { value: "approved", label: "Approved" },
  { value: "rejected", label: "Rejected" },
  { value: "cancelled", label: "Cancelled" },
];

/** Every request in the institution, those that are stuck first, for whoever has to step in. */
export function CasesSheet({ initial }: { initial: CaseListDto }) {
  const router = useRouter();
  const fail = useFailureToast();
  const [view, setView] = useState("");
  const [search, setSearch] = useState("");
  const [cases, setCases] = useState<CaseDto[]>(initial.cases);
  const [counts, setCounts] = useState<CaseCountsDto>(initial.counts);
  const [total, setTotal] = useState(initial.total);
  const first = useRef(true);

  useEffect(() => {
    // The server already sent the unfiltered list.
    if (first.current) {
      first.current = false;
      return;
    }
    const timer = setTimeout(() => {
      fetchCases({
        state: view === "stalled" ? "" : view,
        stalled: view === "stalled" ? "1" : "",
        q: search,
      })
        .then((page) => {
          setCases(page.cases);
          setCounts(page.counts);
          setTotal(page.total);
        })
        .catch(fail);
    }, 250);
    return () => clearTimeout(timer);
  }, [view, search, fail]);

  const columns = useMemo<GridColumn<CaseDto>[]>(
    () => [
      {
        id: "title",
        label: "Request",
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => row.title,
      },
      {
        id: "flow",
        label: "Flow",
        icon: <IconUsersGroup />,
        width: 180,
        tone: "secondary",
        render: (row) => row.flowName,
      },
      {
        id: "by",
        label: "Asked by",
        icon: <IconUser />,
        width: 170,
        tone: "secondary",
        render: (row) => row.requestedBy.name,
      },
      {
        id: "state",
        label: "State",
        icon: <IconTarget />,
        width: 240,
        render: (row) => <CaseStateTag state={row.state} stalled={row.stalled} />,
      },
      {
        id: "step",
        label: "At",
        icon: <IconClock />,
        width: 260,
        tone: "secondary",
        render: (row) =>
          row.state === "pending"
            ? `${stepLine(row)}${row.escalations > 0 ? `, escalated ${row.escalations}×` : ""}`
            : "",
      },
      {
        id: "waiting",
        label: "Waiting since",
        icon: <IconClock />,
        width: 140,
        tone: "secondary",
        render: (row) => (row.state === "pending" ? relativeTime(row.stepStartedAt) : ""),
      },
    ],
    [],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Requests"
        description="Everything asked of a flow. A stuck request has been escalated as far as it goes: hand it to someone, or start the step over."
      />
      <StatStrip
        stats={[
          { label: "Waiting", value: String(counts.pending) },
          { label: "Stuck", value: String(counts.stalled) },
          { label: "Approved", value: String(counts.approved) },
          { label: "Rejected", value: String(counts.rejected) },
        ]}
      />
      <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
        <div className={"slatepencil-w_200px"}>
          <OptionSelect
            label="Show"
            value={view}
            options={VIEWS}
            onChange={(next) => setView(next ?? "")}
          />
        </div>
        <div className={"slatepencil-w_240px"}>
          <SearchInput
            aria-label="Search requests"
            placeholder="Search requests..."
            value={search}
            onValueChange={setSearch}
          />
        </div>
      </div>
      {cases.length === 0 ? (
        <Text color="secondary">
          {view !== "" || search !== "" ? "No request matches." : "Nobody has asked yet."}
        </Text>
      ) : (
        <DataGrid
          label="Requests"
          storageKey="workflow-cases"
          columns={columns}
          rows={cases}
          rowName={(row) => row.title}
          onOpen={(id) => router.push(`/approvals/${id}`)}
          total={total}
          noun={total === 1 ? "request" : "requests"}
        />
      )}
    </Section.Root>
  );
}
