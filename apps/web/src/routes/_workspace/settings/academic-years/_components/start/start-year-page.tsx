import { useEffect, useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { Button, IconSchool, IconUsers, TabList, Text, useToast } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { TypeToConfirm } from "@/routes/_components/dialogs/type-to-confirm";
import { useTabParam } from "@/routes/_components/layout/module/use-tab-param";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { usePageTitle } from "@/lib/shell/page-title";
import { useTerms } from "@/lib/institution/terms-context";
import { previewRollover, startYear } from "../../_lib/academic-api";
import { planOf, type Exceptions } from "../../_lib/plan";
import type { Destination, RolloverPreview, RolloverSetup } from "../../_lib/types";
import { PlanGroups } from "./plan-groups";
import { PlanStudents } from "./plan-students";
import { useBusy } from "@/lib/ui/busy";
import type { StudentSummary } from "@/lib/directory/students";

const TABS = ["groups", "students"] as const;

/**
 * Starting the next academic year, in one go: say where each group goes, set aside anyone who
 * stays or leaves, read what that adds up to, and confirm by typing the year's name. Nothing is
 * done until the last step, and what is done cannot be undone.
 */
export function StartYearPage({
  target,
  setup,
  first,
}: {
  target: { id: string; name: string };
  setup: RolloverSetup;
  first: { students: StudentSummary[]; total: number };
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const [moves, setMoves] = useState<Record<string, Destination>>({});
  const [exceptions, setExceptions] = useState<Exceptions>({});
  const [preview, setPreview] = useState<RolloverPreview | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [typed, setTyped] = useState("");
  const [busy, runBusy] = useBusy();
  const [tab, select] = useTabParam(TABS, "groups");
  usePageTitle(`Start ${target.name}`);

  const plan = useMemo(
    () => planOf(target.id, setup.units, moves, exceptions),
    [target.id, setup.units, moves, exceptions],
  );

  // The sums are done by the server, so what is read here is what will be done.
  useEffect(() => {
    const controller = new AbortController();
    const timer = setTimeout(() => {
      previewRollover(plan, controller.signal)
        .then((loaded) => {
          setPreview(loaded);
          setProblem(null);
        })
        .catch((failure: unknown) => {
          if (!controller.signal.aborted) {
            setProblem(
              failure instanceof Error ? failure.message : "The plan could not be checked.",
            );
          }
        });
    }, 300);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [plan]);

  const ready = preview !== null && preview.problems.length === 0 && problem === null;
  const person = lower(terms.person.many);

  async function start() {
    await runBusy(async () => {
      try {
        const done = await startYear(plan, typed.trim());
        enqueueToast({
          variant: "success",
          children: `${target.name} has started. ${done.counts.promoted ?? 0} moved up, ${done.counts.repeated ?? 0} stayed, ${(done.counts.graduated ?? 0) + (done.counts.left ?? 0)} left.`,
          duration: 4000,
        });
        router.push(`/settings/academic-years/${done.year.id}`);
        router.refresh();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <StatStrip
        stats={[
          {
            label: terms.person.many,
            value: String(preview?.totals.students ?? "–"),
            hint: `ending ${setup.current?.name ?? ""}`,
          },
          { label: "Move up", value: String(preview?.totals.promoted ?? "–") },
          { label: "Stay", value: String(preview?.totals.repeated ?? "–") },
          {
            label: "Leave",
            value: preview ? String(preview.totals.graduated + preview.totals.left) : "–",
            hint: "graduate or go",
          },
        ]}
      />
      {preview && (preview.problems.length > 0 || preview.warnings.length > 0) ? (
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-border-bottom-style_solid slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light slatepencil-px_4 slatepencil-py_2"
          }
        >
          {preview.problems.map((message) => (
            <li key={message}>
              <Text color="danger" role="alert">
                {message}
              </Text>
            </li>
          ))}
          {preview.warnings.map((message) => (
            <li key={message}>
              <Text color="tertiary">{message}</Text>
            </li>
          ))}
        </ul>
      ) : null}
      {problem ? (
        <div className={"slatepencil-px_4 slatepencil-py_2"}>
          <Text color="danger" role="alert">
            {problem}
          </Text>
        </div>
      ) : null}
      <TabList
        aria-label="Starting the year"
        value={tab}
        onValueChange={select}
        tabs={[
          { id: "groups", label: terms.group.many, icon: IconSchool },
          { id: "students", label: `Single ${person}`, icon: IconUsers },
        ]}
      />
      <div
        className={
          "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
        }
      >
        {tab === "students" ? (
          <PlanStudents
            first={first}
            exceptions={exceptions}
            onChoose={(studentId, choice) =>
              setExceptions((previous) => {
                const { [studentId]: _gone, ...rest } = previous;
                return choice === "group" ? rest : { ...rest, [studentId]: choice };
              })
            }
          />
        ) : (
          <PlanGroups
            setup={setup}
            moves={moves}
            onMove={(key, destination) =>
              setMoves((previous) => ({ ...previous, [key]: destination }))
            }
          />
        )}
      </div>
      <div
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-border-top-style_solid slatepencil-bd-t-w_default slatepencil-bd-c_border.color.light slatepencil-px_4 slatepencil-py_3"
        }
      >
        <Text color="tertiary">
          {ready ? "Nothing is done until you confirm." : "Fix what is marked above to go on."}
        </Text>
        <Button
          variant="solid"
          color="accent"
          disabled={!ready}
          onClick={() => {
            setTyped("");
            setAsking(true);
          }}
        >
          Start {target.name}
        </Button>
      </div>
      <ConfirmDialog
        open={asking}
        title={`Start ${target.name}?`}
        body={
          <TypeToConfirm
            explain={`This ends ${setup.current?.name ?? "the year"}: its ${lower(terms.exam.many)}, marks and ${lower(terms.reportCard.many)} can no longer be changed. ${preview?.totals.promoted ?? 0} ${person} move up, ${preview?.totals.repeated ?? 0} stay and ${(preview?.totals.graduated ?? 0) + (preview?.totals.left ?? 0)} leave. It cannot be undone. Type the year's name to confirm.`}
            name={target.name}
            typed={typed}
            onType={setTyped}
            label="Type the year's name to confirm"
          />
        }
        confirmLabel={`Start ${target.name}`}
        busy={busy}
        confirmDisabled={typed.trim() !== target.name}
        onCancel={() => setAsking(false)}
        onConfirm={() => void start()}
      />
    </>
  );
}
