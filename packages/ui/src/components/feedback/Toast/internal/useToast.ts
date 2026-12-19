import { useCloseToast } from "./hooks/useCloseToast";
import { useEnqueueToast } from "./hooks/useEnqueueToast";

export const useToast = () => {
  const { closeToast } = useCloseToast();
  const { enqueueToast } = useEnqueueToast();

  return { enqueueToast, closeToast };
};
