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
    <g clipPath="url(#clip0_36855_127272)">
      <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="none" />
      <path d="M3.757 18.675L6.554 18.969L3.757 18.675Z" fill="#E8EFFD" />
      <path d="M13.081 19.655L19.608 20.341L13.081 19.655Z" fill="#E8EFFD" />
      <path d="M6.95 14.297L13.383 14.973L6.95 14.297Z" fill="#E8EFFD" />
      <path d="M10.88 6.51L14.945 19.852L10.88 6.51Z" fill="#E8EFFD" />
      <path d="M4.69 18.773L11.852 4.443L13.716 4.639L18.675 20.243" fill="none" />
      <path
        d="M3.757 18.675L6.554 18.969M13.081 19.655L19.608 20.341M6.95 14.297L13.383 14.973M10.88 6.51L14.945 19.852M4.69 18.773L11.852 4.443L13.716 4.639L18.675 20.243"
        stroke="currentColor"
        strokeWidth={1.49625}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </g>
    <defs>
      <clipPath id="clip0_36855_127272">
        <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="white" />
      </clipPath>
    </defs>
  </svg>
);
export default Svg;
