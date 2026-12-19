import { useState } from "react";
import { useRouter } from "@/lib/nav";

import { formatMoney } from "@/lib/domain/money";
import { describeValue, type AwardListDto, type SchemeDto } from "@/lib/domain/scholarships";
import {
  Button,
  IconBank,
  IconCalendar,
  IconEdit,
  IconFile,
  IconHeartHand,
  IconPercent,
  IconTag,
  IconUsersGroup,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EditorFrame } from "@/routes/_components/forms/frames/editor-frame";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { LinkList } from "@/routes/_components/lists/states/link-list";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { plural } from "@/lib/format/plural";
import { usePageTitle } from "@/lib/shell/page-title";
import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useCurrency } from "@/lib/format/currency-context";
import { AWARD_STATUS, SCHEME_STATUS } from "../../_lib/format";
import { draftOf, sameDraft, toInput, type SchemeDraft } from "../../_lib/scheme-draft";
import { closeScheme, removeScheme, reopenScheme, updateScheme } from "../../_lib/scholarships-api";
import { SchemeFields, useDraftProblems } from "./scheme-fields";

/**
 * One scholarship: what it is and how far it has gone on the left, and on the right its terms
 * (changed here, except what awards in force were worked out under) and the applications made to it.
 */
export function SchemePage({
  initial,
  awards,
  initialTab,
  canEdit,
  canDecide,
}: {
  initial: SchemeDto;
  awards: AwardListDto;
  initialTab?: string;
  canEdit: boolean;
  canDecide: boolean;
}) {
  const router = useRouter();
  const currency = useCurrency();
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [scheme, setScheme] = useState(initial);
  const [saved, setSaved] = useState<SchemeDraft>(() => draftOf(initial, currency));
  const [draft, setDraft] = useState<SchemeDraft>(saved);
  const [removing, setRemoving] = useState(false);
  const problems = useDraftProblems(draft);
  const dirty = !sameDraft(draft, saved);
  usePageTitle(scheme.name);

  const status = SCHEME_STATUS[scheme.status];

  const adopt = (next: SchemeDto) => {
    const fresh = draftOf(next, currency);
    setScheme(next);
    setSaved(fresh);
    setDraft(fresh);
  };

  const save = () =>
    runBusy(async () => {
      try {
        adopt(await updateScheme(scheme.id, toInput(draft, currency)));
      } catch (failure) {
        fail(failure);
      }
    });

  const toggle = () =>
    runBusy(async () => {
      try {
        const next = await (scheme.status === "open" ? closeScheme : reopenScheme)(scheme.id);
        setScheme(next);
      } catch (failure) {
        fail(failure);
      }
    });

  const remove = () =>
    runBusy(async () => {
      try {
        await removeScheme(scheme.id);
        router.push("/scholarships/schemes");
      } catch (failure) {
        setRemoving(false);
        fail(failure);
      }
    });

  const aside = (
    <>
      <AsideHeading title={scheme.name}>
        <Tag color={status.color} weight="medium">
          {status.label}
        </Tag>
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconPercent />} label="Gives">
          {describeValue(scheme.kind, scheme.value, currency)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconHeartHand />} label="Paid for by">
          {scheme.funder || "Not said"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Fees falling due">
          {`${formatDate(scheme.validFrom)} to ${formatDate(scheme.validTo)}`}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconTag />} label="Fees it touches">
          {scheme.chargeNames.length === 0 ? "Any fee" : scheme.chargeNames.join(", ")}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconUsersGroup />} label="Awards in force">
          {`${scheme.approved}${scheme.seats === null ? "" : ` of ${scheme.seats}`}${scheme.pending > 0 ? `, ${scheme.pending} waiting` : ""}`}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconBank />} label="Taken off fees">
          {scheme.budget === null
            ? formatMoney(scheme.awarded, currency)
            : `${formatMoney(scheme.awarded, currency)} of ${formatMoney(scheme.budget, currency)}`}
        </PropertyList.Property>
      </PropertyList.Root>
      {canDecide ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_1 slatepencil-p_3"
          }
        >
          <Button variant="ghost" disabled={busy} onClick={() => void toggle()}>
            {scheme.status === "open" ? "Stop taking applications" : "Take applications again"}
          </Button>
          <Button variant="ghost" color="danger" disabled={busy} onClick={() => setRemoving(true)}>
            Remove scholarship
          </Button>
        </div>
      ) : null}
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Scholarship"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          ...(canEdit
            ? [
                {
                  id: "terms",
                  label: "Terms",
                  icon: IconEdit,
                  content: (
                    <EditorFrame
                      status={dirty ? "Changes not saved" : "Saved"}
                      onSubmit={() => {
                        if (!busy && dirty && problems.length === 0) void save();
                      }}
                      actions={
                        <Button
                          variant="solid"
                          color="accent"
                          loading={busy}
                          disabled={!dirty || problems.length > 0}
                          onClick={() => void save()}
                        >
                          Save changes
                        </Button>
                      }
                    >
                      <SchemeFields
                        idPrefix="scheme"
                        draft={draft}
                        locked={scheme.approved > 0}
                        onChange={(patch) => setDraft((current) => ({ ...current, ...patch }))}
                      />
                      {problems.length > 0 ? (
                        <div
                          className={
                            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
                          }
                        >
                          <Text weight="medium">Before it can be saved</Text>
                          <ul className={"slatepencil-m_0 slatepencil-ps_5"}>
                            {problems.map((problem) => (
                              <li key={problem}>
                                <Text color="secondary">{problem}</Text>
                              </li>
                            ))}
                          </ul>
                        </div>
                      ) : null}
                    </EditorFrame>
                  ),
                },
              ]
            : []),
          {
            id: "applications",
            label: "Applications",
            icon: IconFile,
            content: (
              <LinkList
                empty="Nobody has applied for this scholarship yet."
                items={awards.awards.map((one) => ({
                  key: one.id,
                  href: `/scholarships/${one.id}`,
                  title: one.student.name,
                  detail: `${AWARD_STATUS[one.status].label}${one.awarded > 0 ? `, ${formatMoney(one.awarded, currency)} off fees` : ""}, applied ${relativeTime(one.raisedAt)} by ${one.raisedByName}`,
                }))}
                footer={
                  awards.total > awards.awards.length ? (
                    <Text color="tertiary">
                      {`Showing the newest ${awards.awards.length} of ${plural(awards.total, "application")}. The rest are under Applications.`}
                    </Text>
                  ) : undefined
                }
              />
            ),
          },
        ]}
      />
      <ConfirmDialog
        open={removing}
        title="Remove this scholarship?"
        body="Nobody has applied for it, so nothing else is affected. If anyone has, it is kept and can be closed instead."
        confirmLabel="Remove"
        tone="danger"
        busy={busy}
        onCancel={() => setRemoving(false)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
