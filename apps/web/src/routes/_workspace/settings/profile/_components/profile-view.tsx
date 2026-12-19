import { useState } from "react";
import { PageContent } from "@repo/ui";

import type { Profile } from "../_lib/types";
import {
  PictureSection,
  NameSection,
  EmailSection,
  TwoFactorSection,
  PasswordSection,
} from "./profile-account";
import { DevicesSection, DangerSection } from "./profile-security";

/**
 * What a person keeps on their own account: their picture, name, email address, the way in when
 * a password is lost, the devices they are signed in on, and the way to close it all. None of it
 * concerns any institution, so it is the same whichever one they are working in.
 */
export function ProfileView({ initial }: { initial: Profile }) {
  const [profile, setProfile] = useState(initial);

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
      }
    >
      <PageContent>
        <PictureSection
          profile={profile}
          onSaved={(image) => setProfile((now) => ({ ...now, image }))}
        />
        <NameSection
          profile={profile}
          onSaved={(name) => setProfile((now) => ({ ...now, name }))}
        />
        <EmailSection
          profile={profile}
          onSaved={(email) => setProfile((now) => ({ ...now, email }))}
        />
        <TwoFactorSection enabled={profile.twoFactorEnabled} />
        <PasswordSection profile={profile} />
        <DevicesSection />
        <DangerSection profile={profile} />
      </PageContent>
    </div>
  );
}
