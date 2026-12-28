import { describe, expect, it } from "vitest";
import { upstreamUrl } from "./env";

describe("upstreamUrl", () => {
  it("normaliza a origen", () => {
    expect(upstreamUrl({ INTERNAL_API_URL: "http://api.internal:8080/" })).toBe("http://api.internal:8080");
  });
  it.each([
    [undefined, "Falta"],
    ["no-es-url", "válida"],
    ["ftp://api", "http o https"],
    ["http://u:p@api:8080", "credenciales"],
    ["http://api:8080/api/v1", "solo origen"],
    ["http://api:8080/?x=1", "solo origen"],
  ])("rechaza %j", (value, msg) => {
    expect(() => upstreamUrl({ INTERNAL_API_URL: value })).toThrow(msg);
  });
  it("los errores no revelan la URL (puede traer credenciales)", () => {
    try {
      upstreamUrl({ INTERNAL_API_URL: "http://user:s3cret@api:8080" });
    } catch (e) {
      expect(String(e)).not.toContain("s3cret");
    }
  });
});
