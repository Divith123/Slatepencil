import { usePathname } from "@/lib/nav";
import { useTour } from "@repo/ui/utilities";

const TARGETS = [
  {
    element: '[data-tour="navigation"], nav[aria-label="Main"]',
    title: "Navigation",
    description: "Open the areas and pages available to you from here.",
  },
  {
    element: '[data-tour="search"]',
    title: "Search",
    description: "Find a page here, or press Ctrl or Command with K.",
  },
  {
    element: '[data-tour="heading"], main h1, [data-tour="content"] h1',
    title: "This page",
    description: "The heading shows which page or record you have opened.",
  },
  {
    element: '[data-tour="actions"] > *',
    title: "Page actions",
    description: "The actions available for this page appear here.",
  },
  {
    element: '[data-tour="view"]',
    title: "Your view",
    description: "Use these controls to filter, sort or change the records shown.",
  },
  {
    element: '[data-tour="tabs"], [role="tablist"]',
    title: "Tabs",
    description: "Switch between the tabs on this page.",
  },
  {
    element: '[data-tour="records"], [role="table"], table',
    title: "Records",
    description:
      "Review the rows here. Where a row has an open action, use it to see the record's details.",
  },
  {
    element: '[data-tour="file"]',
    title: "Choose a file",
    description:
      "Choose a supported file. File limits and any problems are shown beside the picker.",
  },
  {
    element: 'main form, [data-tour="content"] form',
    title: "Your details",
    description: "Fill in the fields and review any validation messages before continuing.",
  },
  {
    element: '#main-content, [data-tour="content"], main',
    title: "Your work",
    description:
      "This area contains the information and controls for the current page. You can replay the tour at any time.",
  },
] as const;

export function usePageTour() {
  const pathname = usePathname();
  return useTour(
    () =>
      TARGETS.flatMap(({ element: selector, title, description }) => {
        const element = Array.from(document.querySelectorAll(selector)).find(
          (candidate) =>
            candidate.getClientRects().length > 0 &&
            !candidate.closest('[inert], [aria-hidden="true"]'),
        );
        return element ? [{ element, popover: { title, description } }] : [];
      }),
    pathname,
  );
}
