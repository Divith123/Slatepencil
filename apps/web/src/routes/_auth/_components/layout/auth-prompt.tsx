import type { MouseEvent } from "react";
import { useRouter } from "@/lib/nav";

import { Link, Text } from "@repo/ui";

export function AuthPrompt({
  prompt,
  actionLabel,
  href,
}: {
  prompt?: string;
  actionLabel: string;
  href: string;
}) {
  const router = useRouter();

  return (
    <Text color="secondary" className={"slatepencil-d_block slatepencil-ta_center"}>
      {prompt ? `${prompt} ` : null}
      <Link
        href={href}
        underline="always"
        onClick={(event: MouseEvent<HTMLAnchorElement>) => {
          event.preventDefault();
          router.push(href);
        }}
      >
        {actionLabel}
      </Link>
    </Text>
  );
}
