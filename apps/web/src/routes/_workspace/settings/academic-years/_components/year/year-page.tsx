import { useRouter } from "@/lib/nav";

import { IconLock, IconSchedule } from "@repo/ui";

import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { HeaderAction } from "@/routes/_components/layout/header-action";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { PageActions } from "@/lib/shell/page-actions";
import { usePageTitle } from "@/lib/shell/page-title";
import { useTerms } from "@/lib/institution/terms-context";
import type { YearDetail } from "../../_lib/types";
import { useYear } from "../../_lib/use-year";
import { ClosingSection } from "./closing-section";
import { TermsSheet } from "./terms-sheet";
import { YearDetails } from "./year-details";

/**
 * One academic year on a page: its dates and status on the left, and on the right its terms and
 * what closing it involves. An upcoming year is started from here, which moves everyone up.
 */
export function YearPage({
  initial,
  hasCurrent,
  initialTab,
}: {
  initial: YearDetail;
  /** Whether another year is running, which makes starting this one a matter of moving students. */
  hasCurrent: boolean;
  initialTab?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const record = useYear(initial);
  const { year } = record;
  usePageTitle(year.name);

  return (
    <>
      {year.status === "upcoming" ? (
        <PageActions>
          <HeaderAction
            label={
              hasCurrent ? `Start ${year.name}` : `Make ${lower(terms.academicYear.one)} current`
            }
            short={hasCurrent ? "Start" : "Make current"}
            onClick={() => {
              if (hasCurrent) router.push(`/settings/academic-years/${year.id}/start`);
              else void record.makeCurrent().catch(fail);
            }}
          />
        </PageActions>
      ) : null}
      <AsideTabsPage
        label={terms.academicYear.one}
        initialTab={initialTab}
        aside={<YearDetails record={record} />}
        tabs={[
          {
            id: "terms",
            label: "Terms",
            icon: IconSchedule,
            content: <TermsSheet record={record} />,
          },
          {
            id: "closing",
            label: "Closing",
            icon: IconLock,
            content: <ClosingSection record={record} />,
          },
        ]}
      />
    </>
  );
}
