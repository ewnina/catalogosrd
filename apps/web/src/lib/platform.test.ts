import { describe, expect, it } from "vitest";
import { PLATFORM_NAME } from "./platform";

describe("platform", () => {
  it("expone el nombre estable de la plataforma", () => {
    expect(PLATFORM_NAME).toBe("catalog-platform");
  });
});
