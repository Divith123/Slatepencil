import { isNumber } from "../../../../utilities/guards/guards";
import { type CSSProperties } from "react";

import { isDefined } from "../../../../utilities/guards/isDefined";

export const formatInlineBlockSize = (blockSize: CSSProperties["blockSize"]): string => {
  if (!isDefined(blockSize)) {
    return "";
  }

  return isNumber(blockSize) ? `${blockSize}px` : String(blockSize);
};
