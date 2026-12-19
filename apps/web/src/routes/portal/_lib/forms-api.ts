import type { FormAnswerInput, PortalFormDto } from "@/lib/domain/forms";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/portal/forms", "Forms could not be reached.");

const path = (formId: string, childId: string) =>
  `/${encodeURIComponent(formId)}/children/${encodeURIComponent(childId)}`;
const read = async (response: Response): Promise<PortalFormDto> =>
  ((await response.json()) as { form: PortalFormDto }).form;

export const answerForm = async (
  formId: string,
  childId: string,
  input: FormAnswerInput,
): Promise<PortalFormDto> =>
  read(await send(path(formId, childId), { method: "PUT", body: JSON.stringify(input) }));

export const withdrawConsent = async (formId: string, childId: string): Promise<PortalFormDto> =>
  read(await send(`${path(formId, childId)}/withdraw`, { method: "POST" }));
