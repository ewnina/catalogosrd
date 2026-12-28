import { describe, expect, it } from "vitest";
import { isProtectedPath, loginRedirect } from "./session-gate";

describe("session gate (solo UX)", () => {
  it("protege /app y /platform y sus subrutas", () => {
    for (const p of ["/app", "/app/acme/dashboard", "/platform", "/platform/tenants"]) {
      expect(isProtectedPath(p), p).toBe(true);
    }
  });
  it("no protege rutas públicas ni prefijos parecidos", () => {
    for (const p of ["/", "/login", "/application", "/apple", "/p/mi-tienda", "/platformer"]) {
      expect(isProtectedPath(p), p).toBe(false);
    }
  });
  it("sin cookie redirige a login con next interno", () => {
    expect(loginRedirect("/app/acme/dashboard", false)).toBe("/login?next=%2Fapp%2Facme%2Fdashboard");
  });
  it("con cookie deja pasar; rutas públicas no redirigen", () => {
    expect(loginRedirect("/app/acme/dashboard", true)).toBeNull();
    expect(loginRedirect("/login", false)).toBeNull();
  });
});
