import type { CaseDto, StartableFlowDto } from "@/lib/domain/workflows";

import { readFromApi } from "@/lib/api/read";
import type { MyTask } from "./task-format";

/** The open tasks handed to the signed-in person, as My tasks opens. */
export const loadMyTasks = () =>
  readFromApi<{ tasks: MyTask[]; today: string }>(
    "/v1/tasks",
    (payload) => ({
      tasks: (payload.tasks as MyTask[]) ?? [],
      today: typeof payload.today === "string" ? payload.today : "",
    }),
    { tasks: [], today: "" },
  );

export interface Approvals {
  /** Requests waiting on this person to decide. */
  waiting: CaseDto[];
  /** Requests this person made, the newest first. */
  mine: CaseDto[];
  /** The flows a request can be started on. */
  flows: StartableFlowDto[];
}

/** What waits for this person to approve, what they asked for, and what they can ask for. */
const casesOf = (scope: "waiting" | "mine") =>
  readFromApi<CaseDto[]>(
    `/v1/approvals?scope=${scope}`,
    (payload) => (payload.cases as CaseDto[]) ?? [],
    [],
  );

/** What waits for this person to approve, what they asked for, and what they can ask for. */
export async function loadApprovals(): Promise<Approvals> {
  const [waiting, mine, flows] = await Promise.all([
    casesOf("waiting"),
    casesOf("mine"),
    readFromApi<StartableFlowDto[]>(
      "/v1/approvals/flows",
      (payload) => (payload.flows as StartableFlowDto[]) ?? [],
      [],
    ),
  ]);
  return { waiting, mine, flows };
}
