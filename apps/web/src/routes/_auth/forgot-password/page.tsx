import { createFileRoute } from "@tanstack/react-router";
import { ForgotPasswordCard } from "./_components/forgot-password-card";

function ForgotPasswordPage() {
  return <ForgotPasswordCard />;
}

export const Route = createFileRoute("/_auth/forgot-password/")({
  component: ForgotPasswordPage,
});
