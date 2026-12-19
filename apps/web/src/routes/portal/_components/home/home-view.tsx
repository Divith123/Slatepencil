import { Link } from "@/lib/nav";

import {
  Avatar,
  Button,
  NavigationDrawerHeader,
  PageContent,
  Section,
  Text,
  useIsMobile,
} from "@repo/ui";

import { ACCOUNT_MENU_WIDTH, AccountMenu } from "../../../_components/layout/account-menu";
import type { Overview } from "../../_lib/types";
import { ChildSummary } from "./child-card";
import { NoticeCard } from "../notices/notice-card";
import { PortalEmpty } from "../shell/portal-empty";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** The parent's first page: their children, and the latest from the school. */
export function HomeView({ overview }: { overview: Overview }) {
  const terms = useTerms();
  const isMobile = useIsMobile();
  const { school, children, notices } = overview;
  const first = overview.parentName.trim().split(/\s+/)[0] ?? "";

  return (
    <>
      {isMobile ? (
        <div className={"slatepencil-px_5 slatepencil-pt_2"}>
          <NavigationDrawerHeader
            border="none"
            icon={<Avatar src={school.logo ?? undefined} name={school.name} />}
            title={school.name}
            menuWidth={ACCOUNT_MENU_WIDTH}
            menu={
              <AccountMenu workspaceName={school.name} logoUrl={school.logo} withSettings={false} />
            }
          />
        </div>
      ) : null}
      <PageContent>
        <Section.Root>
          <Section.Header
            title={first ? `Hello, ${first}` : "Hello"}
            description={`Here is where things stand at ${school.name}.`}
          />
          {children.length === 0 ? (
            <PortalEmpty
              mascot="bear"
              title={`No ${lower(terms.person.many)} linked to your account yet`}
              description={`Ask the ${lower(terms.institution.one)} office to check the email address they hold for you.`}
              actions={[
                school.phone
                  ? {
                      label: `Call the ${lower(terms.institution.one)}`,
                      href: `tel:${school.phone}`,
                    }
                  : false,
              ]}
            />
          ) : (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
              {children.map((child) => (
                <ChildSummary key={child.id} child={child} currency={school.currency} />
              ))}
            </div>
          )}
        </Section.Root>

        {notices.length > 0 ? (
          <Section.Root>
            <Section.Header
              title={`From the ${lower(terms.institution.one)}`}
              adornment={
                <Button size="sm" render={<Link href="/portal/notices" />}>
                  {`All ${lower(terms.notice.many)}`}
                </Button>
              }
            />
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              {notices.map((notice) => (
                <NoticeCard key={notice.id} notice={notice} preview />
              ))}
            </div>
          </Section.Root>
        ) : (
          <Text color="tertiary">{`The ${lower(terms.institution.one)} has not posted any ${lower(terms.notice.many)}.`}</Text>
        )}
      </PageContent>
    </>
  );
}
