import { Link } from "@/lib/nav";

import { Button, Heading, ListItem, Text } from "@repo/ui";

import { needsMeToday, TARGETS, type MyTask } from "../../my-tasks/_lib/task-format";

const SHOWN = 3;

/**
 * The first thing on the phone's home (spec 4.1, 11.1 Today): the work that needs this person now,
 * late first, each opening the record it is about. It is the person's own tasks and nothing else, so
 * it shows no more than My tasks does, and a person with nothing due is told so.
 */
export function MobileToday({ tasks, today }: { tasks: readonly MyTask[]; today: string }) {
  const { shown, more } = needsMeToday(tasks, today, SHOWN);

  return (
    <section aria-labelledby="mobile-today" className={"slatepencil-d_grid slatepencil-gap_2"}>
      <Heading level={2} size="md" id="mobile-today">
        Today
      </Heading>
      {shown.length === 0 ? (
        <Text color="secondary">Nothing is late or due today.</Text>
      ) : (
        <ul className={"slatepencil-d_grid slatepencil-gap_2"}>
          {shown.map((task) => (
            <li key={task.id}>
              <ListItem
                render={<Link href={TARGETS[task.targetType].href(task.targetId)} />}
                description={`${task.recordName}${task.overdue ? " · Overdue" : " · Due today"}`}
                descriptionPlacement="end"
              >
                {task.title}
              </ListItem>
            </li>
          ))}
        </ul>
      )}
      <Button variant="link" render={<Link href="/my-tasks" />}>
        {more > 0 ? `${more} more in My tasks` : "Open My tasks"}
      </Button>
    </section>
  );
}
