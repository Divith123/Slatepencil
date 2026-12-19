import { ROOT_DOMAIN, workspaceHost } from "../../_lib/host";
import { StepFooter } from "../shared/step/step-footer";
import { StepLayout } from "../shared/step/step-layout";
import type { InstitutionForm } from "../types";
import { Avatar, Card, Text } from "@repo/ui";

interface StepWelcomeProps {
  form: InstitutionForm;
  onDone: () => void;
}

/** The last screen: the workspace is ready, with its address and one way forward. */
export function StepWelcome({ form, onDone }: StepWelcomeProps) {
  const name = form.identity.name.trim() || "Your institution";
  const subdomain = form.identity.subdomain.trim();
  const host = subdomain ? workspaceHost(subdomain) : ROOT_DOMAIN || "localhost:3000";

  return (
    <StepLayout
      title={`${name} is ready`}
      subtitle="Your workspace is set up."
      footer={<StepFooter onContinue={onDone} />}
    >
      <Card.Root width="full">
        <Card.Content>
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
            <Avatar
              name={name}
              src={form.branding.institutionLogo || undefined}
              size="xl"
              shape="square"
            />
            <div className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}>
              <Text weight="medium" overflow="ellipsis" render={<span />}>
                {name}
              </Text>
              <Text size="sm" color="secondary" overflow="ellipsis" render={<span />}>
                {host}
              </Text>
            </div>
          </div>
        </Card.Content>
      </Card.Root>
    </StepLayout>
  );
}
