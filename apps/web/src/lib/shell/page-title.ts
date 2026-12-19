import { useEffect, useSyncExternalStore } from "react";

import { createListeners } from "../browser/listeners";

/**
 * The name of the record a page is about, such as a member or a role. The page knows it and the
 * shell's header shows it, so the page reports it here while it is on screen.
 */
let current: string | undefined;
const { subscribe, emit } = createListeners();

export function usePageTitle(title: string | undefined): void {
  useEffect(() => {
    current = title;
    emit();
    return () => {
      current = undefined;
      emit();
    };
  }, [title]);
}

export const usePageTitleValue = (): string | undefined =>
  useSyncExternalStore(
    subscribe,
    () => current,
    () => undefined,
  );
