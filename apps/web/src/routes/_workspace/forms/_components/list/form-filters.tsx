import { FORM_KINDS } from "@/lib/domain/forms";
import { IconCheckbox, IconFilter } from "@repo/ui";

import {
  ChoiceChip,
  ChoiceFilter,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { FORM_STATUS } from "../../_lib/format";
import type { useFormList } from "../../_lib/use-form-list";

type List = ReturnType<typeof useFormList>;

const STATES = [
  { id: "", label: "Every state" },
  ...(["draft", "open", "closed"] as const).map((id) => ({ id, label: FORM_STATUS[id].label })),
];
const KINDS = [
  { id: "", label: "Every kind" },
  ...FORM_KINDS.map((one) => ({ id: one.id as string, label: one.label })),
];
const ICON = "var(--t-icon-size-md)";

/** The controls in the view bar over the forms: search, then the state and the kind. */
export function FormFilters({ list }: { list: List }) {
  return (
    <>
      <RecordSearch label="Search forms" value={list.searchText} onChange={list.setSearchText} />
      <ChoiceFilter
        name="State"
        icon={<IconFilter size={ICON} />}
        options={STATES}
        value={list.filters.status}
        onChange={(next) => list.setFilter("status", next)}
      />
      <ChoiceFilter
        name="Kind"
        icon={<IconCheckbox size={ICON} />}
        options={KINDS}
        value={list.filters.kind}
        onChange={(next) => list.setFilter("kind", next)}
      />
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function FormFilterChips({ list }: { list: List }) {
  return (
    <>
      <ChoiceChip
        name="State"
        options={STATES}
        value={list.filters.status}
        onClear={() => list.setFilter("status", "")}
      />
      <ChoiceChip
        name="Kind"
        options={KINDS}
        value={list.filters.kind}
        onClear={() => list.setFilter("kind", "")}
      />
    </>
  );
}
