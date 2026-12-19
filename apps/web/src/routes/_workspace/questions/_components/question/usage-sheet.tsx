import type { QuestionDetailDto } from "@/lib/domain/questions";

import { relativeTime } from "@/lib/time/dates";
import { LinkList } from "@/routes/_components/lists/states/link-list";

/** The papers that drew a version of this question, newest first, each as the version it drew. */
export function UsageSheet({ question }: { question: QuestionDetailDto }) {
  return (
    <LinkList
      empty="No paper has drawn this question yet. Once it is approved, a blueprint that matches it can."
      items={question.usedIn.map((use) => ({
        key: use.drawId,
        href: `/questions/papers/${use.drawId}`,
        title: use.drawName,
        detail: `Version ${use.version}, from ${use.blueprintName}, ${relativeTime(use.at)}`,
      }))}
    />
  );
}
