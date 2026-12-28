import { describe, expect, it, vi } from "vitest";
import http from "node:http";
import { EventEmitter } from "node:events";
import type { AddressInfo } from "node:net";
import { installGracefulShutdown } from "../../serve/shutdown.mjs";

// El parche de listen es global al módulo http: se instala una sola vez para el archivo.
const proc = new EventEmitter() as unknown as Pick<NodeJS.Process, "on"> & EventEmitter;
const exit = vi.fn();
const logs: string[] = [];
const { servers } = installGracefulShutdown({
  http,
  proc,
  graceMs: 2000,
  log: (m) => logs.push(m),
  exit,
});

describe("cierre ordenado de la web", () => {
  it("termina la petición en curso antes de salir con 0 y rechaza conexiones nuevas", async () => {
    let release!: () => void;
    const gate = new Promise<void>((r) => (release = r));
    const server = http.createServer(async (_req, res) => {
      await gate;
      res.end("ok");
    });
    await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
    expect(servers.has(server)).toBe(true);
    const port = (server.address() as AddressInfo).port;

    const inflight = fetch(`http://127.0.0.1:${port}/`).then((r) => r.text());
    await new Promise((r) => setTimeout(r, 100));
    proc.emit("SIGTERM");
    await new Promise((r) => setTimeout(r, 100));
    expect(exit).not.toHaveBeenCalled(); // sigue drenando

    await expect(fetch(`http://127.0.0.1:${port}/`)).rejects.toThrow(); // ya no acepta

    release();
    expect(await inflight).toBe("ok");
    await vi.waitFor(() => expect(exit).toHaveBeenCalledWith(0));
    expect(logs.join("\n")).toContain("web detenido");
  });
});
