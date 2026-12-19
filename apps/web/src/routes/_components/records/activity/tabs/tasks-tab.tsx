import { cx } from "@repo/ui/class-names";
import { useEffect, useState } from "react";

import {
  Avatar,
  Button,
  Checkbox,
  DatePicker,
  IconEdit,
  IconPlus,
  IconTrash,
  Input,
  Tag,
  Text,
  Textarea,
  useToast,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { formatDayShort } from "@/lib/time/dates";
import {
  createTask,
  deleteTask,
  fetchTasks,
  fetchTeam,
  updateTask,
  type RecordRef,
  type Task,
} from "../data/activity-api";
import { InlineForm } from "../editing/inline-form";
import { TabActions } from "../editing/tab-actions";
import { useCollection } from "../data/use-collection";
import { useSave } from "../editing/use-save";
import { useDateOrder } from "@/lib/time/date-format-context";

function TaskForm({
  initial,
  team,
  onSave,
  onCancel,
}: {
  initial?: Task;
  team: { id: string; name: string }[];
  onSave: (input: {
    title: string;
    body: string;
    dueOn: string | null;
    assigneeId: string | null;
  }) => Promise<void>;
  onCancel: () => void;
}) {
  const dateOrder = useDateOrder();
  const [title, setTitle] = useState(initial?.title ?? "");
  const [body, setBody] = useState(initial?.body ?? "");
  const [dueOn, setDueOn] = useState<string | null>(initial?.dueOn ?? null);
  const [assigneeId, setAssigneeId] = useState<string | null>(initial?.assigneeId ?? null);
  const save = useSave();

  return (
    <InlineForm
      label={initial ? "Edit task" : "New task"}
      submitLabel={initial ? "Save" : "Add task"}
      busy={save.busy}
      submitDisabled={title.trim() === ""}
      error={save.error}
      onCancel={onCancel}
      onSubmit={() => void save.run(() => onSave({ title, body, dueOn, assigneeId }))}
    >
      <Input
        size="sm"
        autoComplete="off"
        aria-label="Task title"
        placeholder="What needs doing"
        value={title}
        onValueChange={(next) => {
          setTitle(next);
          save.clear();
        }}
      />
      <Textarea
        size="sm"
        resize="auto"
        maxRows={8}
        aria-label="Task details"
        placeholder="Details (optional)"
        value={body}
        onValueChange={setBody}
      />
      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-gap_2 smDown:slatepencil-grid-tc_repeat(1,_minmax(0,_1fr))"
        }
      >
        <DatePicker
          size="sm"
          dateFormat={dateOrder}
          aria-label="Due on"
          placeholder="No due date"
          value={dueOn}
          onChange={setDueOn}
        />
        <OptionSelect
          size="sm"
          label="Given to"
          value={assigneeId}
          options={team.map((member) => ({ value: member.id, label: member.name }))}
          noneLabel="No one"
          placeholder="Give to"
          onChange={setAssigneeId}
        />
      </div>
    </InlineForm>
  );
}

function DueTag({ task }: { task: Task }) {
  if (!task.dueOn) return null;
  const color = task.status === "done" ? "gray" : task.overdue ? "red" : "pink";
  return (
    <Tag color={color} weight="medium" overflow="keep">
      {`${task.overdue ? "Overdue · " : "Due "}${formatDayShort(task.dueOn)}`}
    </Tag>
  );
}

/** Things to do about a record: open ones first, by the day they are due, with the finished ones below. */
export function TasksTab({
  record,
  canEdit,
  onChanged,
}: {
  record: RecordRef;
  canEdit: boolean;
  onChanged: () => void;
}) {
  const { enqueueToast } = useToast();
  const tasks = useCollection<Task>(() => fetchTasks(record));
  const [team, setTeam] = useState<{ id: string; name: string }[]>([]);
  const [editing, setEditing] = useState<string | "new" | null>(null);
  const fail = useFailureToast();
  const removal = useRemoval<Task>({
    remove: (task) => deleteTask(record, task.id),
    onRemoved: (task) => {
      tasks.drop(task.id);
      onChanged();
    },
  });

  useEffect(() => {
    if (!canEdit) return;
    fetchTeam()
      .then(setTeam)
      .catch(() => undefined);
  }, [canEdit]);

  async function toggle(task: Task, done: boolean) {
    try {
      // Re-reading puts the ticked task where it belongs in the order.
      await updateTask(record, task.id, { status: done ? "done" : "todo" });
      await tasks.reload();
      onChanged();
      if (done) enqueueToast({ variant: "success", children: "Task completed", duration: 2000 });
    } catch (failure) {
      fail(failure);
    }
  }

  if (tasks.status !== "ready") return <PanelPlaceholder error={tasks.error} />;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"
      }
    >
      {canEdit && editing !== "new" && tasks.items.length > 0 ? (
        <TabActions>
          <Button
            size="sm"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => setEditing("new")}
          >
            New task
          </Button>
        </TabActions>
      ) : null}
      {editing === "new" ? (
        <TaskForm
          team={team}
          onCancel={() => setEditing(null)}
          onSave={async (input) => {
            await createTask(record, input);
            setEditing(null);
            await tasks.reload();
            onChanged();
          }}
        />
      ) : null}
      {tasks.items.length === 0 && editing !== "new" ? (
        <EmptyList
          mascot="cat"
          title="No tasks yet"
          description="Things to do about this record are listed here."
          actions={[canEdit && { label: "New task", onClick: () => setEditing("new") }]}
        />
      ) : null}
      <ul
        className={
          "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0"
        }
      >
        {tasks.items.map((task) =>
          editing === task.id ? (
            <li key={task.id} className={"slatepencil-py_1"}>
              <TaskForm
                initial={task}
                team={team}
                onCancel={() => setEditing(null)}
                onSave={async (input) => {
                  await updateTask(record, task.id, input);
                  setEditing(null);
                  await tasks.reload();
                  onChanged();
                }}
              />
            </li>
          ) : (
            <li
              key={task.id}
              className={cx(
                "group",
                "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-bdr_md slatepencil-px_1 slatepencil-py_1.5 focusWithin:slatepencil-bg-c_background.transparent.lighter [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter",
              )}
            >
              <div className={"slatepencil-pt_0.5"}>
                <Checkbox
                  checked={task.status === "done"}
                  disabled={!canEdit}
                  aria-label={`${task.title}: done`}
                  onCheckedChange={(next) => void toggle(task, next)}
                />
              </div>
              <div
                className={
                  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_1"
                }
              >
                <Text
                  weight="medium"
                  color={task.status === "done" ? "tertiary" : "primary"}
                  render={<span className={"slatepencil-ov-wrap_break-word"} />}
                >
                  {task.title}
                </Text>
                {task.body ? (
                  <Text
                    color="tertiary"
                    render={
                      <span
                        className={
                          "slatepencil-ov-wrap_break-word slatepencil-white-space_pre-wrap"
                        }
                      />
                    }
                  >
                    {task.body}
                  </Text>
                ) : null}
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                  }
                >
                  <DueTag task={task} />
                  {task.assigneeName ? (
                    <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
                      <Avatar
                        colorSeed={task.assigneeId ?? task.assigneeName}
                        name={task.assigneeName}
                        shape="circle"
                        size="xs"
                      />
                      <Text color="tertiary">{task.assigneeName}</Text>
                    </span>
                  ) : null}
                </div>
              </div>
              {canEdit && task.canManage ? (
                <RowActionsMenu
                  label={`Options for task ${task.title}`}
                  actions={[
                    {
                      id: "edit",
                      label: "Edit",
                      icon: <IconEdit size="var(--t-icon-size-md)" />,
                      onSelect: () => setEditing(task.id),
                    },
                    {
                      id: "delete",
                      label: "Delete",
                      danger: true,
                      icon: <IconTrash size="var(--t-icon-size-md)" />,
                      onSelect: () => removal.ask(task),
                    },
                  ]}
                />
              ) : null}
            </li>
          ),
        )}
      </ul>
      <ConfirmDialog
        {...removal.dialog(
          "Delete this task?",
          (task) => `“${task.title}” will be deleted for good.`,
          "Delete",
        )}
      />
    </div>
  );
}
