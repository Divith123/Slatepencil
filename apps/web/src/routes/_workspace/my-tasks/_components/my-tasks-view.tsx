import { cx } from "@repo/ui/class-names";
import { useState } from "react";
import { Link } from "@/lib/nav";

import { Button, Checkbox, Section, Tag, Text, useToast } from "@repo/ui";

import { updateTask } from "@/routes/_components/records/activity/data/activity-api";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { formatDayShort } from "@/lib/time/dates";
import { useFailureToast } from "@/lib/ui/failure-toast";
import type { RequestDto } from "@/lib/domain/requests";
import { BUCKETS, groupTasks, TARGETS, type MyTask } from "../_lib/task-format";
import { ApprovalRows } from "./approval-rows";
import { RequestRows } from "./request-rows";
import type { Approvals } from "../_lib/load";
import { usePhrase } from "@/lib/institution/terms-context";

function DueTag({ task }: { task: MyTask }) {
  if (task.dueOn === null) return null;
  return (
    <Tag color={task.overdue ? "red" : "pink"} weight="medium" overflow="keep">
      {`${task.overdue ? "Overdue · " : "Due "}${formatDayShort(task.dueOn)}`}
    </Tag>
  );
}

/** One open task: a tick that finishes it, the day it is due, and the record it belongs to. */
function TaskRow({ task, onDone }: { task: MyTask; onDone: (task: MyTask) => void }) {
  const href = TARGETS[task.targetType].href(task.targetId);
  return (
    <li
      className={cx(
        "group",
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-bdr_md slatepencil-px_1 slatepencil-py_1.5 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter focusWithin:slatepencil-bg-c_background.transparent.lighter",
      )}
    >
      <div className={"slatepencil-pt_0.5"}>
        <Checkbox
          checked={false}
          disabled={!task.canEdit}
          aria-label={`${task.title}: done`}
          onCheckedChange={() => onDone(task)}
        />
      </div>
      <div
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_1"
        }
      >
        <Text weight="medium" render={<span className={"slatepencil-ov-wrap_break-word"} />}>
          {task.title}
        </Text>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
          }
        >
          <DueTag task={task} />
          <Button variant="link" render={<Link href={href} />}>
            {task.recordName === "" ? "Open record" : task.recordName}
          </Button>
        </div>
      </div>
    </li>
  );
}

/**
 * The open work of one person: the requests waiting on them, then their tasks, late work first,
 * then today, then the rest of the week.
 */
export function MyTasksView({
  initial,
  today,
  requests,
  approvals,
  currency,
}: {
  initial: MyTask[];
  today: string;
  /** Requests waiting on this person, without confidential ones; null without access to requests. */
  requests: { items: RequestDto[]; total: number } | null;
  /** Approvals waiting on this person, their own requests, and the flows they can ask on. */
  approvals: Approvals;
  currency: string;
}) {
  const { enqueueToast } = useToast();
  const [tasks, setTasks] = useState(initial);
  const fail = useFailureToast();
  const say = usePhrase();

  async function done(task: MyTask) {
    try {
      await updateTask({ segment: TARGETS[task.targetType].segment, id: task.targetId }, task.id, {
        status: "done",
      });
      setTasks((current) => current.filter((item) => item.id !== task.id));
      enqueueToast({ variant: "success", children: "Task completed", duration: 2000 });
    } catch (failure) {
      fail(failure);
    }
  }

  const waiting = requests && requests.items.length > 0 ? requests : null;

  const hasApprovals =
    approvals.waiting.length > 0 || approvals.mine.length > 0 || approvals.flows.length > 0;

  if (tasks.length === 0 && !waiting && !hasApprovals) {
    return (
      <EmptyList
        mascot="cat"
        title="No open tasks"
        description={say("Tasks given to you on {person.many}, applicants and staff show up here.")}
      />
    );
  }

  const groups = groupTasks(tasks, today);

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_6 slatepencil-px_4 slatepencil-py_5 sm:slatepencil-px_6"
      }
    >
      <ApprovalRows
        waiting={approvals.waiting}
        mine={approvals.mine}
        flows={approvals.flows}
        currency={currency}
      />
      {waiting ? <RequestRows requests={waiting.items} total={waiting.total} /> : null}
      {BUCKETS.map((bucket) =>
        groups[bucket.id].length === 0 ? null : (
          <Section.Root key={bucket.id}>
            <Section.Header
              title={bucket.title}
              adornment={<Text color="tertiary">{groups[bucket.id].length}</Text>}
            />
            <ul
              className={
                "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0"
              }
            >
              {groups[bucket.id].map((task) => (
                <TaskRow key={task.id} task={task} onDone={(item) => void done(item)} />
              ))}
            </ul>
          </Section.Root>
        ),
      )}
    </div>
  );
}
