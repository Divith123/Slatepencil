import { createFileRoute } from "@tanstack/react-router";

import { Suspense } from "react";
import { ResetPasswordCard } from "./_components/reset-password-card";

function ResetPasswordPage() {
  return (
    <Suspense
      fallback={
        <div className={"slatepencil-h_420px slatepencil-w_520px slatepencil-max-w_92vw"} />
      }
    >
      <ResetPasswordCard />
    </Suspense>
  );
}

export const Route = createFileRoute("/_auth/reset-password/")({
  component: ResetPasswordPage,
});
