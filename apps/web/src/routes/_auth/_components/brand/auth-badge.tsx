/**
 * The Slatepencil logo on the top edge of every auth card. It is decoration, so assistive technology
 * skips it. `AuthContent` centres it on the card edge and pads the card below its lower half.
 */
export function AuthBadge() {
  return (
    <div
      aria-hidden="true"
      className={
        "slatepencil-w_104px slatepencil-h_104px slatepencil-flex-sh_0 slatepencil-ov_hidden slatepencil-bdr_50% slatepencil-p_2 slatepencil-border-style_solid slatepencil-bd-w_4px slatepencil-bd-c_background.primary slatepencil-bg-c_background.secondary slatepencil-bx-sh_light"
      }
    >
      <img
        src="/auth-badge.webp"
        alt=""
        width={224}
        height={224}
        className={
          "slatepencil-d_block slatepencil-w_100% slatepencil-h_100% slatepencil-obj-f_contain"
        }
        loading="eager"
        fetchPriority="high"
      />
    </div>
  );
}
