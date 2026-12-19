import { createContext, use, type ReactNode } from "react";

import type { Me } from "../../_lib/types";

const PortalContext = createContext<Me | null>(null);

/** Gives every portal screen the parent, the school and the children, so each need not ask again. */
export function PortalProvider({ me, children }: { me: Me; children: ReactNode }) {
  return <PortalContext value={me}>{children}</PortalContext>;
}

export function usePortal(): Me {
  const me = use(PortalContext);
  if (!me) throw new Error("usePortal must be used inside the portal.");
  return me;
}
