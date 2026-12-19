import type { ExportDatasetId, ExportLogEntry, RestoreCheckEntry } from "@/lib/domain/data-records";
import {
  Button,
  Card,
  IconDownload,
  IconFileCheck,
  Menu,
  Tag,
  Text,
  TintedIconTile,
} from "@repo/ui";

import { formatDay } from "@/lib/time/dates";
import { LIST_LOOKS, restoreVerdict } from "../_lib/lists";

/** How many of a failed check's problems the row shows. The rest are in the next check. */
const FINDINGS_SHOWN = 3;

/** The last restore check of a list: whether it passed, what stood in the way, and when. */
function RestoreLine({ check }: { check: RestoreCheckEntry }) {
  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-pt_1"}
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <Tag color={check.passed ? "green" : "orange"} weight="medium" overflow="keep">
          {check.passed ? "Restore check passed" : "Restore check failed"}
        </Tag>
        <Text color="secondary" size="sm" render={<span />}>
          {restoreVerdict(check)}
        </Text>
      </div>
      {check.findings.length > 0 ? (
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-p_0"
          }
          aria-label="What would not restore"
        >
          {check.findings.slice(0, FINDINGS_SHOWN).map((finding) => (
            <li key={`${finding.line}-${finding.message}`}>
              <Text color="tertiary" size="sm">{`Line ${finding.line}: ${finding.message}`}</Text>
            </li>
          ))}
        </ul>
      ) : null}
      <Text color="tertiary" size="sm" render={<span />}>
        {`Checked ${formatDay(check.on)} at ${check.time} by ${check.byName}`}
      </Text>
    </div>
  );
}

/**
 * One list: what it is and holds, how many rows, when it was last taken and last proved to restore,
 * the two file types, and the restore check.
 */
export function DownloadRow({
  dataset,
  name,
  summary,
  rows,
  last,
  check,
  divider,
  loading,
  checking,
  disabled,
  onDownload,
  onCheck,
}: {
  dataset: ExportDatasetId;
  name: string;
  summary: string;
  rows: number;
  last: ExportLogEntry | undefined;
  check: RestoreCheckEntry | undefined;
  divider: boolean;
  loading: boolean;
  checking: boolean;
  disabled: boolean;
  onDownload: (format: "xlsx" | "csv") => void;
  onCheck: () => void;
}) {
  const { icon: Icon, color } = LIST_LOOKS[dataset];
  return (
    <Card.Content divider={divider ? "line" : "none"}>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 sm:slatepencil-flex-d_row sm:slatepencil-ai_flex-start"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-ai_flex-start slatepencil-gap_3"
          }
        >
          <TintedIconTile
            color={color}
            icon={<Icon size="var(--t-icon-size-md)" />}
            className={"slatepencil-w_32px slatepencil-h_32px slatepencil-flex-sh_0"}
          />
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
            }
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
              }
            >
              <Text weight="medium" color="primary" render={<span />}>
                {name}
              </Text>
              <Tag color="gray">
                {rows === 0
                  ? "No rows yet"
                  : `${rows.toLocaleString("en-US")} ${rows === 1 ? "row" : "rows"}`}
              </Tag>
            </div>
            <Text color="tertiary" render={<span />}>
              {summary}
            </Text>
            {last ? (
              <Text color="tertiary" size="sm" render={<span />}>
                {`Last downloaded ${formatDay(last.on)} at ${last.time} by ${last.byName}`}
              </Text>
            ) : null}
            {check ? <RestoreLine check={check} /> : null}
          </div>
        </div>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2 slatepencil-ps_calc({spacing.8}_+_{spacing.3}) sm:slatepencil-ps_0"
          }
        >
          <Button
            size="sm"
            variant="ghost"
            loading={checking}
            disabled={disabled || rows === 0}
            startIcon={<IconFileCheck size="var(--t-icon-size-md)" />}
            aria-label={`Check that ${name.toLowerCase()} would restore`}
            onClick={onCheck}
          >
            Check restore
          </Button>
          <Menu.Root>
            <Menu.Trigger
              render={
                <Button
                  size="sm"
                  loading={loading}
                  disabled={disabled || rows === 0}
                  startIcon={<IconDownload size="var(--t-icon-size-md)" />}
                  aria-label={`Download ${name.toLowerCase()}`}
                >
                  Download
                </Button>
              }
            />
            <Menu.Popup align="end">
              <Menu.Item onClick={() => onDownload("xlsx")}>Excel workbook (.xlsx)</Menu.Item>
              <Menu.Item onClick={() => onDownload("csv")}>CSV file</Menu.Item>
            </Menu.Popup>
          </Menu.Root>
        </div>
      </div>
    </Card.Content>
  );
}
