import { useCanCheck, useIsOwner } from "@/lib/auth/access";
import { useInstitutionKind } from "@/lib/institution/kind-context";
import { useTerms } from "@/lib/institution/terms-context";

import type { NavArea } from "../types";
import {
  visibleSections,
  type NavMode,
  type NavWho,
  type ResolvedSection,
} from "./visible-sections";

/**
 * Who may open the Roadmap: the person who founded the institution and those who run the workspace.
 * Everyone else sees only the pages they can open. Seeing the plan is not permission to use anything.
 * FUTURE(spec 12.2): a "planner" grant of its own, once roles can be custom.
 */
export function useCanSeeRoadmap(): boolean {
  const can = useCanCheck();
  return useIsOwner() || can("settings.workspace");
}

/**
 * What the signed-in person's grants and institution mean to the navigation.
 * FUTURE(spec 7, 12.1): a person has one role per workspace today, so there is no union of roles to
 * constrain. When there is, grants must come from an evaluator that keeps site, record and purpose
 * limits and separation of duties, and that revalidates on a change of role, not from a flat set.
 */
export function useNavWho(): NavWho {
  const can = useCanCheck();
  const owner = useIsOwner();
  const terms = useTerms();
  const kind = useInstitutionKind();
  const planned = useCanSeeRoadmap();
  return { terms, kind, can, owner, planned };
}

/** `visibleSections` for the signed-in person in the institution they are working in. */
export function useVisibleSections(area: NavArea, mode: NavMode = "panel"): ResolvedSection[] {
  return visibleSections(area, useNavWho(), mode);
}
