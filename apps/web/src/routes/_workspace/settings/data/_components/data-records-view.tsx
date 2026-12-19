import { useRouter } from "@/lib/nav";
import { useState } from "react";

import type {
  ExportCatalogueEntry,
  ExportLogEntry,
  ImportLogEntry,
  RestoreCheckEntry,
} from "@/lib/domain/data-records";
import { IconClock, IconDownload, IconUpload } from "@repo/ui";

import { downloadSheet } from "@/routes/_components/import/sheets/spreadsheet";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { TabbedPage, type PageTab } from "../../_components/tabbed-page";
import {
  assertIntact,
  fileNameOf,
  requestExport,
  requestRestoreCheck,
  sheetOf,
} from "../_lib/download";
import { ExportTab } from "./export-tab";
import { HistoryTab } from "./history-tab";
import { ImportsTab } from "./imports-tab";

// The downloads tab keeps the id `history`, so addresses saved before the imports tab still open it.
const TABS: readonly PageTab[] = [
  { id: "export", label: "Export", icon: IconDownload },
  { id: "imports", label: "Imports", icon: IconUpload },
  { id: "history", label: "Downloads", icon: IconClock },
];

export function DataRecordsView({
  catalogue,
  history,
  imports,
  checks,
  initialTab,
}: {
  catalogue: ExportCatalogueEntry[];
  history: ExportLogEntry[];
  imports: ImportLogEntry[];
  checks: RestoreCheckEntry[];
  initialTab?: string;
}) {
  const router = useRouter();
  const showFailure = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [active, setActive] = useState<{ dataset: string; doing: "download" | "check" } | null>(
    null,
  );

  const run = (dataset: string, doing: "download" | "check", work: () => Promise<unknown>) => {
    setActive({ dataset, doing });
    runBusy(async () => {
      await work();
      router.refresh();
    })
      .catch(showFailure)
      .finally(() => setActive(null));
  };

  const download = (dataset: string, format: "xlsx" | "csv") =>
    run(dataset, "download", async () => {
      const payload = await requestExport(dataset);
      await assertIntact(payload);
      await downloadSheet(format, fileNameOf(payload), sheetOf(payload), { escapeFormulae: true });
    });

  const checkRestore = (dataset: string) =>
    run(dataset, "check", () => requestRestoreCheck(dataset));

  return (
    <TabbedPage label="Data and records" tabs={TABS} initialTab={initialTab}>
      {(tab) => {
        if (tab === "history") return <HistoryTab history={history} />;
        if (tab === "imports") return <ImportsTab imports={imports} />;
        return (
          <ExportTab
            catalogue={catalogue}
            history={history}
            checks={checks}
            busy={busy}
            active={active}
            onDownload={download}
            onCheck={checkRestore}
          />
        );
      }}
    </TabbedPage>
  );
}
