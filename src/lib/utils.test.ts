import { describe, expect, it } from "vitest";

import { cn } from "./utils";

describe("cn", () => {
  it("合并类名并去除冲突项", () => {
    expect(cn("px-2", "px-4")).toBe("px-4");
  });
});
