import { type SVGProps } from "react";
const Svg = (props: SVGProps<SVGSVGElement>) => (
  <svg
    width={24}
    height={24}
    viewBox="0 0 24 24"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    {...props}
  >
    <rect width={24} height={24} rx={3} fill="none" />
    <g clipPath="url(#clip0_36855_127302)">
      <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="none" />
      <path
        d="M4.93 4.976L8.671 4.715L10.869 9.26L8.629 10.826C9.772 12.787 11.531 14.316 13.632 15.175L14.871 12.739L19.678 14.283L19.94 18.023C19.974 18.52 19.811 19.009 19.484 19.384C19.158 19.76 18.696 19.99 18.2 20.025C14.537 20.058 10.987 18.75 8.222 16.346C5.457 13.942 3.668 10.61 3.191 6.977C3.156 6.481 3.32 5.992 3.646 5.616C3.972 5.241 4.434 5.011 4.93 4.976Z"
        fill="inherit"
        stroke="currentColor"
        strokeWidth={1.49625}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </g>
    <defs>
      <clipPath id="clip0_36855_127302">
        <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="white" />
      </clipPath>
    </defs>
  </svg>
);
export default Svg;
