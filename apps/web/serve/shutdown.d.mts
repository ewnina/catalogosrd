import type * as http from "node:http";
export function installGracefulShutdown(opts: {
  http: typeof http;
  proc?: Pick<NodeJS.Process, "on">;
  graceMs?: number;
  log?: (m: string) => void;
  exit?: (code: number) => void;
}): { shutdown: (signal: string) => void; servers: Set<http.Server> };
