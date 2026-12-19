import { useEffect, useMemo, useState } from "react";

import { IconX, LightIconButton, SidePanel, Text, useToast } from "@repo/ui";

import { lower, type Noun } from "@/lib/institution/terms";
import { buildRows } from "./sheets/mapping";
import {
  MAX_ROWS,
  guessHeaderRow,
  readWorkbook,
  SpreadsheetError,
  type SheetFile,
  type Workbook,
} from "./sheets/spreadsheet";
import {
  chosen,
  type ImportChoice,
  type ImportField,
  type ImportReport,
  type ImportRequest,
  type Stage,
} from "./import-panel-types";
import { StepList } from "./import-step-list";
import { MapStage } from "./import-map-stage";
import { DoneStage, ReviewStage, StageFooter, UploadStage } from "./import-panel-stages";

export type { ImportChoice, ImportField, ImportReport, ImportRequest } from "./import-panel-types";

/**
 * Brings records in from a spreadsheet: choose the file (and, in a workbook, the sheet and the row
 * with the headings), say which column is which, check what would happen, then import. Nothing is
 * saved until the last step. The caller says what the rows are, which details a column can fill,
 * and how to send them; the steps are the same for all.
 */
export function SpreadsheetImportPanel({
  noun,
  fields,
  nameKeys,
  templateFile,
  template,
  send,
  choice,
  intro,
  maxRows = MAX_ROWS,
  facts,
  preloaded,
  onImported,
  onClose,
}: {
  /** What a row is, capitalised: "Student", "Staff member". */
  noun: Noun;
  fields: readonly ImportField[];
  /** A row needs one of these to have a name. */
  nameKeys: readonly string[];
  templateFile: string;
  template: () => SheetFile;
  send: (
    rows: Record<string, string | number>[],
    options: ImportRequest & { choice: boolean },
  ) => Promise<ImportReport>;
  choice?: ImportChoice;
  /** What this brings in and what it needs first, under the file box. */
  intro?: string;
  /** The most rows one import takes; the server holds the same limit. */
  maxRows?: number;
  /** A line of what the check found beyond the counts, such as "3 classes and 12 sections". */
  facts?: (report: ImportReport) => string | null;
  /** A file already read, so the panel opens at the columns. */
  preloaded?: { fileName: string; book: Workbook };
  onImported: () => void;
  onClose: () => void;
}) {
  const { enqueueToast } = useToast();
  const [stage, setStage] = useState<Stage>(() => {
    if (!preloaded) return { name: "upload" };
    const first = preloaded.book.sheets[0]?.table ?? [];
    const headerRow = guessHeaderRow(first);
    return {
      name: "map",
      fileName: preloaded.fileName,
      book: preloaded.book,
      sheetIndex: 0,
      headerRow,
      ...chosen(preloaded.book, 0, headerRow, fields),
    };
  });
  const [fileError, setFileError] = useState<string | null>(null);
  const [reading, setReading] = useState(false);
  const [report, setReport] = useState<ImportReport | null>(null);
  const [checking, setChecking] = useState(false);
  const [importing, setImporting] = useState(false);
  const [chosenOption, setChosenOption] = useState(choice?.defaultOn ?? false);

  const many = lower(noun.many);
  const reviewing = stage.name === "review";
  const rows = useMemo(
    () => (stage.name === "review" ? buildRows(stage.sheet, stage.mapping, fields) : []),
    [stage, fields],
  );

  useEffect(() => {
    if (!reviewing) return;
    let current = true;
    setChecking(true);
    send(rows, { choice: chosenOption, dryRun: true, repeat: false })
      .then((checked) => {
        if (current) setReport(checked);
      })
      .catch((failure: unknown) => {
        if (current) {
          enqueueToast({
            variant: "error",
            children: failure instanceof Error ? failure.message : "The file could not be checked.",
            duration: 5000,
          });
        }
      })
      .finally(() => {
        if (current) setChecking(false);
      });
    return () => {
      current = false;
    };
  }, [reviewing, rows, chosenOption, send, enqueueToast]);

  async function pick(file: File, signal?: AbortSignal) {
    setReading(true);
    setFileError(null);
    try {
      const book = await readWorkbook(file);
      if (signal?.aborted) return;
      const first = book.sheets[0]?.table ?? [];
      const headerRow = guessHeaderRow(first);
      setStage({
        name: "map",
        fileName: file.name,
        book,
        sheetIndex: 0,
        headerRow,
        ...chosen(book, 0, headerRow, fields),
      });
    } catch (failure) {
      if (signal?.aborted) return;
      setFileError(
        failure instanceof SpreadsheetError ? failure.message : "That file could not be read.",
      );
    } finally {
      if (!signal?.aborted) setReading(false);
    }
  }

  async function runImport() {
    setImporting(true);
    try {
      // The check said whether this file was imported before, and the person went ahead having read it.
      const repeat = Boolean(report?.importedBefore);
      const result = await send(rows, { choice: chosenOption, dryRun: false, repeat });
      setStage({
        name: "done",
        created: result.created,
        skipped: result.errors.length + result.moreErrors,
        alreadyThere: result.alreadyThere ?? 0,
        made: result.classesToCreate ?? [],
      });
      onImported();
    } catch (failure) {
      enqueueToast({
        variant: "error",
        children: failure instanceof Error ? failure.message : `The ${many} could not be imported.`,
        duration: 5000,
      });
    } finally {
      setImporting(false);
    }
  }

  function setColumn(key: string, column: number | null) {
    setStage((current) =>
      current.name === "map"
        ? { ...current, mapping: { ...current.mapping, [key]: column } }
        : current,
    );
  }

  /** Another sheet or another heading row: the columns are guessed again from the new headings. */
  function choose(sheetIndex: number, headerRow: number) {
    setStage((current) =>
      current.name === "map"
        ? {
            ...current,
            sheetIndex,
            headerRow,
            ...chosen(current.book, sheetIndex, headerRow, fields),
          }
        : current,
    );
  }

  function goReview() {
    if (stage.name !== "map" || !stage.sheet) return;
    setReport(null);
    setStage({
      name: "review",
      fileName: stage.fileName,
      sheet: stage.sheet,
      mapping: stage.mapping,
      book: stage.book,
      sheetIndex: stage.sheetIndex,
      headerRow: stage.headerRow,
    });
  }

  function goMap() {
    if (stage.name !== "review") return;
    setStage({
      name: "map",
      fileName: stage.fileName,
      book: stage.book,
      sheetIndex: stage.sheetIndex,
      headerRow: stage.headerRow,
      sheet: stage.sheet,
      problem: null,
      mapping: stage.mapping,
    });
  }

  const stepIndex = stage.name === "upload" ? 0 : stage.name === "map" ? 1 : 2;
  const tooMany = stage.name === "map" && stage.sheet !== null && stage.sheet.rows.length > maxRows;

  return (
    <>
      <SidePanel.TopBar
        start={<Text weight="medium">{`Import ${many}`}</Text>}
        end={
          <LightIconButton size="sm" emphasis="subtle" aria-label="Close panel" onClick={onClose}>
            <IconX />
          </LightIconButton>
        }
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"
          }
        >
          {stage.name === "done" ? null : <StepList current={stepIndex} />}

          {stage.name === "upload" ? (
            <UploadStage
              intro={intro}
              many={many}
              reading={reading}
              maxRows={maxRows}
              fileError={fileError}
              pick={pick}
              templateFile={templateFile}
              template={template}
            />
          ) : null}

          {stage.name === "map" ? (
            <MapStage
              stage={stage}
              noun={noun}
              many={many}
              fields={fields}
              nameKeys={nameKeys}
              maxRows={maxRows}
              tooMany={tooMany}
              choose={choose}
              setColumn={setColumn}
            />
          ) : null}

          {stage.name === "review" ? (
            <ReviewStage
              stage={stage}
              noun={noun}
              report={report}
              checking={checking}
              choice={choice}
              chosenOption={chosenOption}
              setChosenOption={setChosenOption}
              facts={facts}
              templateFile={templateFile}
            />
          ) : null}

          {stage.name === "done" ? <DoneStage stage={stage} noun={noun} choice={choice} /> : null}
        </div>
      </SidePanel.Body>

      <SidePanel.Footer>
        <StageFooter
          stage={stage}
          noun={noun}
          many={many}
          tooMany={tooMany}
          nameKeys={nameKeys}
          report={report}
          checking={checking}
          importing={importing}
          goUpload={() => setStage({ name: "upload" })}
          goReview={goReview}
          goMap={goMap}
          runImport={() => void runImport()}
          onClose={onClose}
        />
      </SidePanel.Footer>
    </>
  );
}
