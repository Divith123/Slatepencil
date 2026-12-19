import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { Screen } from "./_components/layout/screen";
import { AuthBackdrop } from "./_components/layout/auth-backdrop";

/** Every auth screen is the form, centred on the shape backdrop. */
function AuthLayout({ children }: { children: ReactNode }) {
  return <Screen backdrop={<AuthBackdrop />}>{children}</Screen>;
}

export const Route = createFileRoute("/_auth")({
  component: () => (
    <AuthLayout>
      <Outlet />
    </AuthLayout>
  ),
});
