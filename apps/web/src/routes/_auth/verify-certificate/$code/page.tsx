import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { CheckCertificate } from "../_components/check-certificate";

/** The address printed on a certificate and in its QR code: the check, done at once. */
async function VerifyCertificateCodePage({ params }: { params: Promise<{ code: string }> }) {
  const { code } = await params;
  return <CheckCertificate code={decodeURIComponent(code)} />;
}

export const Route = createFileRoute("/_auth/verify-certificate/$code/")({
  loader: ({ params }) => loadPage(VerifyCertificateCodePage, { params }),
  component: PageOutput,
});
