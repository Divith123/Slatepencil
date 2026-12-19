import { callApi, readFailure } from "@/lib/api/client";

/**
 * Deletes the institution being worked in, with everything in it. The server wants the name typed
 * exactly, so a stray request cannot do it.
 */
export async function deleteInstitution(confirm: string): Promise<void> {
  const response = await callApi("/v1/onboarding", {
    method: "DELETE",
    body: JSON.stringify({ confirm }),
  });
  if (!response.ok) throw await readFailure(response, "The institution could not be deleted.");
}
