# Slatepencil desktop

The Tauri shell opens the existing Slatepencil portal. Start the portal once, then open the desktop window against that same origin.

```sh
pnpm dev
# In a second terminal
pnpm dev:desktop
```

The desktop window defaults to `http://localhost:3000` in development. Set `SLATEPENCIL_DESKTOP_URL` in the root `.env` or environment for a different loopback port or for an HTTPS deployment. Release builds require an HTTPS origin.

```sh
SLATEPENCIL_DESKTOP_URL=https://portal.example.test pnpm --filter desktop run bundle
```

The remote portal receives no native IPC permissions. External HTTPS and mail links open in the system's default application. The window has its own cookie store. Federated providers that require an external browser need a desktop sign-in handoff before they can sign in to that cookie store.
