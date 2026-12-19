import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

import routerConfig from "./tsr.config.json" with { type: "json" };

const envDir = fileURLToPath(new URL("../../", import.meta.url));

function waitForApi(api: string) {
  return {
    name: "slatepencil:wait-for-api",
    async configureServer() {
      const deadline = Date.now() + 120_000;
      while (Date.now() < deadline) {
        const response = await fetch(`${api}/v1/meta/auth`, {
          signal: AbortSignal.timeout(1_000),
        }).catch(() => null);
        await response?.body?.cancel();
        if (response?.ok) return;
        await sleep(250);
      }
      throw new Error(`The API and sign-in service did not become ready at ${api}.`);
    },
  };
}

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, envDir, "SLATEPENCIL_");
  const api =
    env.SLATEPENCIL_API_ORIGIN || `http://${env.SLATEPENCIL_API_BIND || "127.0.0.1:4100"}`;
  return {
    envDir,
    plugins: [waitForApi(api), tanstackRouter(routerConfig), react()],
    resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
    server: {
      port: Number(env.SLATEPENCIL_WEB_PORT ?? "3000"),
      strictPort: true,
      proxy: {
        "/v1": api,
        "/ims": api,
        "/reference": api,
        "/api": api,
      },
    },
    build: { target: "es2023", sourcemap: false, chunkSizeWarningLimit: 700 },
  };
});
