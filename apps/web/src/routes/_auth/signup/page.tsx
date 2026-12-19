import { createFileRoute } from "@tanstack/react-router";
import { SignUpCard } from "./_components/sign-up-card";

function SignUpPage() {
  return <SignUpCard />;
}

export const Route = createFileRoute("/_auth/signup/")({
  component: SignUpPage,
});
