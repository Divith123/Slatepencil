import type { PaperDrawSummaryDto } from "@/lib/domain/questions";
import { Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";
import { plural } from "@/lib/format/plural";
import { LinkList } from "@/routes/_components/lists/states/link-list";

/** The papers drawn from one blueprint, newest first. */
export function PapersSheet({
  papers,
  total,
}: {
  papers: readonly PaperDrawSummaryDto[];
  total: number;
}) {
  return (
    <LinkList
      empty="No paper has been drawn from this blueprint yet. Once it is approved, draw one from the button on the left."
      items={papers.map((paper) => ({
        key: paper.id,
        href: `/questions/papers/${paper.id}`,
        title: paper.name,
        detail: `${plural(paper.questionCount, "question")}, ${plural(paper.totalMarks, "mark")}, ${relativeTime(paper.createdAt)} by ${paper.createdByName}${paper.exam ? `, for ${paper.exam.examName} (${paper.exam.className})` : ""}`,
      }))}
      footer={
        total > papers.length ? (
          <Text color="tertiary">
            {`Showing the newest ${papers.length} of ${total}. The rest are on the Papers tab.`}
          </Text>
        ) : undefined
      }
    />
  );
}
