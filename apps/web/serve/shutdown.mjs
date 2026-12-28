// Cierre ordenado para el server.js standalone de Next, que no maneja SIGTERM (Node sale con 143 sin drenar).
// Registra los http.Server que se ponen a escuchar; ante SIGTERM/SIGINT deja de aceptar conexiones, espera a que
// terminen las peticiones en curso y sale con 0. Si la gracia vence, corta las conexiones restantes y sale con 1.
// No loguea datos de peticiones.

export function installGracefulShutdown({
  http,
  proc = process,
  graceMs = 10_000,
  log = (m) => console.log(m),
  exit = (code) => process.exit(code),
}) {
  const servers = new Set();
  const origListen = http.Server.prototype.listen;
  http.Server.prototype.listen = function (...args) {
    servers.add(this);
    return origListen.apply(this, args);
  };

  let stopping = false;
  const shutdown = (signal) => {
    if (stopping) return;
    stopping = true;
    log(`web: ${signal} recibido, drenando peticiones (gracia ${Math.round(graceMs / 1000)}s)`);
    const timer = setTimeout(() => {
      log("web: gracia vencida, se cortan las conexiones restantes");
      for (const s of servers) s.closeAllConnections();
      exit(1);
    }, graceMs);
    timer.unref();
    // Una conexión keep-alive pasa a inactiva cuando termina su petición en curso; hay que cerrarla entonces.
    const sweep = setInterval(() => servers.forEach((s) => s.closeIdleConnections()), 100);
    sweep.unref();
    Promise.all(
      [...servers].map(
        (s) =>
          new Promise((resolve) => {
            s.close(() => resolve());
            s.closeIdleConnections();
          }),
      ),
    ).then(() => {
      clearTimeout(timer);
      clearInterval(sweep);
      log("web detenido");
      exit(0);
    });
  };
  proc.on("SIGTERM", () => shutdown("SIGTERM"));
  proc.on("SIGINT", () => shutdown("SIGINT"));
  return { shutdown, servers };
}
