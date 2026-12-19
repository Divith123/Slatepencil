import type { ReactNode } from "react";

import { authClient } from "@/lib/auth/client";
import { BrandIcon } from "../brand/brand-icon";
import { Button, Separator, Text, useToast } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

const BRAND_LABEL = { google: "Google", microsoft: "Microsoft" } as const;
type SsoBrand = keyof typeof BRAND_LABEL;

/** Every supported provider, in the order they appear on the auth cards. */
const SOCIAL_BRANDS: readonly SsoBrand[] = ["google", "microsoft"] as const;

/** One provider's place: the full row when stacked, an equal share of the row when icons only. */
function slotClass(iconOnly?: boolean): string {
  return iconOnly
    ? "slatepencil-pos_relative slatepencil-flex_1 slatepencil-min-w_0px"
    : "slatepencil-pos_relative slatepencil-w_100%";
}

function SsoAuthButton({
  brand,
  iconOnly,
  showError,
}: {
  brand: SsoBrand;
  iconOnly?: boolean;
  showError: (message: string) => void;
}) {
  const [pending, runBusy] = useBusy();
  const label = BRAND_LABEL[brand];

  async function handleSignIn() {
    await runBusy(async () => {
      try {
        const { data, error } = await authClient.signIn.social({
          provider: brand,
          callbackURL: "/dashboard",
        });
        if (error) {
          showError(
            error.code === "PROVIDER_NOT_FOUND"
              ? `${label} sign-in isn't connected on this server yet.`
              : `We couldn't start ${label} sign-in. Try again.`,
          );
          return;
        }
        if (data?.url) window.location.href = data.url;
      } catch {
        showError("We couldn't reach Slatepencil. Try again.");
      }
    });
  }

  return (
    <div className={slotClass(iconOnly)}>
      <Button
        type="button"
        width="full"
        loading={pending}
        aria-label={iconOnly ? `Continue with ${label}` : undefined}
        startIcon={<BrandIcon brand={brand} size={iconOnly ? 20 : 16} />}
        onClick={handleSignIn}
      >
        {iconOnly ? null : `Continue with ${label}`}
      </Button>
    </div>
  );
}

/** Shared id: a retry updates the running toast instead of stacking a second one. */
const SSO_ERROR_ID = "sso-error";

/**
 * The provider buttons, with an optional extra option such as SSO after them. Stacked by default;
 * `iconOnly` puts the logos alone in one row, and `afterBrands` is then expected to be a logo too.
 */
export function SocialProviderButtons({
  afterBrands,
  iconOnly,
}: {
  afterBrands?: ReactNode;
  iconOnly?: boolean;
}) {
  const { enqueueToast } = useToast();

  return (
    <div
      className={
        iconOnly
          ? "slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_row slatepencil-gap_3"
          : "slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_3"
      }
    >
      {SOCIAL_BRANDS.map((brand) => (
        <SsoAuthButton
          key={brand}
          brand={brand}
          iconOnly={iconOnly}
          showError={(content) =>
            enqueueToast({ variant: "error", children: content, dedupeKey: SSO_ERROR_ID })
          }
        />
      ))}
      {afterBrands ? <div className={slotClass(iconOnly)}>{afterBrands}</div> : null}
    </div>
  );
}

export function OrDivider({ label = "or" }: { label?: string }) {
  return (
    <div
      className={
        "slatepencil-mt_4 slatepencil-mb_4 slatepencil-d_flex slatepencil-ai_center slatepencil-gap_4"
      }
    >
      <Separator orientation="horizontal" className={"slatepencil-min-w_0px slatepencil-flex_1"} />
      <Text color="tertiary" className={"slatepencil-flex-sh_0"}>
        {label}
      </Text>
      <Separator orientation="horizontal" className={"slatepencil-min-w_0px slatepencil-flex_1"} />
    </div>
  );
}

/** The social row shown above a form: the provider buttons, then the "or" divider. */
export function SocialAuthRow({ afterBrands }: { afterBrands?: ReactNode }) {
  return (
    <>
      <SocialProviderButtons afterBrands={afterBrands} />
      <OrDivider />
    </>
  );
}
