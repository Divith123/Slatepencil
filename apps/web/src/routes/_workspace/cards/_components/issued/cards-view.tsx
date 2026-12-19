import { Button, SegmentedControl } from "@repo/ui";

import type { CardState, CredentialDto, HolderKind } from "@/lib/domain/cards";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchCards } from "../../_lib/cards-api";
import { CardPanel } from "./card-panel";
import { CardsTable } from "./cards-table";
import { IssuePanel } from "./issue-panel";

type Panel = { kind: "issue" } | { kind: "card"; id: string } | null;

const PAGE = 100;
const PRINT_AT_ONCE = 24;
const DEFAULT_FILTERS = { q: "", state: "", holder: "" };
const STATES: readonly CardState[] = ["active", "upcoming", "expired", "revoked"];
const STATE_LABEL: Record<CardState, string> = {
  active: "In force",
  upcoming: "Starts later",
  expired: "Expired",
  revoked: "Withdrawn",
};

async function fetchCardPage(
  { q, state, holder }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<CredentialDto>> {
  const page = await fetchCards(
    {
      q,
      state: STATES.find((one) => one === state) ?? "",
      holder: holder === "student" || holder === "staff" ? (holder as HolderKind) : "",
    },
    offset,
    PAGE,
    signal,
  );
  return { items: page.cards, total: page.total };
}

/** The ID cards: who holds one and where it stands, with a way to issue, print, replace and withdraw. */
export function CardsView({
  initial,
  today,
  canEdit,
}: {
  initial: { cards: CredentialDto[]; total: number };
  today: string;
  canEdit: boolean;
}) {
  const terms = useTerms();
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    CredentialDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.cards, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchCardPage,
    failure: "The cards could not be loaded.",
  });
  const open = shown?.kind === "card" ? items.find((one) => one.id === shown.id) : undefined;
  const state = STATES.find((one) => one === list.query.state);
  const printable = items.filter((one) => one.state === "active" || one.state === "upcoming");

  function done() {
    void list.reload();
    closePanel();
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <>
            {printable.length > 0 && printable.length <= PRINT_AT_ONCE ? (
              <Button href={`/cards-print?ids=${printable.map((one) => one.id).join(",")}`}>
                {`Print these ${printable.length}`}
              </Button>
            ) : null}
            <NewRecordButton label="Issue a card" onClick={() => setPanel({ kind: "issue" })} />
          </>
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No cards yet"
            description="An ID card is a way in: it opens the doors it is given, for as long as it is good, until it is withdrawn. Set up the doors and a template, then issue the first."
            actions={[
              canEdit && { label: "Issue a card", onClick: () => setPanel({ kind: "issue" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Cards view",
        start: (
          <ViewName
            name={state === undefined ? "Cards" : STATE_LABEL[state]}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <>
            <OptionSelect
              size="sm"
              label="Where the card stands"
              value={state ?? null}
              noneLabel="All cards"
              options={STATES.map((one) => ({ value: one, label: STATE_LABEL[one] }))}
              onChange={(next) => list.setFilter("state", next ?? "")}
            />
            <SegmentedControl
              aria-label="Whose cards"
              value={list.query.holder === "" ? "all" : list.query.holder}
              onValueChange={(next) => list.setFilter("holder", next === "all" ? "" : next)}
              options={[
                { value: "all", label: "All" },
                { value: "student", label: terms.person.many },
                { value: "staff", label: "Staff" },
              ]}
            />
          </>
        ),
        end: (
          <RecordSearch
            label="Search cards"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "issue" ? "Issue a card" : "Card",
        content:
          shown?.kind === "issue" && canEdit ? (
            <IssuePanel key="issue" today={today} onDone={done} onClose={closePanel} />
          ) : shown?.kind === "card" && open ? (
            <CardPanel
              key={`${open.id}-${open.state}-${open.access.length}`}
              card={open}
              canEdit={canEdit}
              onChanged={done}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No card matches this search." />
      ) : (
        <CardsTable
          cards={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "card" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "card", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
