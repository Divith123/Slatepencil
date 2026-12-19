import { type SVGProps } from "react";
const Svg = (props: SVGProps<SVGSVGElement>) => (
  <svg
    width={25}
    height={24}
    viewBox="0 0 25 24"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    {...props}
  >
    <g clipPath="url(#clip0_39321_100605)">
      <path
        d="M10.652 4.439C11.018 3.188 12.742 3.068 13.278 4.255L15.049 8.175C15.217 8.548 15.541 8.829 15.934 8.944L20.062 10.152C21.312 10.518 21.433 12.242 20.245 12.778L16.326 14.549C15.952 14.717 15.671 15.041 15.556 15.434L14.348 19.562C13.983 20.812 12.258 20.933 11.722 19.745L9.952 15.826C9.783 15.452 9.46 15.171 9.067 15.056L4.939 13.848C3.688 13.483 3.568 11.759 4.755 11.222L8.675 9.452C9.048 9.283 9.329 8.96 9.444 8.567L10.652 4.439Z"
        fill="inherit"
        stroke="currentColor"
        strokeWidth={1.5}
      />
    </g>
    <defs>
      <clipPath id="clip0_39321_100605">
        <rect
          width={20.6124}
          height={20.6124}
          fill="white"
          transform="translate(1.5 2.43799) rotate(-4)"
        />
      </clipPath>
    </defs>
  </svg>
);
export default Svg;
