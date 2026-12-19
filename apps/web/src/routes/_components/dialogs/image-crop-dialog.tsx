import { cx } from "@repo/ui/class-names";
import { useEffect, useRef, useState } from "react";
import { Button, Dialog, IconButton, IconRefresh, Slider, Text } from "@repo/ui";

import {
  centeredView,
  clampView,
  coverScale,
  renderCrop,
  zoomView,
  type CropView,
} from "@/routes/_components/dialogs/crop-view";

const FRAMES = { square: { width: 288, height: 288 }, wide: { width: 300, height: 90 } } as const;
const OUTPUTS = { square: { width: 512, height: 512 }, wide: { width: 480, height: 144 } } as const;
const MAX_OUTPUT_CHARS = 140_000;
const ZOOM_MAX = 6;
const PAN_STEP = 12;

interface ImageCropDialogProps {
  src: string;
  /** The shape of the frame: a square picture, or a wide logo. */
  shape: "square" | "wide";
  /** What is being cropped, in the words of the thing: "your logo", "your picture". */
  subject: string;
  onCancel: () => void;
  onApply: (dataUrl: string) => void;
}

export function ImageCropDialog({ src, shape, subject, onCancel, onApply }: ImageCropDialogProps) {
  const frame = FRAMES[shape];
  const output = OUTPUTS[shape];
  const imageRef = useRef<HTMLImageElement>(null);
  const dragRef = useRef<{ x: number; y: number } | null>(null);
  const [natural, setNatural] = useState<{ width: number; height: number } | null>(null);
  const [view, setView] = useState<CropView | null>(null);

  function capture() {
    const image = imageRef.current;
    if (!image?.naturalWidth || !image.naturalHeight) return;
    const size = { width: image.naturalWidth, height: image.naturalHeight };
    setNatural(size);
    setView(centeredView(size.width, size.height, frame));
  }

  useEffect(() => {
    // A cached data URL can finish loading before React attaches onLoad.
    const image = imageRef.current;
    if (image?.complete && image.naturalWidth) {
      const size = { width: image.naturalWidth, height: image.naturalHeight };
      setNatural(size);
      setView(centeredView(size.width, size.height, frame));
    }
  }, [src, frame]);

  const ready = view !== null && natural !== null;
  const cover = natural ? coverScale(natural.width, natural.height, frame) : 1;
  const zoom = view ? view.scale / cover : 1;

  function nudge(dx: number, dy: number) {
    if (!view || !natural) return;
    setView(
      clampView({ ...view, x: view.x + dx, y: view.y + dy }, natural.width, natural.height, frame),
    );
  }

  function handleZoom(value: number) {
    if (!view || !natural) return;
    setView(
      zoomView(
        view,
        cover * value,
        frame.width / 2,
        frame.height / 2,
        natural.width,
        natural.height,
        frame,
      ),
    );
  }

  function apply() {
    const image = imageRef.current;
    if (!image || !view) return;
    onApply(renderCrop(image, view, frame, output.width, output.height, MAX_OUTPUT_CHARS));
  }

  return (
    <Dialog.Root open onOpenChange={(next) => !next && onCancel()} disablePointerDismissal>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>{`Crop ${subject}`}</Dialog.Title>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <div
              className={cx(
                "slatepencil-pos_relative slatepencil-mx_auto slatepencil-cursor_grab slatepencil-tch-a_none slatepencil-ov_hidden slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-bg-c_background.primary [&:focus-visible]:slatepencil-outline-style_solid [&:focus-visible]:slatepencil-ring-w_2px [&:focus-visible]:slatepencil-ring-o_1px [&:active]:slatepencil-cursor_grabbing",
                shape === "wide"
                  ? "slatepencil-h_90px slatepencil-w_300px"
                  : "slatepencil-w_288px slatepencil-h_288px",
              )}
              data-crop-frame
              role="group"
              aria-label="Crop area, arrow keys reposition the image"
              tabIndex={0}
              onPointerDown={(event) => {
                if (!view) return;
                // Record first: pointer capture can throw for synthetic pointers.
                dragRef.current = { x: event.clientX, y: event.clientY };
                try {
                  event.currentTarget.setPointerCapture(event.pointerId);
                } catch {
                  // Capture is a nicety; drag still works over the frame without it.
                }
              }}
              onPointerMove={(event) => {
                const last = dragRef.current;
                if (!last || !view || !natural) return;
                const dx = event.clientX - last.x;
                const dy = event.clientY - last.y;
                dragRef.current = { x: event.clientX, y: event.clientY };
                setView(
                  clampView(
                    { ...view, x: view.x + dx, y: view.y + dy },
                    natural.width,
                    natural.height,
                    frame,
                  ),
                );
              }}
              onPointerUp={(event) => {
                dragRef.current = null;
                // Capture may never have been taken (see onPointerDown); releasing it then throws.
                if (event.currentTarget.hasPointerCapture(event.pointerId)) {
                  event.currentTarget.releasePointerCapture(event.pointerId);
                }
              }}
              onKeyDown={(event) => {
                const step = event.shiftKey ? 1 : PAN_STEP;
                const moves: Record<string, [number, number]> = {
                  ArrowLeft: [-step, 0],
                  ArrowRight: [step, 0],
                  ArrowUp: [0, -step],
                  ArrowDown: [0, step],
                };
                const move = moves[event.key];
                if (!move) return;
                event.preventDefault();
                nudge(move[0], move[1]);
              }}
            >
              <img
                ref={imageRef}
                data-crop-image
                src={src}
                alt=""
                draggable={false}
                onLoad={capture}
                className={
                  "slatepencil-pos_absolute slatepencil-top_0 slatepencil-left_0 slatepencil-max-w_none slatepencil-trf-o_0_0 slatepencil--webkit-user-select_none slatepencil-us_none"
                }
                style={
                  view
                    ? { transform: `translate(${view.x}px, ${view.y}px) scale(${view.scale})` }
                    : { visibility: "hidden" }
                }
              />
            </div>

            <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
              <Text size="sm" color="secondary" render={<span />}>
                Zoom
              </Text>
              <Slider.Root
                className={"slatepencil-min-w_0px slatepencil-flex_1"}
                value={zoom}
                min={1}
                max={ZOOM_MAX}
                step={0.1}
                onValueChange={(value) => handleZoom(value as number)}
                disabled={!ready}
              >
                <Slider.Control>
                  <Slider.Track>
                    <Slider.Indicator />
                  </Slider.Track>
                  <Slider.Thumb aria-label="Zoom" />
                </Slider.Control>
              </Slider.Root>
              <IconButton
                aria-label="Reset crop"
                tooltip="Reset crop"
                disabled={!ready}
                onClick={() =>
                  natural && setView(centeredView(natural.width, natural.height, frame))
                }
                shape="round"
                size="sm"
              >
                <IconRefresh size={16} />
              </IconButton>
            </div>

            <Text size="sm" color="secondary" render={<span />}>
              Drag to reposition; zoom until {subject} fills the frame.
            </Text>
          </div>
          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button onClick={onCancel} type="button">
              Cancel
            </Button>
            <Button disabled={!ready} onClick={apply} type="button" variant="solid" color="accent">
              Apply
            </Button>
          </div>
        </Dialog.Body>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
