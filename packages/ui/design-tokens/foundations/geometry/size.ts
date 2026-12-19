import { token } from "../../token";

/** Fixed dimensions of shared parts, apart from the space scale: they size a thing, never the gap
 *  between things. */
export const SIZE_TOKENS = {
  /** The icon rail of the app shell. */
  rail: token("56px"),
  /** One compact row: a navigation item, a segmented control, a table's select column. */
  row: token("28px"),
  /** The drop tile of an upload field. */
  uploadTile: token("96px"),
};
