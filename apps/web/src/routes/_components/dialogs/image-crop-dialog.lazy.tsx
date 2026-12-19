import { lazy, Suspense, type ComponentProps } from "react";

const Dialog = lazy(() =>
  import("@/routes/_components/dialogs/image-crop-dialog").then((module) => ({
    default: module.ImageCropDialog,
  })),
);

/** The crop dialog, fetched the first time a picture is chosen: most visits never crop anything. */
export function ImageCropDialog(props: ComponentProps<typeof Dialog>) {
  return (
    <Suspense fallback={null}>
      <Dialog {...props} />
    </Suspense>
  );
}
