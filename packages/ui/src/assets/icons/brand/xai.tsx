import { type SVGProps } from "react";
const Svg = (props: SVGProps<SVGSVGElement>) => (
  <svg width={24} height={24} viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" {...props}>
    <path
      d="M12.458 15.604L26.153 35H20.066L6.371 15.604H12.458ZM12.452 26.376L15.497 30.691L12.455 35H6.364L12.452 26.376ZM33.636 7.157V35H28.647V14.224L33.636 7.157ZM33.636 5L20.066 24.221L17.021 19.907L27.545 5H33.636Z"
      fill="currentColor"
    />
  </svg>
);
export default Svg;
