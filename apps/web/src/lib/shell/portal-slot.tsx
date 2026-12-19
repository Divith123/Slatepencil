import { useSyncExternalStore, type ReactNode } from "react";
import { createPortal } from "react-dom";

import { createListeners } from "../browser/listeners";

/**
 * A place in the shell that a page can fill. The shell registers the element once with `register`
 * (a callback ref); a page puts content there by rendering `Slot`, which portals its children in
 * and renders nothing itself until the element exists.
 */
export function createPortalSlot() {
  let element: HTMLElement | null = null;
  const { subscribe, emit } = createListeners();

  const register = (next: HTMLElement | null): void => {
    if (element === next) return;
    element = next;
    emit();
  };

  const useElement = (): HTMLElement | null =>
    useSyncExternalStore(
      subscribe,
      () => element,
      () => null,
    );

  function Slot({ children }: { children: ReactNode }) {
    const target = useElement();
    return target ? createPortal(children, target) : null;
  }

  return { register, Slot };
}
