import { useEffect, useState } from "react";
import type {
  CalendarEntryDto,
  CalendarItemDto,
  CalendarLayer,
  CalendarRangeDto,
} from "@/lib/domain/calendar";
import {
  Button,
  IconCalendarDay,
  IconChevronLeft,
  IconChevronRight,
  Heading,
  IconFilter,
  IconLayoutGrid,
  IconLayoutList,
  LightButton,
  LightIconButton,
  SegmentedControl,
  Text,
  ViewBar,
  ViewBarPicker,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { RecordSidePanel } from "@/routes/_components/records/layout/record-side-panel";
import { usePanelOpening, useRecordPanel } from "@/lib/lists/record-list";
import { PageActions } from "@/lib/shell/page-actions";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useBusy } from "@/lib/ui/busy";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { fetchEntry, fetchRange, removeEntry } from "../_lib/calendar-api";
import { addMonths, monthGrid, monthTitle, startOfMonth } from "../_lib/dates";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { layerLabel } from "../_lib/presentation";
import { AgendaList } from "./agenda-list";
import { EntryPanel } from "./entry-panel";
import { DayPanel, ItemPanel } from "./item-panel";
import { MonthGrid } from "./month-grid";

type Mode = "month" | "agenda";

type Panel =
  | { kind: "day"; day: string }
  | { kind: "item"; item: CalendarItemDto }
  | { kind: "new"; day: string }
  | { kind: "edit"; entry: CalendarEntryDto };

const MODES = [
  {
    value: "month" as const,
    label: "Month",
    startIcon: <IconLayoutGrid size="var(--t-icon-size-md)" />,
  },
  {
    value: "agenda" as const,
    label: "Agenda",
    startIcon: <IconLayoutList size="var(--t-icon-size-md)" />,
  },
];

const entryIdOf = (item: CalendarItemDto) => item.key.slice("school:".length);

/**
 * The calendar: a month (or the same weeks as an agenda) of everything with a date, from the
 * school's own entries and from the records that own the rest. Moving between months reads the
 * new range and keeps the address, so a month can be bookmarked and shared.
 */
export function CalendarView({
  initial,
  anchor: initialAnchor,
  today,
}: {
  initial: CalendarRangeDto | null;
  anchor: string;
  today: string;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [anchor, setAnchor] = useState(startOfMonth(initialAnchor));
  const [range, setRange] = useState<CalendarRangeDto | null>(initial);
  const [loading, setLoading] = useState(false);
  const [mode, setMode] = useState<Mode>("month");
  const [hidden, setHidden] = useState<readonly CalendarLayer[]>([]);
  const [focusDay, setFocusDay] = useState(
    initialAnchor.startsWith(today.slice(0, 7)) ? today : startOfMonth(initialAnchor),
  );
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>();
  const opening = usePanelOpening(panel !== null);
  const [asked, setAsked] = useState<CalendarItemDto | null>(null);
  const [removing, runRemoving] = useBusy();

  const grid = monthGrid(anchor);
  const month = anchor.slice(0, 7);

  // Reads a range only when the data shown is not already for it, so opening the page uses the
  // server's reading and nothing is fetched twice.
  const stale = range === null || range.from !== grid.from || range.to !== grid.to;
  useEffect(() => {
    if (!stale) return;
    const controller = new AbortController();
    setLoading(true);
    fetchRange(grid.from, grid.to, controller.signal)
      .then(setRange)
      .catch((failure: unknown) => {
        if (!controller.signal.aborted) fail(failure);
      })
      .finally(() => {
        if (!controller.signal.aborted) setLoading(false);
      });
    return () => controller.abort();
  }, [stale, grid.from, grid.to, fail]);

  function goTo(next: string) {
    const target = startOfMonth(next);
    setAnchor(target);
    if (!focusDay.startsWith(target.slice(0, 7))) setFocusDay(target);
    replaceSearchParams({ month: target.slice(0, 7) });
  }

  function reload() {
    fetchRange(grid.from, grid.to).then(setRange).catch(fail);
  }

  function focusOn(day: string) {
    setFocusDay(day);
    if (!grid.days.includes(day) || !day.startsWith(month)) goTo(day);
  }

  async function openItem(item: CalendarItemDto) {
    if (item.layer === "school" && item.canEdit) {
      try {
        setPanel({ kind: "edit", entry: await fetchEntry(entryIdOf(item)) });
      } catch (failure) {
        fail(failure);
      }
      return;
    }
    setPanel({ kind: "item", item });
  }

  async function confirmRemove() {
    if (!asked) return;
    await runRemoving(async () => {
      try {
        await removeEntry(entryIdOf(asked));
        setAsked(null);
        closePanel();
        reload();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const canEdit = range?.canEdit ?? false;
  const layers = range?.layers ?? [];
  const items = (range?.items ?? []).filter((item) => !hidden.includes(item.layer));
  const visible = layers.filter((layer) => !hidden.includes(layer));

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      {canEdit ? (
        <PageActions>
          <NewRecordButton
            label="New entry"
            onClick={() => setPanel({ kind: "new", day: focusDay })}
          />
        </PageActions>
      ) : null}

      <ViewBar
        aria-label="Calendar view"
        start={
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
            <LightIconButton
              size="md"
              aria-label="Previous month"
              onClick={() => goTo(addMonths(anchor, -1))}
            >
              <IconChevronLeft />
            </LightIconButton>
            <LightIconButton
              size="md"
              aria-label="Next month"
              onClick={() => goTo(addMonths(anchor, 1))}
            >
              <IconChevronRight />
            </LightIconButton>
            <Heading level={2} size="sm" aria-live="polite">
              {monthTitle(anchor)}
            </Heading>
            {month !== today.slice(0, 7) ? (
              <LightButton
                startIcon={<IconCalendarDay size="var(--t-icon-size-md)" />}
                onClick={() => {
                  setFocusDay(today);
                  goTo(today);
                }}
              >
                Today
              </LightButton>
            ) : null}
            <output aria-live="polite">
              {loading ? (
                <Text color="tertiary" size="sm" render={<span />}>
                  Loading…
                </Text>
              ) : null}
            </output>
          </div>
        }
        end={
          <>
            {layers.length > 1 ? (
              <ViewBarPicker
                multiple
                label="Show"
                title="Show on the calendar"
                icon={<IconFilter size="var(--t-icon-size-md)" />}
                options={layers.map((layer) => ({ id: layer, label: layerLabel(layer, terms) }))}
                value={visible}
                active={hidden.length > 0}
                onValueChange={(next) => setHidden(layers.filter((layer) => !next.includes(layer)))}
              />
            ) : null}
            <SegmentedControl
              aria-label="Layout"
              itemWidth="content"
              value={mode}
              options={MODES}
              onValueChange={setMode}
            />
          </>
        }
      />

      <div
        className={
          "slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto slatepencil-p_4 mdDown:slatepencil-p_2"
        }
      >
        {range === null ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_3 slatepencil-py_10"
            }
          >
            <Text color="tertiary">The calendar could not be loaded.</Text>
            <Button onClick={reload}>Try again</Button>
          </div>
        ) : mode === "month" ? (
          <MonthGrid
            days={grid.days}
            month={month}
            today={today}
            focusDay={focusDay}
            items={items}
            onFocusDay={focusOn}
            onOpenDay={(day) => {
              setFocusDay(day);
              setPanel({ kind: "day", day });
            }}
          />
        ) : (
          <AgendaList
            days={grid.days.filter((day) => day.startsWith(month))}
            today={today}
            items={items}
            onOpenItem={(item) => void openItem(item)}
          />
        )}
      </div>

      <RecordSidePanel open={panel !== null} label="Calendar">
        <div key={opening} className={"slatepencil-d_contents"}>
          {shown?.kind === "day" ? (
            <DayPanel
              day={shown.day}
              today={today}
              items={items}
              canAdd={canEdit}
              onOpenItem={(item) => void openItem(item)}
              onAdd={() => setPanel({ kind: "new", day: shown.day })}
              onClose={closePanel}
            />
          ) : shown?.kind === "item" ? (
            <ItemPanel item={shown.item} onClose={closePanel} />
          ) : shown?.kind === "new" ? (
            <EntryPanel day={shown.day} onSaved={reload} onClose={closePanel} />
          ) : shown?.kind === "edit" ? (
            <EntryPanel
              entry={shown.entry}
              day={shown.entry.startDate}
              onSaved={reload}
              onRemove={() => {
                const item = range?.items.find(
                  (candidate) => candidate.key === `school:${shown.entry.id}`,
                );
                if (item) setAsked(item);
              }}
              onClose={closePanel}
            />
          ) : null}
        </div>
      </RecordSidePanel>

      <ConfirmDialog
        open={asked !== null}
        title="Remove from calendar"
        body={
          asked
            ? `"${asked.title}" will be taken off the ${lower(terms.institution.one)} calendar.`
            : ""
        }
        confirmLabel="Remove"
        tone="danger"
        busy={removing}
        onCancel={() => setAsked(null)}
        onConfirm={() => void confirmRemove()}
      />
    </div>
  );
}
