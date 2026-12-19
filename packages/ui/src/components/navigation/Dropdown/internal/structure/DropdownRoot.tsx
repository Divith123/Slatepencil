"use client";

import { useCallback, use, useRef, useState } from "react";

import { Popover } from "../../../../overlays/Popover/Popover";
import { preventDismissingClickActivation } from "../../../../../utilities/events/preventDismissingClickActivation";
import { isDefined } from "../../../../../utilities/guards/isDefined";

import { type DropdownRootProps } from "../../types/structure/DropdownRootProps";
import { type DropdownType } from "../../types/structure/DropdownType";
import { DropdownContext } from "../context/DropdownContext";
import { type DropdownFocusTarget } from "../focus/DropdownFocusTarget";
import { type DropdownPageFocusRequest } from "../focus/DropdownPageFocusRequest";
import { DropdownNestedRootEffect } from "../focus/DropdownNestedRootEffect";
import { isDropdownDismissPrevented } from "../dom/isDropdownDismissPrevented";
import { useRegisteredElementId } from "../context/useRegisteredElementId";

type PageHistoryEntry = { id?: string; trigger?: DropdownFocusTarget };

export const DropdownRoot = ({
  children,
  type,
  open: controlledOpen,
  defaultOpen = false,
  onOpenChange,
  onEscapeKeyDown,
  onInteractOutside,
  multiple = false,
  defaultPage = "root",
  isSubmenu = false,
}: DropdownRootProps & { isSubmenu?: boolean }) => {
  const parent = use(DropdownContext);
  const openNestedRootCountRef = useRef(0);
  const registerOpenNestedRoot = useCallback(() => {
    openNestedRootCountRef.current += 1;

    return () => {
      openNestedRootCountRef.current -= 1;
    };
  }, []);
  const [uncontrolledOpen, setUncontrolledOpen] = useState(defaultOpen);
  const open = controlledOpen ?? uncontrolledOpen;
  const [previousOpen, setPreviousOpen] = useState(open);
  const [pageHistory, setPageHistory] = useState<PageHistoryEntry[]>([{ id: defaultPage }]);
  const [activePage, setActivePage] = useState<{
    id: string;
    type: DropdownType;
  }>();
  const [activeItemId, setActiveItemId] = useState<string>();
  const pageId = pageHistory[pageHistory.length - 1]?.id;
  const [pageFocusRequest, setPageFocusRequest] = useState<DropdownPageFocusRequest>();
  const [initialFocusEdge, setInitialFocusEdge] = useState<"first" | "last">("first");
  const [focusOnOpen, setFocusOnOpen] = useState(true);
  const [searchTargetId, setSearchTargetId] = useState<string>();
  const [triggerId, registerTrigger] = useRegisteredElementId();
  const [titleId, registerTitle] = useRegisteredElementId();

  const isOpening = open && !previousOpen;
  const isClosing = !open && previousOpen;

  if (isOpening || isClosing) {
    setPreviousOpen(open);
  }

  if (isOpening) {
    setPageHistory([{ id: defaultPage }]);
    setActivePage(undefined);
    setPageFocusRequest(undefined);
  }

  if (isClosing) {
    setInitialFocusEdge("first");
    setFocusOnOpen(true);
    setSearchTargetId(undefined);
  }

  const setOpen = (nextOpen: boolean) => {
    if (!isDefined(controlledOpen)) {
      setUncontrolledOpen(nextOpen);
    }

    onOpenChange?.(nextOpen);
  };

  const closeTree = () => {
    setOpen(false);

    if (isSubmenu) {
      parent?.closeTree();
    }
  };

  const goToPage = ({ id, trigger }: { id: string; trigger?: DropdownFocusTarget }) => {
    setPageFocusRequest({ pageId: id });
    setPageHistory((history) => [...history, { id, trigger }]);
  };

  const goBack = () => {
    const previousPage = pageHistory[pageHistory.length - 2];

    if (!isDefined(previousPage)) {
      return;
    }

    const trigger = pageHistory[pageHistory.length - 1]?.trigger;

    setPageFocusRequest({
      pageId: previousPage.id,
      target: trigger,
    });
    setPageHistory((history) => history.slice(0, -1));
  };

  const registerPage = useCallback(
    ({ id, type: pageType }: { id: string; type?: DropdownType }) => {
      if (!open) {
        return;
      }

      const resolvedType = pageType ?? type;

      setActivePage((previousPage) =>
        previousPage?.id === id && previousPage.type === resolvedType
          ? previousPage
          : { id, type: resolvedType },
      );
    },
    [open, type],
  );

  return (
    <Popover.Root
      open={open}
      onOpenChange={(nextOpen, eventDetails) => {
        const isOutsideDismissal =
          eventDetails.reason === "outside-press" || eventDetails.reason === "focus-out";

        if (isOutsideDismissal && openNestedRootCountRef.current > 0) {
          eventDetails.cancel();
          return;
        }

        const isEscapeDismissPrevented =
          eventDetails.reason === "escape-key" &&
          isDropdownDismissPrevented({
            onDismiss: onEscapeKeyDown,
            event: eventDetails.event,
          });
        const isOutsideDismissPrevented =
          isOutsideDismissal &&
          isDropdownDismissPrevented({
            onDismiss: onInteractOutside,
            event: eventDetails.event,
          });

        if (isEscapeDismissPrevented || isOutsideDismissPrevented) {
          eventDetails.cancel();
          return;
        }

        if (isOutsideDismissal) {
          preventDismissingClickActivation(eventDetails.event);
        }

        setFocusOnOpen(eventDetails.reason !== "trigger-hover");
        setOpen(nextOpen);
      }}
    >
      <DropdownContext
        value={{
          type: isDefined(activePage) && activePage.id === pageId ? activePage.type : type,
          rootType: type,
          open,
          multiple,
          isSubmenu,
          parentType: parent?.type,
          activeItemId,
          parentActiveItemId: parent?.activeItemId,
          setActiveItemId,
          setParentActiveItemId: parent?.setActiveItemId,
          pageId,
          pageFocusRequest,
          setPageFocusRequest,
          canGoBack: pageHistory.length > 1,
          initialFocusEdge,
          setInitialFocusEdge,
          focusOnOpen,
          setFocusOnOpen,
          setOpen,
          closeTree,
          goToPage,
          goBack,
          registerPage,
          registerOpenNestedRoot,
          searchTargetId,
          setSearchTargetId,
          triggerId,
          registerTrigger,
          titleId,
          registerTitle,
        }}
      >
        <DropdownNestedRootEffect
          open={open}
          registerOpenNestedRoot={isSubmenu ? undefined : parent?.registerOpenNestedRoot}
        />
        {children}
      </DropdownContext>
    </Popover.Root>
  );
};
