import { describe, expect, it } from "vitest";

import {
  currencyExponent,
  currencySymbol,
  formatMoney,
  parseMinorUnits,
  parseMoney,
  receiptLabel,
  toInputValue,
} from "./money.js";

describe("currencyExponent", () => {
  it("knows how many decimals a currency has", () => {
    expect(currencyExponent("USD")).toBe(2);
    expect(currencyExponent("INR")).toBe(2);
    expect(currencyExponent("JPY")).toBe(0);
    expect(currencyExponent("KWD")).toBe(3);
  });

  it("assumes two for a code it does not know", () => {
    expect(currencyExponent("???")).toBe(2);
    expect(currencyExponent("NOPE")).toBe(2);
  });
});

describe("formatMoney", () => {
  it("writes the amount with the currency's symbol and decimals", () => {
    expect(formatMoney(150050, "USD")).toBe("$1,500.50");
    expect(formatMoney(0, "USD")).toBe("$0.00");
    expect(formatMoney(5000, "JPY")).toMatch(/5,000$/);
  });

  it("groups rupees the Indian way", () => {
    expect(formatMoney(10000000, "INR")).toBe("₹1,00,000.00");
    expect(formatMoney(150050, "INR")).toBe("₹1,500.50");
  });

  it("uses the decimals of the dinar", () => {
    expect(formatMoney(1500, "KWD")).toContain("1.500");
  });

  it("does not fail on a code it does not know", () => {
    expect(formatMoney(1234, "XXQ")).toContain("12.34");
  });
});

describe("currencySymbol", () => {
  it("gives the sign a person would write", () => {
    expect(currencySymbol("USD")).toBe("$");
    expect(currencySymbol("INR")).toBe("₹");
    expect(currencySymbol("EUR")).toBe("€");
  });
});

describe("toInputValue", () => {
  it("drops decimals that add nothing", () => {
    expect(toInputValue(150000, "USD")).toBe("1500");
    expect(toInputValue(150050, "USD")).toBe("1500.5");
    expect(toInputValue(150055, "USD")).toBe("1500.55");
    expect(toInputValue(0, "USD")).toBe("0");
    expect(toInputValue(5000, "JPY")).toBe("5000");
  });
});

describe("parseMoney", () => {
  it("reads whole and decimal amounts into minor units", () => {
    expect(parseMoney("1500", "USD")).toBe(150000);
    expect(parseMoney("1500.5", "USD")).toBe(150050);
    expect(parseMoney("1,500.50", "USD")).toBe(150050);
    expect(parseMoney(" 0.07 ", "USD")).toBe(7);
    expect(parseMoney("1500.", "USD")).toBe(150000);
    expect(parseMoney("1500", "JPY")).toBe(1500);
    expect(parseMoney("1,00,000", "INR")).toBe(10000000);
  });

  it("does not lose a cent to floating point", () => {
    expect(parseMoney("19.99", "USD")).toBe(1999);
    expect(parseMoney("1.15", "USD")).toBe(115);
  });

  it("refuses what is not an amount", () => {
    expect(parseMoney("", "USD")).toBeNull();
    expect(parseMoney("abc", "USD")).toBeNull();
    expect(parseMoney("-5", "USD")).toBeNull();
    expect(parseMoney("1.234", "USD")).toBeNull();
    expect(parseMoney("1.5", "JPY")).toBeNull();
    expect(parseMoney("1e5", "USD")).toBeNull();
  });
});

describe("parseMinorUnits", () => {
  it("reads plain and grouped amounts", () => {
    expect(parseMinorUnits("1500", "INR")).toBe(150000);
    expect(parseMinorUnits("1,500.50", "USD")).toBe(150050);
    expect(parseMinorUnits(" 1500.5 ", "USD")).toBe(150050);
    expect(parseMinorUnits("1,00,000", "INR")).toBe(10000000);
  });

  it("ignores a currency sign or code in front", () => {
    expect(parseMinorUnits("₹ 1,500", "INR")).toBe(150000);
    expect(parseMinorUnits("$1500.25", "USD")).toBe(150025);
    expect(parseMinorUnits("INR 2000", "INR")).toBe(200000);
  });

  it("uses the decimals the currency has", () => {
    expect(parseMinorUnits("1500", "JPY")).toBe(1500);
    expect(parseMinorUnits("1500.5", "JPY")).toBeUndefined();
    expect(parseMinorUnits("1.234", "KWD")).toBe(1234);
    expect(parseMinorUnits("1.2345", "KWD")).toBeUndefined();
  });

  it("refuses what is not an amount", () => {
    for (const bad of ["", "abc", "-5", "12abc", "1.2.3", "1e5", "--"]) {
      expect(parseMinorUnits(bad, "USD")).toBeUndefined();
    }
  });

  it("refuses more than can be stored exactly", () => {
    expect(parseMinorUnits("99999999999999999999", "USD")).toBeUndefined();
  });
});

describe("receiptLabel", () => {
  it("pads the number the way the printed receipt does", () => {
    expect(receiptLabel(7)).toBe("R-0007");
    expect(receiptLabel(1234)).toBe("R-1234");
    expect(receiptLabel(123456)).toBe("R-123456");
  });
});
