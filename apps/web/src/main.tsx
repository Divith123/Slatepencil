import { whenFontsReady } from "@repo/ui/font-ready";
import { QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import "@repo/ui/styles.css";
import "@repo/ui/theme-light.css";
import "@repo/ui/theme-dark.css";
import "./styles/utilities.css";
import "@repo/ui/fonts.css";
/* Last so it wins over anything the browser forces onto a filled field. */
import "./styles/autofill.css";

import { AppIntlProvider } from "./intl";
import { finishBootLoader } from "./lib/loading/boot-loader";
import { queryClient } from "./lib/query";
import { router } from "./router";

const root = document.getElementById("root");
if (!root) throw new Error("The page has no #root element.");

const stopWaiting = router.subscribe("onResolved", () => {
  stopWaiting();
  finishBootLoader();
});

/* Keeps the hashed assets on the device; the platform sends no-store on every file (see public/sw.js). */
if (import.meta.env.PROD && "serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    navigator.serviceWorker.register("/sw.js").catch(() => undefined);
  });
}

await whenFontsReady();

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <AppIntlProvider>
        <RouterProvider router={router} />
      </AppIntlProvider>
    </QueryClientProvider>
  </StrictMode>,
);
