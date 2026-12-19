import { createFileRoute } from "@tanstack/react-router";

import { Suspense } from "react";
import { VerifyCard } from "./_components/verify-card";

function VerifyPage() {
  return (
    <Suspense
      fallback={
        <div className={"slatepencil-h_420px slatepencil-w_400px slatepencil-max-w_100%"} />
      }
    >
      <VerifyCard />
    </Suspense>
  );
}

export const Route = createFileRoute("/_auth/verify/")({
  component: VerifyPage,
});
