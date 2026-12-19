import type { CaseListDto, FlowDto } from "@/lib/domain/workflows";

import { Heading, IconFile, IconWorkflow, Text } from "@repo/ui";

import { TabbedPage } from "../../_components/tabbed-page";
import { CasesSheet } from "./cases-sheet";
import { FlowsSheet } from "./flows-sheet";

const TABS = [
  { id: "flows", label: "Flows", icon: IconWorkflow },
  { id: "requests", label: "Requests", icon: IconFile },
];

/** Settings -> Workflows: the flows an institution defines, and every request run through them. */
export function WorkflowsView({
  flows,
  cases,
  initialTab,
}: {
  flows: FlowDto[];
  cases: CaseListDto;
  initialTab?: string;
}) {
  return (
    <TabbedPage
      label="Workflows"
      tabs={TABS}
      initialTab={initialTab}
      lead={
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Heading level={1} size="lg">
            Workflows
          </Heading>
          <Text color="secondary">
            Processes that need a sign-off: who approves each step, and what happens when they take
            too long.
          </Text>
        </div>
      }
    >
      {(tab) =>
        tab === "requests" ? <CasesSheet initial={cases} /> : <FlowsSheet flows={flows} />
      }
    </TabbedPage>
  );
}
