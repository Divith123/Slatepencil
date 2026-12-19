import { type SVGProps } from "react";
const Svg = (props: SVGProps<SVGSVGElement>) => (
  <svg
    xmlns="http://www.w3.org/2000/svg"
    width={800}
    height={636.363}
    fill="none"
    viewBox="0 0 800 636.363"
    {...props}
  >
    <path
      fill="url(#gmail-side-gradient)"
      d="M627.272 81.819h172.727v499.999c0 30.123 -24.423 54.545 -54.545 54.545h-90.909a27.273 27.273 0 0 1 -27.273 -27.273z"
    />
    <path
      fill="#FC413D"
      d="M172.728 81.819H0.001v499.999c0 30.123 24.422 54.545 54.545 54.545h90.909a27.273 27.273 0 0 0 27.273 -27.273z"
    />
    <path
      fill="url(#gmail-fold-gradient)"
      d="M141.937 20.256C105.423 -10.435 50.946 -5.717 20.255 30.797 -10.435 67.306 -5.717 121.783 30.796 152.478l345.808 290.677a36.364 36.364 0 0 0 46.796 0l345.808 -290.681c36.509 -30.691 41.227 -85.168 10.536 -121.682 -30.691 -36.509 -85.168 -41.227 -121.677 -10.536L400 237.182z"
    />
    <defs>
      <linearGradient
        id="gmail-side-gradient"
        x1={165}
        x2={165}
        y1={44}
        y2={166}
        gradientUnits="userSpaceOnUse"
        gradientTransform="matrix(4.54544 0 0 4.54544 -36.363 -118.18)"
      >
        <stop stopColor="#60D673" />
        <stop offset={0.17} stopColor="#42C868" />
        <stop offset={0.39} stopColor="#0EBC5F" />
        <stop offset={0.62} stopColor="#00A9BB" />
        <stop offset={0.86} stopColor="#3C90FF" />
        <stop offset={1} stopColor="#3186FF" />
      </linearGradient>
      <linearGradient
        id="gmail-fold-gradient"
        x1={8}
        x2={184}
        y1={46.13}
        y2={46.13}
        gradientUnits="userSpaceOnUse"
        gradientTransform="matrix(4.54544 0 0 4.54544 -36.363 -118.18)"
      >
        <stop offset={0.08} stopColor="#FF63A0" />
        <stop offset={0.3} stopColor="#FC413D" />
        <stop offset={0.5} stopColor="#FC413D" />
        <stop offset={0.65} stopColor="#FC413D" />
        <stop offset={0.72} stopColor="#FC5C30" />
        <stop offset={0.86} stopColor="#FEB10C" />
        <stop offset={0.91} stopColor="#FEC700" />
        <stop offset={0.96} stopColor="#FFDB0F" />
      </linearGradient>
    </defs>
  </svg>
);
export default Svg;
