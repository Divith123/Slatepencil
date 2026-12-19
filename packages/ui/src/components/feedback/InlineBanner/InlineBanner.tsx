"use client";

import { Banner } from "../Banner/Banner";

import { InlineBannerComponent } from "./internal/InlineBannerComponent";

export const InlineBanner = Object.assign(InlineBannerComponent, {
  Action: Banner.Action,
});
