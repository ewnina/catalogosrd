// Punto de entrada de la imagen web: instala el cierre ordenado y arranca el server.js standalone de Next.
import http from "node:http";
import { installGracefulShutdown } from "./shutdown.mjs";

const secs = Number(process.env.SHUTDOWN_GRACE_SECS ?? 10);
installGracefulShutdown({ http, graceMs: (Number.isFinite(secs) && secs > 0 ? secs : 10) * 1000 });
await import("./server.js");
