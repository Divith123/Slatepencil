import { QueryClientProvider } from "@tanstack/react-query";
import { Slot } from "expo-router";
import * as SplashScreen from "expo-splash-screen";
import { useEffect, useState } from "react";

import { BlockingNotice } from "@/components/auth/blocking-notice";
import { SignIn } from "@/components/auth/sign-in";
import { TabBar } from "@/components/layout/tab-bar";
import { SplashScreen as BrandSplash } from "@/components/splash/splash-screen";
import { View } from "@/components/ui/base/view";
import { useAppFonts } from "@/hooks/use-app-fonts";
import { AppIntlProvider } from "@/locale/provider";
import { OWNER_TABS } from "@/navigation/tabs";
import { queryClient } from "@/query/client";
import { SessionProvider, useSession } from "@/session/session";
import { usePalette } from "@/theme/use-palette";

SplashScreen.preventAutoHideAsync();

/** Protected screens are only drawn for a signed-in person whose encrypted storage opened. The tab
 *  bar and the screens are navigation, not authorization: the server decides what a role may see. */
function Gate() {
  const session = useSession();
  const palette = usePalette();
  switch (session.state.status) {
    case "loading":
      return null;
    case "secure-storage-unavailable":
      return (
        <BlockingNotice
          title="Secure storage is not available"
          body="This build of Slatepencil cannot protect your data on this device, so it will not store or show it. Install the current release from the store."
        />
      );
    case "signed-out":
      return <SignIn />;
    case "no-institution":
      return (
        <BlockingNotice
          title="No institution yet"
          body="Your account does not belong to an institution. Finish setting one up on the web, then sign in again."
          action={{ label: "Sign out", onPress: () => void session.signOut() }}
        />
      );
    case "ready":
      return (
        <View style={{ flex: 1, backgroundColor: palette.background }}>
          <View style={{ flex: 1 }}>
            <Slot />
          </View>
          <TabBar tabs={OWNER_TABS} />
        </View>
      );
  }
}

export default function RootLayout() {
  const ready = useAppFonts();
  const [splashDone, setSplashDone] = useState(false);

  // The native splash holds until the fonts are in, then the brand splash fades out over the app.
  useEffect(() => {
    if (ready) SplashScreen.hideAsync();
  }, [ready]);

  if (!ready) return null;

  return (
    <QueryClientProvider client={queryClient}>
      <AppIntlProvider>
        <SessionProvider>
          <Gate />
          {!splashDone && <BrandSplash onHidden={() => setSplashDone(true)} />}
        </SessionProvider>
      </AppIntlProvider>
    </QueryClientProvider>
  );
}
