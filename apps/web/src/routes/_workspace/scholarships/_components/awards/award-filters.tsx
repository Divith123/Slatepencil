import type { SchemeDto } from "@/lib/domain/scholarships";
import { IconFilter, IconGift } from "@repo/ui";

import {
  ChoiceChip,
  ChoiceFilter,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { AWARD_STATUS } from "../../_lib/format";
import type { useAwardList } from "../../_lib/use-award-list";

type List = ReturnType<typeof useAwardList>;

const STATES = [
  { id: "", label: "Every state" },
  ...(["pending", "approved", "rejected", "revoked"] as const).map((id) => ({
    id,
    label: AWARD_STATUS[id].label,
  })),
];

const ICON = "var(--t-icon-size-md)";

const schemeChoices = (schemes: readonly SchemeDto[]) => [
  { id: "", label: "Every scholarship" },
  ...schemes.map((one) => ({ id: one.id, label: one.name })),
];

/** The controls in the view bar over the applications: search, then the state and the scholarship. */
export function AwardFilters({ list, schemes }: { list: List; schemes: readonly SchemeDto[] }) {
  const terms = useTerms();
  return (
    <>
      <RecordSearch
        label={`Search by ${lower(terms.person.one)} or ${lower(terms.idNumber)}`}
        value={list.searchText}
        onChange={list.setSearchText}
      />
      <ChoiceFilter
        name="State"
        icon={<IconFilter size={ICON} />}
        options={STATES}
        value={list.filters.status}
        onChange={(next) => list.setFilter("status", next)}
      />
      {schemes.length > 1 ? (
        <ChoiceFilter
          name="Scholarship"
          icon={<IconGift size={ICON} />}
          options={schemeChoices(schemes)}
          value={list.filters.schemeId}
          onChange={(next) => list.setFilter("schemeId", next)}
        />
      ) : null}
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function AwardFilterChips({ list, schemes }: { list: List; schemes: readonly SchemeDto[] }) {
  return (
    <>
      <ChoiceChip
        name="State"
        options={STATES}
        value={list.filters.status}
        onClear={() => list.setFilter("status", "")}
      />
      <ChoiceChip
        name="Scholarship"
        options={schemeChoices(schemes)}
        value={list.filters.schemeId}
        onClear={() => list.setFilter("schemeId", "")}
      />
    </>
  );
}
