import { useId } from "react";
import { View } from "@/components/ui/base/view";
import { Defs, LinearGradient, Path, Stop, Svg } from "react-native-svg";

type VerifiedBadgeVariant = "default" | "light" | "dark" | "gold";
type VerifiedBadgeSize = "sm" | "md" | "lg" | "xl";

/** The web icon scale (`--t-icon-size-*`) in points, so the badge matches @repo/ui's. */
const SIZES: Record<VerifiedBadgeSize, number> = { sm: 14, md: 16, lg: 20, xl: 24 };

// Path data, colourways and gradient copied from the web VerifiedBadge in @repo/ui (the same
// Figma artwork): React Native cannot import that package, so the marks are kept in step by hand.
// They are a fixed verification seal, not theme colours, so they ignore the colour scheme.
const SEAL_PATH =
  "M53.4778 15.9697C58.5112 6.47392 68.4948 0 80 0C91.5052 0 101.489 6.47391 106.522 15.9697C116.796 12.8143 128.433 15.296 136.569 23.4315C144.704 31.5669 147.186 43.2041 144.03 53.4778C153.526 58.5112 160 68.4948 160 80C160 91.5052 153.526 101.489 144.03 106.522C147.186 116.796 144.704 128.433 136.569 136.569C128.433 144.704 116.796 147.186 106.522 144.03C101.489 153.526 91.5052 160 80 160C68.4947 160 58.5112 153.526 53.4778 144.03C43.2041 147.186 31.5669 144.704 23.4314 136.569C15.2961 128.433 12.8144 116.796 15.9698 106.522C6.47392 101.489 0 91.5052 0 80C0 68.4948 6.47391 58.5112 15.9697 53.4778C12.8143 43.2041 15.296 31.5669 23.4314 23.4314C31.5669 15.296 43.2041 12.8143 53.4778 15.9697ZM118.1 59.9246C118.686 60.5104 118.686 61.4602 118.1 62.0459L70.7236 109.422C70.1378 110.008 69.1881 110.008 68.6023 109.422L42.4393 83.2591C41.8536 82.6734 41.8536 81.7236 42.4393 81.1378L50.9246 72.6525C51.5104 72.0668 52.4602 72.0668 53.0459 72.6525L68.6023 88.2089C69.1881 88.7947 70.1378 88.7947 70.7236 88.2089L107.493 51.4393C108.079 50.8536 109.029 50.8536 109.614 51.4393L118.1 59.9246Z";
const CHECK_PATH =
  "M118.1 62.0459C118.686 61.4602 118.686 60.5104 118.1 59.9246L109.614 51.4393C109.029 50.8536 108.079 50.8536 107.493 51.4393L70.7236 88.2089C70.1378 88.7947 69.1881 88.7947 68.6023 88.2089L53.0459 72.6525C52.4602 72.0668 51.5104 72.0668 50.9246 72.6525L42.4393 81.1378C41.8536 81.7236 41.8536 82.6734 42.4393 83.2591L68.6023 109.422C69.1881 110.008 70.1378 110.008 70.7236 109.422L118.1 62.0459Z";

const GOLD_STOPS = [
  ["0", "#FFD700"],
  ["0.2", "#9E8500"],
  ["0.4", "#FFF580"],
  ["0.6", "#FFDD24"],
  ["0.8", "#9E8500"],
  ["1", "#B39700"],
] as const;

/** A `null` seal is painted with the gold gradient. */
const FILLS: Record<VerifiedBadgeVariant, { seal: string | null; check: string }> = {
  default: { seal: "#0085FF", check: "#FFFFFF" },
  light: { seal: "#FFFFFF", check: "#0085FF" },
  dark: { seal: "#26272D", check: "#0085FF" },
  gold: { seal: null, check: "#000000" },
};

type Props = {
  variant?: VerifiedBadgeVariant;
  size?: VerifiedBadgeSize;
  /** The name read by a screen reader. */
  label?: string;
};

/** The seal with a check that marks a person or organisation as verified. */
export function VerifiedBadge({ variant = "default", size = "md", label = "Verified" }: Props) {
  const gradientId = `gold-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;
  const fills = FILLS[variant];
  const dimension = SIZES[size];

  return (
    <View accessible accessibilityRole="image" accessibilityLabel={label}>
      <Svg width={dimension} height={dimension} viewBox="0 0 160 160">
        {fills.seal === null ? (
          <Defs>
            <LinearGradient
              id={gradientId}
              x1="0"
              y1="0"
              x2="177.293"
              y2="22.2592"
              gradientUnits="userSpaceOnUse"
            >
              {GOLD_STOPS.map(([offset, colour]) => (
                <Stop key={offset} offset={offset} stopColor={colour} />
              ))}
            </LinearGradient>
          </Defs>
        ) : null}
        <Path d={SEAL_PATH} fill={fills.seal ?? `url(#${gradientId})`} fillRule="evenodd" />
        <Path d={CHECK_PATH} fill={fills.check} />
      </Svg>
    </View>
  );
}
