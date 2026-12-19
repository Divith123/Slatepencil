import { IconFilter, IconUser } from "@repo/ui";

import {
  ChoiceChip,
  ChoiceFilter,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { CONVERSATION_STATUS } from "../_lib/format";
import type { useConversationList } from "../_lib/use-conversation-list";

type List = ReturnType<typeof useConversationList>;

const SCOPES = [
  { id: "", label: "Everything I can see" },
  { id: "mine", label: "Held by me" },
  { id: "unassigned", label: "Waiting for someone" },
];
const STATES = [
  { id: "", label: "Open and closed" },
  ...(["open", "closed"] as const).map((id) => ({ id, label: CONVERSATION_STATUS[id].label })),
];
const UNREAD = [
  { id: "", label: "Read and unread" },
  { id: "1", label: "Unread" },
];
const ICON = "var(--t-icon-size-md)";

/** The controls in the view bar over the inbox: search, then who holds them, their state, and unread. */
export function ConversationFilters({ list }: { list: List }) {
  const terms = useTerms();
  const { scope, status, unread } = list.filters;
  return (
    <>
      <RecordSearch
        label={`Search by topic or ${lower(terms.person.one)}`}
        value={list.searchText}
        onChange={list.setSearchText}
      />
      <ChoiceFilter
        name="Held by"
        icon={<IconUser size={ICON} />}
        options={SCOPES}
        value={scope}
        onChange={(next) => list.setFilter("scope", next)}
      />
      <ChoiceFilter
        name="State"
        icon={<IconFilter size={ICON} />}
        options={STATES}
        value={status}
        onChange={(next) => list.setFilter("status", next)}
      />
      <ChoiceFilter
        name="Unread"
        icon={<IconFilter size={ICON} />}
        options={UNREAD}
        value={unread}
        onChange={(next) => list.setFilter("unread", next)}
      />
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function ConversationFilterChips({ list }: { list: List }) {
  const { scope, status, unread } = list.filters;
  return (
    <>
      <ChoiceChip
        name="Held by"
        options={SCOPES}
        value={scope}
        onClear={() => list.setFilter("scope", "")}
      />
      <ChoiceChip
        name="State"
        options={STATES}
        value={status}
        onClear={() => list.setFilter("status", "")}
      />
      <ChoiceChip
        name="Unread"
        options={UNREAD}
        value={unread}
        onClear={() => list.setFilter("unread", "")}
      />
    </>
  );
}
