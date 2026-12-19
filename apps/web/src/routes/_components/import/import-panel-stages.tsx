import { useRef } from "react";
import { useCelebration } from "@repo/ui/utilities";

import {
  Button,
  FileDropzone,
  Heading,
  IconCheck,
  IconDownload,
  IconFileUpload,
  InlineBanner,
  LightButton,
  Checkbox,
  Tag,
  Text,
} from "@repo/ui";

import { counted, type Noun } from "@/lib/institution/terms";
import { formatDay } from "@/lib/time/dates";
import { hasColumn } from "./sheets/mapping";
import { problemsRows } from "./sheets/problems-file";
import { downloadSheet, sheetBaseNameOf, type SheetFile } from "./sheets/spreadsheet";
import { type ImportChoice, type ImportReport, type Stage } from "./import-panel-types";

/** The first step: drop a file, or take the template. */
export function UploadStage({
  intro,
  many,
  reading,
  maxRows,
  fileError,
  pick,
  templateFile,
  template,
}: {
  intro?: string;
  many: string;
  reading: boolean;
  maxRows: number;
  fileError: string | null;
  pick: (file: File, signal?: AbortSignal) => Promise<void>;
  templateFile: string;
  template: () => SheetFile;
}) {
  return (
    <>
      {intro ? <Text color="secondary">{intro}</Text> : null}
      <FileDropzone
        aria-label={`Spreadsheet of ${many}`}
        accept=".csv,.xlsx"
        disabled={reading}
        onFile={pick}
      >
        <IconFileUpload size="var(--t-icon-size-xl)" aria-hidden />
        <Text weight="medium" color="primary">
          {reading ? "Reading the file…" : "Drop a spreadsheet here, or choose one"}
        </Text>
        <Text color="tertiary">
          CSV or Excel (.xlsx), up to {maxRows.toLocaleString("en-US")} {many}. The headings can be
          on any of the first rows.
        </Text>
      </FileDropzone>
      {fileError ? (
        <Text color="danger" role="alert">
          {fileError}
        </Text>
      ) : null}
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <LightButton
          startIcon={<IconDownload size="var(--t-icon-size-md)" />}
          onClick={() => void downloadSheet("xlsx", sheetBaseNameOf(templateFile), template())}
        >
          Download the template
        </LightButton>
        <LightButton
          onClick={() => void downloadSheet("csv", sheetBaseNameOf(templateFile), template())}
        >
          CSV
        </LightButton>
      </div>
    </>
  );
}

/** The second step: say which column fills which detail. */
/** The third step: what the server found, and the import itself. */
export function ReviewStage({
  stage,
  noun,
  report,
  checking,
  choice,
  chosenOption,
  setChosenOption,
  facts,
  templateFile,
}: {
  stage: Extract<Stage, { name: "review" }>;
  noun: Noun;
  report: ImportReport | null;
  checking: boolean;
  choice?: ImportChoice;
  chosenOption: boolean;
  setChosenOption: (on: boolean) => void;
  facts?: (report: ImportReport) => string | null;
  templateFile: string;
}) {
  return (
    <>
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
        <Heading level={3} size="md">
          Check the import
        </Heading>
        <Text color="tertiary">
          {stage.fileName} · {counted(stage.sheet.rows.length, noun)}. Nothing is saved yet.
        </Text>
      </div>
      {report ? (
        <div
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
          aria-live="polite"
        >
          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
            <Tag color="green" weight="medium">
              {report.valid} ready to add
            </Tag>
            {(report.alreadyThere ?? 0) > 0 ? (
              <Tag color="gray" weight="medium">
                {report.alreadyThere} already here
              </Tag>
            ) : null}
            {report.errors.length + report.moreErrors > 0 ? (
              <Tag color="orange" weight="medium">
                {report.errors.length + report.moreErrors} need attention
              </Tag>
            ) : null}
          </div>
          {facts?.(report) ? <Text color="secondary">{facts(report)}</Text> : null}
          {report.importedBefore ? (
            <InlineBanner status="warning" layout="compact">
              {`This exact file was imported on ${formatDay(report.importedBefore.on)} at ${report.importedBefore.time} by ${report.importedBefore.byName}, adding ${report.importedBefore.created}; check the counts above before importing it again.`}
            </InlineBanner>
          ) : null}
        </div>
      ) : (
        <Text color="tertiary">{checking ? "Checking…" : ""}</Text>
      )}
      {choice ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-p_3"
          }
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
            }
          >
            <Checkbox
              aria-label={choice.ariaLabel}
              checked={chosenOption}
              onCheckedChange={setChosenOption}
            >
              {choice.title}
            </Checkbox>
            <Text color="tertiary">{choice.hint(report)}</Text>
          </div>
        </div>
      ) : null}
      {report && report.errors.length > 0 ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
          <div
            className={
              "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
            }
          >
            <Text weight="medium" color="primary">
              Rows to fix
            </Text>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
              }
            >
              <LightButton
                startIcon={<IconDownload size="var(--t-icon-size-md)" />}
                onClick={() =>
                  void downloadSheet(
                    "xlsx",
                    `fix-${sheetBaseNameOf(templateFile)}`,
                    problemsRows(stage.sheet, report.errors),
                  )
                }
              >
                Download them
              </LightButton>
              <LightButton
                onClick={() =>
                  void downloadSheet(
                    "csv",
                    `fix-${sheetBaseNameOf(templateFile)}`,
                    problemsRows(stage.sheet, report.errors),
                  )
                }
              >
                CSV
              </LightButton>
            </div>
          </div>
          <ul
            className={
              "slatepencil-m_0 slatepencil-d_flex slatepencil-max-h_256px slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-ov-y_auto slatepencil-p_0"
            }
            aria-label="Rows to fix"
          >
            {report.errors.map((error) => (
              <li key={`${error.line}-${error.message}`}>
                <Text color="secondary">
                  {error.line > 0 ? `Line ${error.line}: ` : ""}
                  {error.message}
                </Text>
              </li>
            ))}
          </ul>
          {report.moreErrors > 0 ? (
            <Text color="tertiary">{`and ${report.moreErrors} more.`}</Text>
          ) : null}
          <Text color="tertiary">
            These are left out. Fix them in the downloaded file, which shows what is wrong in its
            first column, and import it again.
          </Text>
        </div>
      ) : null}
    </>
  );
}

/** The last step: what was added, and what was left out. */
export function DoneStage({
  stage,
  noun,
  choice,
}: {
  stage: Extract<Stage, { name: "done" }>;
  noun: Noun;
  choice?: ImportChoice;
}) {
  const source = useRef<HTMLDivElement>(null);
  useCelebration(source, stage.created > 0 ? "confetti" : null);
  return (
    <div
      ref={source}
      data-foley-enter={stage.created > 0 ? "complete" : undefined}
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3 slatepencil-pt_4"
      }
    >
      <Tag color="green" weight="medium" startIcon={<IconCheck size="var(--t-icon-size-sm)" />}>
        Done
      </Tag>
      <Heading level={2} size="lg">
        {counted(stage.created, noun)} added
      </Heading>
      {stage.made.length > 0 && choice ? (
        <Text color="secondary">{`${choice.madeLabel}: ${stage.made.join(", ")}.`}</Text>
      ) : null}
      {stage.alreadyThere > 0 ? (
        <Text color="tertiary">{`${stage.alreadyThere} were already here and were left as they are.`}</Text>
      ) : null}
      {stage.skipped > 0 ? (
        <Text color="tertiary">
          {stage.skipped} rows were left out. Fix them in the file and import again.
        </Text>
      ) : null}
    </div>
  );
}

/** The footer's buttons for one stage. */
export function StageFooter({
  stage,
  noun,
  many,
  tooMany,
  nameKeys,
  report,
  checking,
  importing,
  goUpload,
  goReview,
  goMap,
  runImport,
  onClose,
}: {
  stage: Stage;
  noun: Noun;
  many: string;
  tooMany: boolean;
  nameKeys: readonly string[];
  report: ImportReport | null;
  checking: boolean;
  importing: boolean;
  goUpload: () => void;
  goReview: () => void;
  goMap: () => void;
  runImport: () => void;
  onClose: () => void;
}) {
  if (stage.name === "map") {
    return (
      <>
        <Button onClick={goUpload}>Back</Button>
        <Button
          variant="solid"
          color="accent"
          disabled={!stage.sheet || tooMany || !hasColumn(stage.mapping, nameKeys)}
          onClick={goReview}
        >
          Check the file
        </Button>
      </>
    );
  }
  if (stage.name === "review") {
    return (
      <>
        <Button onClick={goMap}>Back</Button>
        <Button
          variant="solid"
          color="accent"
          loading={importing}
          disabled={checking || !report || report.valid === 0}
          onClick={runImport}
        >
          {report ? `Import ${counted(report.valid, noun)}` : "Import"}
        </Button>
      </>
    );
  }
  if (stage.name === "done") {
    return (
      <Button variant="solid" color="accent" onClick={onClose}>
        {`View ${many}`}
      </Button>
    );
  }
  return null;
}
