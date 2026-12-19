import type {
  ExportCatalogueEntry,
  ExportLogEntry,
  RestoreCheckEntry,
} from "@/lib/domain/data-records";
import { Card, InlineBanner, Section } from "@repo/ui";

import { useTerms } from "@/lib/institution/terms-context";
import { describeLists, LIST_GROUPS } from "../_lib/lists";
import { DownloadRow } from "./download-row";

/**
 * The lists a person may download, in groups, each with what is in it, when it was last taken, and
 * whether it was last proved to restore.
 */
export function ExportTab({
  catalogue,
  history,
  checks,
  busy,
  active,
  onDownload,
  onCheck,
}: {
  catalogue: ExportCatalogueEntry[];
  history: ExportLogEntry[];
  checks: RestoreCheckEntry[];
  busy: boolean;
  /** The list being downloaded or checked, and which of the two. */
  active: { dataset: string; doing: "download" | "check" } | null;
  onDownload: (dataset: string, format: "xlsx" | "csv") => void;
  onCheck: (dataset: string) => void;
}) {
  const info = describeLists(useTerms());
  const rowsOf = new Map(catalogue.map((entry) => [entry.dataset, entry.rows]));
  const checkOf = new Map(checks.map((check) => [check.dataset, check]));
  const lastOf = new Map<string, ExportLogEntry>();
  for (const entry of history) if (!lastOf.has(entry.dataset)) lastOf.set(entry.dataset, entry);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_8"}>
      <InlineBanner status="info" layout="compact">
        Each download is checked against the database and recorded, and a restore check runs a list
        through its own import, saving nothing, to show it would come back whole.
      </InlineBanner>
      {LIST_GROUPS.map((group) => {
        const available = group.datasets.filter((dataset) => rowsOf.has(dataset));
        return available.length === 0 ? null : (
          <Section.Root key={group.title}>
            <Section.Header title={group.title} />
            <Card.Root width="full">
              {available.map((dataset, index) => (
                <DownloadRow
                  key={dataset}
                  dataset={dataset}
                  name={info[dataset].name}
                  summary={info[dataset].summary}
                  rows={rowsOf.get(dataset) ?? 0}
                  last={lastOf.get(dataset)}
                  check={checkOf.get(dataset)}
                  divider={index < available.length - 1}
                  loading={busy && active?.dataset === dataset && active.doing === "download"}
                  checking={busy && active?.dataset === dataset && active.doing === "check"}
                  disabled={busy}
                  onDownload={(format) => onDownload(dataset, format)}
                  onCheck={() => onCheck(dataset)}
                />
              ))}
            </Card.Root>
          </Section.Root>
        );
      })}
    </div>
  );
}
