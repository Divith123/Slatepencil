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
    <path d="M7.847 4.191L4.106 3.93L3.06 18.893L6.8 19.155" fill="inherit" />
    <path d="M17.199 4.845L20.94 5.107L19.893 20.07L16.153 19.809" fill="inherit" />
    <path d="M7.997 15.479L8.007 15.48L7.997 15.479Z" fill="#E8EFFD" />
    <path d="M11.738 15.741L11.748 15.742L11.738 15.741Z" fill="#E8EFFD" />
    <path d="M15.479 16.002L15.488 16.003L15.479 16.002Z" fill="#E8EFFD" />
    <path
      d="M7.847 4.191L4.106 3.93L3.06 18.893L6.8 19.155M17.199 4.845L20.94 5.107L19.893 20.07L16.153 19.809M7.997 15.479L8.007 15.48M11.738 15.741L11.748 15.742M15.479 16.002L15.488 16.003"
      stroke="currentColor"
      strokeWidth={1.49625}
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);
export default Svg;
