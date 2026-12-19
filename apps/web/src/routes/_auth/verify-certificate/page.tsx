import { createFileRoute } from "@tanstack/react-router";
import { CheckCertificate } from "./_components/check-certificate";

/** Anyone handed a certificate types its code here to check it. No sign-in. */
function VerifyCertificatePage() {
  return <CheckCertificate code={null} />;
}

export const Route = createFileRoute("/_auth/verify-certificate/")({
  component: VerifyCertificatePage,
});
