import { cx } from "@repo/ui/class-names";
import {
  Button,
  Card,
  Heading,
  IconArrowRight,
  IconCheck,
  Mascot,
  ProgressBar,
  Text,
} from "@repo/ui";

import { lower, withArticle, type Terms } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { formatDayShort } from "@/lib/time/dates";

import type { DashboardData } from "../_lib/load";
import { AdmissionsWidget } from "./widgets/admissions-widget";
import { AttendanceWidget } from "./widgets/attendance-widget";
import { FeesWidget } from "./widgets/fees-widget";

interface SetupStep {
  id: string;
  label: string;
  /** Shown under the label while this is the step to do next. */
  detail?: string;
  /** Where the step is done; steps without a screen yet cannot be started. */
  href?: string;
  done: boolean;
}

/**
 * Onboarding creates the institution, its campus details and its preferences,
 * so those three are complete by the time anyone reaches the dashboard.
 */
function setupSteps(progress: SetupProgress, terms: Terms): SetupStep[] {
  return [
    { id: "institution", label: "Institution profile", done: true },
    { id: "campus", label: "Campus details", done: true },
    { id: "preferences", label: "Basic preferences", done: true },
    {
      id: "classes",
      label: `${terms.group.many} & ${lower(terms.section.many)}`,
      detail: `Add your ${lower(terms.group.many)} and name ${withArticle(terms.lead.one)} for each ${lower(terms.section.one)}`,
      href: "/classes",
      done: progress.hasClasses,
    },
    {
      id: "students",
      label: terms.person.many,
      detail: "Bring them in from a spreadsheet, or add them one by one",
      href: "/students",
      done: progress.hasStudents,
    },
    ...(progress.hasFees === null
      ? []
      : [
          {
            id: "fees",
            label: "Fees",
            detail: `Set what each ${lower(terms.group.one)} pays, then charge the ${lower(terms.person.many)}`,
            href: "/fees/structure",
            done: progress.hasFees,
          },
        ]),
    {
      id: "team",
      label: "Add your staff",
      detail: `Add ${lower(terms.staff.many)} and everyone else who works here, and email them an invitation to sign in`,
      href: "/staff",
      done: progress.hasTeam,
    },
  ];
}

function getGreeting(hour: number): string {
  if (hour < 12) return "Good morning";
  if (hour < 18) return "Good afternoon";
  return "Good evening";
}

const MARKER_CLASS =
  "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_center slatepencil-bdr_rounded slatepencil-corner-shape_round";

export interface SetupProgress {
  hasClasses: boolean;
  hasStudents: boolean;
  /** Whether any fee has been charged; `null` when the viewer may not see fees, so there is no step for them. */
  hasFees: boolean | null;
  hasTeam: boolean;
}

export function HomeView({
  userName,
  workspaceName,
  now,
  progress,
  dashboard,
}: {
  userName?: string;
  workspaceName: string;
  /** The institution's date and hour, read on the server so server and browser draw the same. */
  now: { today: string; hour: number };
  progress: SetupProgress;
  dashboard: DashboardData;
}) {
  const firstName = userName?.trim().split(/\s+/)[0];
  const terms = useTerms();
  const steps = setupSteps(progress, terms);
  const doneCount = steps.filter((step) => step.done).length;
  const currentId = steps.find((step) => !step.done && step.href)?.id;
  const setupDone = doneCount === steps.length;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_6 slatepencil-p_6 lg:slatepencil-p_8"
      }
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
        <Heading level={1} size="lg">
          {firstName ? `${getGreeting(now.hour)}, ${firstName}` : getGreeting(now.hour)}
        </Heading>
        <Text color="tertiary">
          {workspaceName} · {formatDayShort(now.today)}
        </Text>
      </div>

      {setupDone ? null : (
        <Card.Root width="full">
          <Card.Content>
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
              <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-ai_baseline slatepencil-jc_space-between slatepencil-gap_4"
                  }
                >
                  <Heading level={2}>Continue setting up {workspaceName}</Heading>
                  <Text render={<span />} size="sm" weight="medium" color="tertiary">
                    {Math.round((doneCount / steps.length) * 100)}%
                  </Text>
                </div>
                <Text color="secondary">
                  {doneCount} of {steps.length} essentials complete
                </Text>
                <ProgressBar
                  value={(doneCount / steps.length) * 100}
                  size="sm"
                  shape="rounded"
                  barColor="var(--t-accent-accent9)"
                  backgroundColor="var(--t-background-tertiary)"
                  ariaLabel="Setup progress"
                />
              </div>

              <ol
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.medium slatepencil-bg-c_background.primary betweenChildren:slatepencil-border-bottom-style_solid betweenChildren:slatepencil-border-top-style_solid betweenChildren:slatepencil-bd-t-w_0px betweenChildren:slatepencil-bd-b-w_default betweenChildren:slatepencil-bd-c_border.color.medium"
                }
              >
                {steps.map((step, index) => {
                  const current = step.id === currentId;
                  return (
                    <li
                      key={step.id}
                      className={cx(
                        "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-px_3 slatepencil-py_3",
                        current ? "slatepencil-bg-c_background.tertiary" : "",
                      )}
                    >
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_3"
                        }
                      >
                        {step.done ? (
                          <Text
                            render={<span />}
                            color="success"
                            className={cx(
                              "slatepencil-w_16px slatepencil-h_16px slatepencil-flex-sh_0 slatepencil-bg-c_background.transparent.success",
                              MARKER_CLASS,
                            )}
                          >
                            <IconCheck size={14} />
                          </Text>
                        ) : (
                          <Text
                            render={<span />}
                            size="xs"
                            weight={current ? "semi-bold" : "regular"}
                            color={current ? "primary" : "tertiary"}
                            className={cx(
                              "slatepencil-w_16px slatepencil-h_16px slatepencil-flex-sh_0 slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.strong",
                              MARKER_CLASS,
                            )}
                          >
                            {index + 1}
                          </Text>
                        )}
                        <div
                          className={
                            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"
                          }
                        >
                          <Text
                            weight={current ? "semi-bold" : "regular"}
                            color={step.done ? "secondary" : current ? "primary" : "tertiary"}
                          >
                            {step.label}
                          </Text>
                          {current && step.detail ? (
                            <Text render={<span />} size="xs" color="tertiary">
                              {step.detail}
                            </Text>
                          ) : null}
                        </div>
                      </div>
                      {current && step.href ? (
                        <Button href={step.href} size="sm" variant="solid" color="accent">
                          Continue
                          <IconArrowRight size={14} />
                        </Button>
                      ) : (
                        <Text render={<span />} size="xs" color="tertiary">
                          {step.done ? "Completed" : "Upcoming"}
                        </Text>
                      )}
                    </li>
                  );
                })}
              </ol>
            </div>
          </Card.Content>
        </Card.Root>
      )}

      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-ai_stretch slatepencil-gap_6 lg:slatepencil-grid-tc_repeat(3,_minmax(0,_1fr))"
        }
      >
        <AttendanceWidget overview={dashboard.attendance} posting={dashboard.posting} />
        {dashboard.feesVisible ? <FeesWidget summary={dashboard.fees} /> : null}
        <AdmissionsWidget counts={dashboard.admissions} />
      </div>

      {setupDone ? (
        <Card.Root width="full">
          <Card.Content>
            <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_4"}>
              <Mascot name="fox" size={112} />
              <div
                className={
                  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
                }
              >
                <Heading level={2} size="md">
                  {workspaceName} is set up
                </Heading>
                <Text color="secondary">
                  Everything above is ready. Jump into a module from the sidebar, or search with the
                  bar at the top.
                </Text>
              </div>
            </div>
          </Card.Content>
        </Card.Root>
      ) : null}
    </div>
  );
}
