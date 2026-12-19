import { useCallback, useMemo } from "react";
import {
  CERTIFICATE_KIND_IDS,
  CERTIFICATE_STATUS_LABELS,
  type CertificateDetailDto,
  type CertificateDto,
  type CertificateStatus,
  type CertificateTemplateDto,
} from "@/lib/domain/certificates";
import type { RequestDetailDto } from "@/lib/domain/requests";
import { IconFilter, IconTag, ViewBarPicker } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useListCounts } from "@/lib/lists/list-counts";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import {
  fetchCertificates,
  fetchCounts,
  type CertificateCounts,
  type CertificateQuery,
} from "../_lib/certificates-api";
import { kindLabel } from "../_lib/presentation";
import { CertificatePanel } from "./certificate-panel";
import { CertificatesTable } from "./certificates-table";
import { PreparePanel } from "./prepare-panel";

const DEFAULT_FILTERS: Omit<CertificateQuery, "q"> = { status: "", kind: "" };

const STATUS_OPTIONS = [
  { id: "", label: "Any status" },
  ...(Object.keys(CERTIFICATE_STATUS_LABELS) as CertificateStatus[]).map((status) => ({
    id: status,
    label: CERTIFICATE_STATUS_LABELS[status],
  })),
];
const KIND_OPTIONS = [
  { id: "", label: "Every kind" },
  ...CERTIFICATE_KIND_IDS.map((kind) => ({ id: kind, label: kindLabel(kind) })),
];

export type Panel =
  | { kind: "new"; requestId: string | null; studentId: string | null }
  | { kind: "certificate"; id: string };

/**
 * The register: what waits to be signed and what was issued, one certificate at a time beside it.
 * Preparing a draft is open to those who keep the register; issuing and revoking to those who
 * sign for the institution, which each certificate says in its `can`.
 */
export function CertificatesView({
  initial,
  counts: initialCounts,
  templates,
  request,
  initialPanel,
  canPrepare,
  canManageTemplates,
}: {
  initial: { certificates: CertificateDto[]; total: number };
  counts: CertificateCounts;
  templates: CertificateTemplateDto[];
  request: RequestDetailDto | null;
  initialPanel: Panel | null;
  canPrepare: boolean;
  canManageTemplates: boolean;
}) {
  const say = usePhrase();
  const list = usePagedList({
    initial: { items: initial.certificates, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchCertificates,
    failure: "The certificates could not be loaded.",
  });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(initialPanel);
  const { items, total, query } = list;
  const filtered = query.q !== "" || query.status !== "" || query.kind !== "";
  const empty = total === 0 && !filtered && !list.loading;

  const { counts, refresh, changed } = useListCounts({
    initial: initialCounts,
    fetchCounts,
    reload: list.reload,
    patch: list.patch,
  });

  /** A certificate made just now, a draft or a replacement: new to the list, and opened. */
  const created = useCallback(
    (next: CertificateDetailDto) => {
      refresh();
      setPanel({ kind: "certificate", id: next.id });
    },
    [refresh, setPanel],
  );

  const prepare = () => setPanel({ kind: "new", requestId: null, studentId: null });
  const filters = useMemo(
    () =>
      [
        query.status !== "" ? (
          <FilterChip
            key="status"
            name="Status"
            label={CERTIFICATE_STATUS_LABELS[query.status as CertificateStatus]}
            onClear={() => list.setFilter("status", "")}
          />
        ) : null,
        query.kind !== "" ? (
          <FilterChip
            key="kind"
            name="Kind"
            label={KIND_OPTIONS.find((one) => one.id === query.kind)?.label ?? query.kind}
            onClear={() => list.setFilter("kind", "")}
          />
        ) : null,
      ].filter(Boolean),
    [query.status, query.kind, list],
  );

  return (
    <RecordListLayout
      actions={
        canPrepare ? <NewRecordButton label="Prepare certificate" onClick={prepare} /> : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Waiting to be signed", value: String(counts.drafts), hint: "Drafts" },
            { label: "Issued this year", value: String(counts.issuedThisYear) },
            { label: "Revoked", value: String(counts.revoked), hint: "Replaced or withdrawn" },
          ]}
        />
      }
      empty={
        empty ? (
          <EmptyList
            mascot="lantern"
            title="No certificates yet"
            description={say(
              "Prepare one for {a person} from a template, and it is numbered and given a code anyone can check it by when it is signed.",
            )}
            actions={[
              canPrepare &&
                templates.length > 0 && { label: "Prepare certificate", onClick: prepare },
              canManageTemplates &&
                templates.length === 0 && {
                  label: "Add a template",
                  href: "/settings/certificates",
                },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Certificates view",
        start: <ViewName name="All certificates" count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search certificates"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <ViewBarPicker
              label="Kind"
              title="Kind"
              icon={<IconTag size="var(--t-icon-size-md)" />}
              options={KIND_OPTIONS}
              value={query.kind}
              active={query.kind !== ""}
              onValueChange={(next) => list.setFilter("kind", String(next))}
            />
            <ViewBarPicker
              label="Status"
              title="Status"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={STATUS_OPTIONS}
              value={query.status}
              active={query.status !== ""}
              onValueChange={(next) => list.setFilter("status", String(next))}
            />
          </>
        ),
        details: filters.length > 0 ? <>{filters}</> : undefined,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? "Prepare certificate" : "Certificate",
        content:
          shown?.kind === "new" ? (
            <PreparePanel
              key={`new-${shown.requestId ?? ""}-${shown.studentId ?? ""}`}
              templates={templates}
              request={shown.requestId && request?.id === shown.requestId ? request : null}
              studentId={shown.studentId}
              canManageTemplates={canManageTemplates}
              onPrepared={created}
              onClose={closePanel}
            />
          ) : shown?.kind === "certificate" ? (
            <CertificatePanel
              key={shown.id}
              id={shown.id}
              onChanged={changed}
              onShow={(next) => setPanel({ kind: "certificate", id: next })}
              onCreated={created}
              onDiscarded={() => {
                closePanel();
                refresh();
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No certificates match this search." />
      ) : (
        <CertificatesTable
          certificates={items}
          total={total}
          openId={panel?.kind === "certificate" ? panel.id : null}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={(id) => setPanel({ kind: "certificate", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
