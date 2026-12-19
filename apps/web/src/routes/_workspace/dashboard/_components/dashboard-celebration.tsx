import { useEffect, useRef, useState } from "react";
import { useCelebration } from "@repo/ui/utilities";
import { takeOnboardingCelebration } from "@/lib/ui/onboarding-celebration";

export function DashboardCelebration({
  userId,
  workspaceId,
}: {
  userId: string;
  workspaceId: string;
}) {
  const source = useRef<HTMLDivElement>(null);
  const identity = `${userId}:${workspaceId}`;
  const [celebrating, setCelebrating] = useState<string | null>(null);
  useEffect(() => {
    if (takeOnboardingCelebration(userId, workspaceId)) setCelebrating(identity);
  }, [userId, workspaceId, identity]);
  useCelebration(source, celebrating === identity ? "confetti" : null);
  return <div ref={source} aria-hidden />;
}
