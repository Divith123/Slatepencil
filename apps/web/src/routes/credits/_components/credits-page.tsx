import { Card, Heading, Link, PageContent, Tag, Text, TintedIconTile } from "@repo/ui";

import { CREDIT_GROUPS } from "../_lib/credits";

/** The open-source credits, readable by anyone, signed in or not. */
export function CreditsPage() {
  return (
    <div className={"slatepencil-bg-c_background.primary slatepencil-min-h_100dvh"}>
      <PageContent>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Heading level={1} size="lg">
            Open-source credits
          </Heading>
          <Text color="secondary">
            Slatepencil is built on open-source software. These are the projects it uses, what each
            one does here, and the license it comes under. Every name links to the project's own
            page.
          </Text>
        </div>
        {CREDIT_GROUPS.map((group) => (
          <Card.Root key={group.title} width="full">
            <Card.Header
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3 slatepencil-p_3_4"
              }
            >
              <TintedIconTile
                color={group.color}
                icon={<group.icon size="var(--t-icon-size-md)" />}
                className={"slatepencil-w_32px slatepencil-h_32px slatepencil-flex-sh_0"}
              />
              <div className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}>
                <Heading level={2} size="sm">
                  {group.title}
                </Heading>
                <Text size="sm" color="tertiary">
                  {group.description}
                </Text>
              </div>
            </Card.Header>
            {group.projects.map((project, index) => (
              <Card.Content
                key={project.name}
                divider={index < group.projects.length - 1 ? "line" : "none"}
                className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}
              >
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                  }
                >
                  <Link href={project.href} target="_blank" rel="noreferrer noopener">
                    {project.name}
                  </Link>
                  <Tag color="gray">{project.license}</Tag>
                </div>
                <Text size="sm" color="secondary">
                  {project.use}
                </Text>
              </Card.Content>
            ))}
          </Card.Root>
        ))}
        <Text size="sm" color="tertiary">
          Each project keeps its own license, and the names and marks above belong to their owners.
          Thank you to everyone who maintains them.
        </Text>
      </PageContent>
    </div>
  );
}
