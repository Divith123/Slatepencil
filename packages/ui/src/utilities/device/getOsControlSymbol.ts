import { getUserDevice } from "./getUserDevice";

export const getOsControlSymbol = () => {
  const device = getUserDevice();

  return device === "mac" || device === "ios" ? "⌘" : "Ctrl";
};
