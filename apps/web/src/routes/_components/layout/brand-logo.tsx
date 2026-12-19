import { cx } from "@repo/ui/class-names";

const inLight = "[.dark_&]:slatepencil-d_none";
const inDark = "slatepencil-d_none [.dark_&]:slatepencil-d_block";

export function BrandLogo({
  className,
  priority = false,
}: {
  className?: string;
  priority?: boolean;
}) {
  const eager = priority ? ({ loading: "eager", fetchPriority: "high" } as const) : {};
  return (
    <>
      <img
        src="/brand/logo-lockup-light.svg"
        alt="Slatepencil"
        {...eager}
        className={cx(inLight, className)}
      />
      <img
        src="/brand/logo-lockup-dark.svg"
        alt=""
        aria-hidden="true"
        {...eager}
        className={cx(inDark, className)}
      />
    </>
  );
}
