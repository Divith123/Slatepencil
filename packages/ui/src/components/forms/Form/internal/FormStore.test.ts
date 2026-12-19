import { describe, expect, test } from "vitest";
import { FormStore } from "./FormStore";

describe("the form store", () => {
  test("fills starting values without telling subscribers, which may be mid-render", () => {
    const store = new FormStore();
    let told = 0;
    store.subscribe(() => told++);
    const first = store.getSnapshot();

    store.init({ name: "Asha" });
    store.seed("email", "");
    store.seed("name", "ignored, already there");

    expect(told).toBe(0);
    expect(store.getSnapshot()).not.toBe(first);
    expect(store.getFieldsValue()).toEqual({ name: "Asha", email: "" });
  });

  test("tells subscribers about every real change", () => {
    const store = new FormStore();
    let told = 0;
    store.subscribe(() => told++);
    store.setValue("name", "Ravi");
    store.setValues({ email: "ravi@example.test" });
    expect(told).toBe(2);
    expect(store.getFieldValue("name")).toBe("Ravi");
  });

  test("takes initial values once", () => {
    const store = new FormStore();
    store.init({ name: "First" });
    store.init({ name: "Second" });
    expect(store.getFieldValue("name")).toBe("First");
  });
});
