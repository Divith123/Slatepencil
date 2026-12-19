import { FADE_MS, FINISH_HOLD_MS } from "./loading-progress";

export function finishBootLoader(doc: Document = document): void {
  const boot = doc.getElementById("boot-loader");
  if (!boot) return;
  if (doc.defaultView?.getComputedStyle(boot).opacity === "0") {
    boot.remove();
    return;
  }
  boot.setAttribute("data-done", "");
  setTimeout(() => {
    boot.setAttribute("data-leaving", "");
    setTimeout(() => boot.remove(), FADE_MS);
  }, FINISH_HOLD_MS);
}
