export function readAsDataUrl(file: File, signal?: AbortSignal): Promise<string> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(signal.reason);
      return;
    }
    const reader = new FileReader();
    const abort = () => {
      reader.abort();
      reject(signal?.reason);
    };
    signal?.addEventListener("abort", abort, { once: true });
    reader.addEventListener("loadend", () => signal?.removeEventListener("abort", abort), {
      once: true,
    });
    reader.addEventListener("load", () => {
      if (typeof reader.result === "string") resolve(reader.result);
      else reject(new Error("That file could not be read."));
    });
    reader.addEventListener("error", () => reject(new Error("That file could not be read.")));
    reader.readAsDataURL(file);
  });
}
