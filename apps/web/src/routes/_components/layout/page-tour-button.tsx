import { IconHelp, LightIconButton, Text } from "@repo/ui";
import { usePageTour } from "@/lib/ui/page-tour";

export function PageTourButton() {
  const tour = usePageTour();
  return (
    <>
      <LightIconButton
        aria-label="Tour this page"
        tooltip="Tour this page"
        onClick={tour.start}
        disabled={tour.active}
      >
        <IconHelp />
      </LightIconButton>
      {tour.error ? (
        <Text color="danger" role="alert">
          {tour.error.message}
        </Text>
      ) : null}
    </>
  );
}
