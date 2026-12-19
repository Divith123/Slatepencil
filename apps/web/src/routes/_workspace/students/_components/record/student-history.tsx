import { Tag, Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { StudentYear } from "../../_lib/types";
import type { YearOutcome } from "@/lib/directory/students";

const OUTCOME_COLORS: Record<YearOutcome, "green" | "gray" | "pink" | "amber"> = {
  promoted: "green",
  repeated: "amber",
  graduated: "pink",
  left: "gray",
};

/** The academic years a student has been through, newest first, and how each ended. */
export function StudentHistory({ history }: { history: StudentYear[] }) {
  const terms = useTerms();
  if (history.length === 0) {
    return (
      <EmptyList
        mascot="grandpa"
        title="No years here yet"
        description={`Each year this ${lower(terms.person.one)} finishes is kept here with how it ended.`}
      />
    );
  }

  const words: Record<YearOutcome, string> = {
    promoted: "Moved up",
    repeated: "Stayed",
    graduated: "Graduated",
    left: "Left",
  };

  return (
    <ul
      className={
        "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"
      }
    >
      {history.map((entry) => (
        <li
          key={entry.yearId}
          className={
            "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3"
          }
        >
          <div className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}>
            <Text weight="medium">{entry.yearName}</Text>
            <Text color="tertiary">
              {[entry.className, entry.sectionName].filter(Boolean).join(" · ") ||
                `No ${terms.group.one.toLowerCase()}`}
              {entry.movedTo ? ` → ${entry.movedTo}` : ""}
            </Text>
          </div>
          <Tag color={OUTCOME_COLORS[entry.outcome]} weight="medium" overflow="keep">
            {words[entry.outcome]}
          </Tag>
        </li>
      ))}
    </ul>
  );
}
