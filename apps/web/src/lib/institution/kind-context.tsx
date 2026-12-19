import { createContext, use, type ReactNode } from "react";

const KindContext = createContext("");

/** Tells everything below which kind of institution this is (`degree-college`, `coaching`), not only its type. */
export function InstitutionKindProvider({ kind, children }: { kind: string; children: ReactNode }) {
  return <KindContext value={kind}>{children}</KindContext>;
}

export function useInstitutionKind(): string {
  return use(KindContext);
}
