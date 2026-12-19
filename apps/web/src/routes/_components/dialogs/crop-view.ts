/**
 * Crop geometry for the logo uploader. The view is the image's top-left
 * position and scale inside a fixed frame; clamping keeps the frame fully
 * covered, so an exported crop can never contain empty bands.
 */
export interface CropFrame {
  width: number;
  height: number;
}

export interface CropView {
  scale: number;
  x: number;
  y: number;
}

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

/** Smallest scale at which the image still covers the whole frame. */
export function coverScale(naturalWidth: number, naturalHeight: number, frame: CropFrame): number {
  return Math.max(frame.width / naturalWidth, frame.height / naturalHeight);
}

/** Cover-scale view, centred. */
export function centeredView(
  naturalWidth: number,
  naturalHeight: number,
  frame: CropFrame,
): CropView {
  const scale = coverScale(naturalWidth, naturalHeight, frame);
  return {
    scale,
    x: (frame.width - naturalWidth * scale) / 2,
    y: (frame.height - naturalHeight * scale) / 2,
  };
}

export function clampView(
  view: CropView,
  naturalWidth: number,
  naturalHeight: number,
  frame: CropFrame,
): CropView {
  const scale = Math.max(view.scale, coverScale(naturalWidth, naturalHeight, frame));
  return {
    scale,
    x: clamp(view.x, frame.width - naturalWidth * scale, 0),
    y: clamp(view.y, frame.height - naturalHeight * scale, 0),
  };
}

/**
 * Zoom about a focus point (the frame centre for the slider), keeping the
 * image pixel under that point fixed while the scale changes.
 */
export function zoomView(
  view: CropView,
  nextScale: number,
  focusX: number,
  focusY: number,
  naturalWidth: number,
  naturalHeight: number,
  frame: CropFrame,
): CropView {
  const imageX = (focusX - view.x) / view.scale;
  const imageY = (focusY - view.y) / view.scale;
  return clampView(
    { scale: nextScale, x: focusX - imageX * nextScale, y: focusY - imageY * nextScale },
    naturalWidth,
    naturalHeight,
    frame,
  );
}

/**
 * Draws the framed region to a canvas at the output size, then re-encodes
 * smaller until the data URL fits maxChars. The workspace payload caps every
 * save at 600KB, so one logo must stay far below a quarter of that.
 */
export function renderCrop(
  image: HTMLImageElement,
  view: CropView,
  frame: CropFrame,
  outputWidth: number,
  outputHeight: number,
  maxChars: number,
): string {
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  if (!context) return "";

  const sourceX = -view.x / view.scale;
  const sourceY = -view.y / view.scale;
  const sourceWidth = frame.width / view.scale;
  const sourceHeight = frame.height / view.scale;

  let width = outputWidth;
  let height = outputHeight;
  let dataUrl = "";

  // Shrink passes until the encoded size fits; six halvings hit the floor.
  for (let attempt = 0; attempt < 6; attempt++) {
    canvas.width = width;
    canvas.height = height;
    context.drawImage(image, sourceX, sourceY, sourceWidth, sourceHeight, 0, 0, width, height);
    dataUrl = canvas.toDataURL("image/png");
    if (dataUrl.length <= maxChars || width <= 160) break;
    width = Math.round(width * 0.8);
    height = Math.round(height * 0.8);
  }
  return dataUrl;
}
