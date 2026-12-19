import { readFromApi } from "@/lib/api/read";

/** What the signed-in person's role in the institution allows. */
export interface Access {
  memberId: string;
  role: string;
  roleLabel: string;
  permissions: string[];
}

/** Whether `permissions` holds `permission`, such as `fees.view`. The only definition of that test. */
export const canDo = (permissions: readonly string[], permission: string): boolean =>
  permissions.includes(permission);

export const loadAccess = () =>
  readFromApi<Access | null>("/v1/workspace/access", (p) => p as unknown as Access, null);
