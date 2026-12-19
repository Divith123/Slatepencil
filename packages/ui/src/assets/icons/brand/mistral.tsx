import { type SVGProps } from "react";
const Svg = (props: SVGProps<SVGSVGElement>) => (
  <svg width={24} height={24} viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" {...props}>
    <path
      d="M8.928 8.881H13.357V13.309H17.786V17.738H17.784H22.215V13.309H26.642V8.881H31.072V26.595H35.5V31.024H22.214V26.596H17.786V22.167H13.356V26.595L17.786 26.596V31.024H4.5V26.595H8.928V8.881ZM22.214 26.596H26.642V22.167H22.215V26.596H22.214Z"
      fill="#FF7000"
    />
  </svg>
);
export default Svg;
