import { canDo } from "./permissions";
import { createContext, use, useMemo, type ReactNode } from "react";

interface Access {
  permissions: readonly string[];
  role: string;
}

const AccessContext = createContext<Access>({ permissions: [], role: "" });

/** Tells everything below what the signed-in person's role allows, so menus can leave out what they cannot open. */
export function AccessProvider({
  permissions,
  role,
  children,
}: {
  permissions: readonly string[];
  role: string;
  children: ReactNode;
}) {
  const value = useMemo(() => ({ permissions, role }), [permissions, role]);
  return <AccessContext value={value}>{children}</AccessContext>;
}

/** Whether the signed-in person's role holds the permission, such as `fees.view`. */
export function useCan(permission: string): boolean {
  return canDo(use(AccessContext).permissions, permission);
}

/** A check for several permissions at once, for menus that decide on a whole list of entries. */
export function useCanCheck(): (permission: string) => boolean {
  const { permissions } = use(AccessContext);
  return (permission) => canDo(permissions, permission);
}

/** Whether the signed-in person founded this institution: some things are theirs alone. */
export function useIsOwner(): boolean {
  return use(AccessContext).role === "owner";
}
