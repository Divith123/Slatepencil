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
    <g clipPath="url(#clip0_39400_7686)">
      <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="none" />
      <path d="M3.256 7.913L8.671 4.715L14.479 7.128L19.894 3.93L20.744 16.088L15.329 19.286L9.522 16.872L4.106 20.07L3.256 7.913Z" />
      <path d="M8.671 4.715L9.522 16.872L8.671 4.715Z" fill="#E8EFFD" />
      <path d="M14.479 7.128L15.329 19.286L14.479 7.128Z" fill="#E8EFFD" />
      <path
        d="M8.671 4.715L3.256 7.913L4.106 20.07L9.522 16.872M8.671 4.715L14.479 7.128M8.671 4.715L9.522 16.872M14.479 7.128L19.894 3.93L20.744 16.088L15.329 19.286M14.479 7.128L15.329 19.286M15.329 19.286L9.522 16.872"
        stroke="currentColor"
        strokeWidth={1.49625}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </g>
    <defs>
      <clipPath id="clip0_39400_7686">
        <rect x={0.75} y={0.75} width={22.5} height={22.5} rx={2.25} fill="white" />
      </clipPath>
    </defs>
  </svg>
);
export default Svg;
