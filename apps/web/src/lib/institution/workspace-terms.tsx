import { useSuspenseQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";

import { readDateFormat } from "@/lib/domain/calendar";

import { termsOfWorkspace } from "./terms";
import { InstitutionKindProvider } from "./kind-context";
import { TermsProvider } from "./terms-context";
import { DateFormatProvider } from "../time/date-format-context";
import { workspaceQuery } from "../workspace/current";

/** Gives everything below the words of the institution the person is working in, and how it writes dates. */
export function WorkspaceTerms({ children }: { children: ReactNode }) {
  const { data: workspace } = useSuspenseQuery(workspaceQuery);
  const terms = termsOfWorkspace({
    type: workspace?.type as string | undefined,
    institutionKind: workspace?.institutionKind as string | undefined,
    countryCode: workspace?.countryCode,
    registration: workspace?.registration,
  });
  return (
    <TermsProvider terms={terms}>
      <DateFormatProvider format={readDateFormat(workspace?.dateFormat)}>
        <InstitutionKindProvider kind={terms.kind}>{children}</InstitutionKindProvider>
      </DateFormatProvider>
    </TermsProvider>
  );
}
