import { useState } from "react";
import { useRouter } from "@/lib/nav";

import type { BlueprintDto, PaperDrawListDto, QuestionTagDto } from "@/lib/domain/questions";
import {
  Button,
  IconBook,
  IconCalendar,
  IconCheck,
  IconCopy,
  IconFile,
  IconLayers,
  IconListCheck,
  IconNumber9,
  IconSend,
  InlineBanner,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { useTerms } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  approveBlueprint,
  copyBlueprint,
  removeBlueprint,
  retireBlueprint,
} from "../../_lib/blueprints/blueprints-api";
import { BLUEPRINT_STATUS } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { DrawDialog } from "./draw-dialog";
import { PapersSheet } from "./papers-sheet";
import { RuleEditor } from "./rule-editor";
import { RulesSheet } from "./rules-sheet";

type Asking = "approve" | "retire" | "remove" | null;

/**
 * One blueprint: what it is and what can be done with it on the left, and on the right its rules
 * (written here while it is a draft) and the papers drawn from it.
 */
export function BlueprintPage({
  initial,
  papers,
  tags,
  initialTab,
  canEdit,
  canOversee,
}: {
  initial: BlueprintDto;
  papers: PaperDrawListDto;
  tags: readonly QuestionTagDto[];
  initialTab?: string;
  canEdit: boolean;
  canOversee: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [blueprint, setBlueprint] = useState(initial);
  const [asking, setAsking] = useState<Asking>(null);
  const [drawing, setDrawing] = useState(false);
  usePageTitle(blueprint.name);

  const status = BLUEPRINT_STATUS[blueprint.status];
  const draft = blueprint.status === "draft";
  const approved = blueprint.status === "approved";
  const editable = draft && canEdit && blueprint.mayChange;

  const run = (action: () => Promise<BlueprintDto>, then?: (next: BlueprintDto) => void) =>
    runBusy(async () => {
      try {
        const next = await action();
        setAsking(null);
        if (then) then(next);
        else setBlueprint(next);
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const remove = () =>
    runBusy(async () => {
      try {
        await removeBlueprint(blueprint.id);
        router.push("/questions/blueprints");
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const aside = (
    <>
      <AsideHeading title={blueprint.name}>
        <Tag color={status.color} weight="medium">
          {status.label}
        </Tag>
        {blueprint.selfApproved ? (
          <Tag color="amber" weight="medium">
            Approved by its writer
          </Tag>
        ) : null}
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconBook />} label={terms.subject.one}>
          {blueprint.subjectName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconListCheck />} label="Rules">
          {String(blueprint.rules.length)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconNumber9 />} label="In a paper">
          {String(blueprint.questions)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconFile />} label="Papers drawn">
          {String(blueprint.draws)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCheck />} label="Approved">
          {blueprint.approvedAt
            ? `${relativeTime(blueprint.approvedAt)} by ${blueprint.approvedByName}`
            : "Not yet"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Changed">
          {relativeTime(blueprint.updatedAt)}
        </PropertyList.Property>
      </PropertyList.Root>

      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
      >
        {blueprint.status !== "retired" && blueprint.rules.length > 0 && !blueprint.drawable ? (
          <InlineBanner placement="embedded" status="warning">
            The approved questions cannot meet every rule at once. Approve more questions or ask for
            fewer.
          </InlineBanner>
        ) : null}
        {draft && canOversee ? (
          <>
            <Button
              variant="solid"
              color="accent"
              disabled={busy || blueprint.rules.length === 0}
              startIcon={<IconCheck size="var(--t-icon-size-md)" />}
              onClick={() => setAsking("approve")}
            >
              Approve blueprint
            </Button>
            {blueprint.ownWork ? (
              <Text color="tertiary">
                You wrote this, so another person should approve it. The founder may approve their
                own work when nobody else holds that right.
              </Text>
            ) : null}
          </>
        ) : null}
        {draft && !canOversee ? (
          <Text color="tertiary">Those who oversee the question bank approve it.</Text>
        ) : null}
        {approved && canEdit ? (
          <Button
            variant="solid"
            color="accent"
            disabled={busy || !blueprint.drawable}
            startIcon={<IconSend size="var(--t-icon-size-md)" />}
            onClick={() => setDrawing(true)}
          >
            Draw a paper
          </Button>
        ) : null}
        {blueprint.status !== "draft" && canEdit ? (
          <Button
            disabled={busy}
            startIcon={<IconCopy size="var(--t-icon-size-md)" />}
            onClick={() =>
              void run(
                () => copyBlueprint(blueprint.id),
                (copy) => router.push(`/questions/blueprints/${copy.id}?tab=rules`),
              )
            }
          >
            Make a copy
          </Button>
        ) : null}
        {approved && canOversee ? (
          <Button variant="ghost" disabled={busy} onClick={() => setAsking("retire")}>
            Retire blueprint
          </Button>
        ) : null}
        {editable ? (
          <Button
            variant="ghost"
            color="danger"
            disabled={busy}
            onClick={() => setAsking("remove")}
          >
            Remove blueprint
          </Button>
        ) : null}
      </div>
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Blueprint"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "rules",
            label: "Rules",
            icon: IconListCheck,
            content: editable ? (
              <RuleEditor blueprint={blueprint} tags={tags} onChanged={setBlueprint} />
            ) : (
              <RulesSheet blueprint={blueprint} />
            ),
          },
          {
            id: "papers",
            label: "Papers",
            icon: IconLayers,
            content: <PapersSheet papers={papers.papers} total={papers.total} />,
          },
        ]}
      />
      <DrawDialog
        blueprint={blueprint}
        open={drawing}
        onDrawn={(paper) => router.push(`/questions/papers/${paper.id}`)}
        onClose={() => setDrawing(false)}
      />
      <ConfirmDialog
        open={asking === "approve"}
        title="Approve this blueprint?"
        body={`Papers can be drawn from it, and it no longer changes. ${plural(blueprint.questions, "question")} will be taken by ${plural(blueprint.rules.length, "rule")}.`}
        confirmLabel="Approve"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(() => approveBlueprint(blueprint.id))}
      />
      <ConfirmDialog
        open={asking === "retire"}
        title="Retire this blueprint?"
        body="No more papers can be drawn from it. Papers already drawn stay. You can make a copy to draw from again."
        confirmLabel="Retire"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(() => retireBlueprint(blueprint.id))}
      />
      <ConfirmDialog
        open={asking === "remove"}
        title="Remove this blueprint?"
        body="It is a draft, so nothing was drawn from it."
        confirmLabel="Remove"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
