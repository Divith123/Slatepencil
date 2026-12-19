import { Heading, OverflowingTextWithTooltip, Select, Text } from "@repo/ui";

import { counted, lower, type Noun } from "@/lib/institution/terms";
import { hasColumn, type Sheet } from "./sheets/mapping";
import { guessHeaderRow } from "./sheets/spreadsheet";
import { SKIP, headingRows, sampleOf, type ImportField, type Stage } from "./import-panel-types";

export function MapStage({
  stage,
  noun,
  many,
  fields,
  nameKeys,
  maxRows,
  tooMany,
  choose,
  setColumn,
}: {
  stage: Extract<Stage, { name: "map" }>;
  noun: Noun;
  many: string;
  fields: readonly ImportField[];
  nameKeys: readonly string[];
  maxRows: number;
  tooMany: boolean;
  choose: (sheetIndex: number, headerRow: number) => void;
  setColumn: (key: string, column: number | null) => void;
}) {
  return (
    <>
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
        <Heading level={3} size="md">
          Match the columns
        </Heading>
        <Text color="tertiary">
          {stage.fileName}
          {stage.sheet ? ` · ${counted(stage.sheet.rows.length, noun)}` : ""}. Choose the column for
          each detail; leave out what the file does not have.
        </Text>
      </div>
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        {stage.book.sheets.length > 1 ? (
          <div
            className={
              "slatepencil-d_grid slatepencil-grid-tc_120px_1fr slatepencil-ai_center slatepencil-gap_2"
            }
          >
            <Text color="secondary">Sheet</Text>
            <Select.Root
              value={String(stage.sheetIndex)}
              items={stage.book.sheets.map((item, index) => ({
                value: String(index),
                label: item.name,
              }))}
              onValueChange={(next) => {
                const index = Number(next);
                choose(index, guessHeaderRow(stage.book.sheets[index]?.table ?? []));
              }}
            >
              <Select.Trigger size="sm" aria-label="Sheet">
                <Select.Value />
              </Select.Trigger>
              <Select.Popup>
                {stage.book.sheets.map((item, index) => (
                  <Select.Item key={`${item.name}-${index}`} value={String(index)}>
                    {item.name}
                  </Select.Item>
                ))}
              </Select.Popup>
            </Select.Root>
          </div>
        ) : null}
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_120px_1fr slatepencil-ai_center slatepencil-gap_2"
          }
        >
          <Text color="secondary">Headings are in</Text>
          <Select.Root
            value={String(stage.headerRow)}
            items={headingRows(stage).map((row) => ({
              value: String(row.at),
              label: row.label,
            }))}
            onValueChange={(next) => choose(stage.sheetIndex, Number(next))}
          >
            <Select.Trigger size="sm" aria-label="Row with the headings">
              <Select.Value />
            </Select.Trigger>
            <Select.Popup>
              {headingRows(stage).map((row) => (
                <Select.Item key={row.at} value={String(row.at)}>
                  {row.label}
                </Select.Item>
              ))}
            </Select.Popup>
          </Select.Root>
        </div>
      </div>
      {stage.problem ? (
        <Text color="danger" role="alert">
          {stage.problem}
        </Text>
      ) : null}
      {tooMany && stage.sheet ? (
        <Text color="danger" role="alert">
          {`That sheet has ${stage.sheet.rows.length.toLocaleString("en-US")} ${many}. Import up to ${maxRows.toLocaleString("en-US")} at a time.`}
        </Text>
      ) : null}
      {stage.sheet ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          {fields.map((field) => {
            const sheet = stage.sheet as Sheet;
            const column = stage.mapping[field.key] ?? null;
            const items = [
              { value: SKIP, label: "Leave out" },
              ...sheet.headers.map((header, index) => ({
                value: String(index),
                label: header || `Column ${index + 1}`,
              })),
            ];
            const sample = sampleOf(sheet, column);
            return (
              <div
                key={field.key}
                className={
                  "slatepencil-d_grid slatepencil-grid-tc_120px_1fr slatepencil-ai_flex-start slatepencil-gap_2"
                }
              >
                <Text color="secondary" className={"slatepencil-pt_1"}>
                  {field.label}
                </Text>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
                  }
                >
                  <Select.Root
                    value={column === null ? SKIP : String(column)}
                    items={items}
                    onValueChange={(next) =>
                      setColumn(field.key, next === SKIP ? null : Number(next))
                    }
                  >
                    <Select.Trigger size="sm" aria-label={field.label}>
                      <Select.Value />
                    </Select.Trigger>
                    <Select.Popup>
                      {items.map((option) => (
                        <Select.Item key={option.value} value={option.value}>
                          {option.label}
                        </Select.Item>
                      ))}
                    </Select.Popup>
                  </Select.Root>
                  {sample ? (
                    <Text color="tertiary" render={<div className={"slatepencil-min-w_0px"} />}>
                      <OverflowingTextWithTooltip text={`e.g. ${sample}`} />
                    </Text>
                  ) : null}
                </div>
              </div>
            );
          })}
        </div>
      ) : null}
      {stage.sheet && !hasColumn(stage.mapping, nameKeys) ? (
        <Text color="danger" role="alert">
          {`Choose the column that holds the ${lower(noun.one)}'s name.`}
        </Text>
      ) : null}
    </>
  );
}
