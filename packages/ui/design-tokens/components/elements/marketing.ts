import { token } from "../../token";
import { NOTO_SANS } from "../../foundations/typography/families";

/* The marketing site's own surface (apps/site): cream page, plum ink, yellow accent. Product
   screens never use these. One value in both schemes; the site draws its dark sections with the
   product's dark theme instead. */
export const MARKETING_TOKENS = {
  cream: token("color(display-p3 0.983 0.977 0.945)"),
  plum: token("color(display-p3 0.206 0.030 0.171)"),
  yellow: token("color(display-p3 0.966 0.793 0.269)"),
  yellowSoft: token("color(display-p3 0.993 0.958 0.817)"),
  yellowPale: token("color(display-p3 0.997 0.981 0.906)"),
  footerLine: token("color(display-p3 0.907 0.895 0.855)"),
  promo: token("color(display-p3 0.923 0.914 0.882)"),
  buttonOutline: token("color(display-p3 0.598 0.510 0.583)"),
  line: {
    plum: token("color(display-p3 0.206 0.030 0.171 / 0.150)"),
    subtle: token("color(display-p3 0.000 0.000 0.000 / 0.050)"),
  },
  /* Washes behind the template-category tags. */
  tint: {
    coral: token("color(display-p3 0.922 0.382 0.268 / 0.100)"),
    amber: token("color(display-p3 0.851 0.469 0.185 / 0.100)"),
    blue: token("color(display-p3 0.220 0.456 0.917 / 0.100)"),
    sky: token("color(display-p3 0.325 0.515 0.927 / 0.100)"),
    gray: token("color(display-p3 0.298 0.298 0.298 / 0.100)"),
    lavender: token("color(display-p3 0.837 0.828 0.983 / 0.400)"),
    purple: token("color(display-p3 0.578 0.113 0.595 / 0.100)"),
    yellow: token("color(display-p3 0.965 0.782 0.266 / 0.100)"),
  },
  shadow: {
    card: token(
      "0px 0px 1px color(display-p3 0.206 0.030 0.171 / 0.040), 0px 2px 6px color(display-p3 0.206 0.030 0.171 / 0.040), 0px 10px 20px color(display-p3 0.206 0.030 0.171 / 0.040)",
    ),
    soft: token("0px 0px 4px color(display-p3 0.000 0.000 0.000 / 0.060)"),
    raised: token("0px 1px 6px color(display-p3 0.000 0.000 0.000 / 0.080)"),
    float: token(
      "0px 40px 100px 0px color(display-p3 0.383 0.426 0.462 / 0.100), 0px 10px 30px 0px color(display-p3 0.383 0.426 0.462 / 0.040), 0px 4px 10px 0px color(display-p3 0.383 0.426 0.462 / 0.040)",
    ),
  },
  font: {
    display: token(NOTO_SANS),
    body: token(NOTO_SANS),
    ui: token(NOTO_SANS),
  },
};
