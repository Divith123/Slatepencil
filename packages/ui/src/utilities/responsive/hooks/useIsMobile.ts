import { MOBILE_MEDIA_QUERY } from "../constants/MobileMediaQuery";
import { useMediaQuery } from "./useMediaQuery";

export const useIsMobile = () => useMediaQuery(MOBILE_MEDIA_QUERY);
