import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";

const SRC = path.resolve(__dirname, "..");

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const full = path.join(dir, name);
    return statSync(full).isDirectory() ? files(full) : [full];
  });
}
const sources = files(SRC).filter((f) => /\.(ts|tsx)$/.test(f) && !f.endsWith(".test.ts"));
const read = (f: string) => readFileSync(f, "utf8");

describe("fronteras del frontend (CLAUDE.md: Next no es un segundo backend)", () => {
  it("ningún componente de cliente importa código de servidor", () => {
    const offenders = sources.filter((f) => /^\s*["']use client["']/m.test(read(f)) && /from\s+["']@\/server\//.test(read(f)));
    expect(offenders).toEqual([]);
  });

  it("no hay acceso directo a base de datos ni ORM", () => {
    const banned = /from\s+["'](pg|postgres|@prisma\/client|prisma|mysql2?|mongodb|drizzle-orm[^"']*|sqlx|redis|ioredis)["']/;
    expect(sources.filter((f) => banned.test(read(f)))).toEqual([]);
  });

  it("no se usan variables NEXT_PUBLIC con aspecto de secreto", () => {
    const secretish = /NEXT_PUBLIC_[A-Z_]*(SECRET|TOKEN|PASSWORD|KEY|DATABASE|REDIS)/;
    expect(sources.filter((f) => secretish.test(read(f)))).toEqual([]);
  });

  it("el BFF no reenvía a hosts tomados de la petición", () => {
    const code = read(path.join(SRC, "server/bff/forward.ts"));
    expect(code).not.toMatch(/request\.headers\.get\(["']host["']\)/i);
    expect(code).toContain("options.upstream");
  });
});
