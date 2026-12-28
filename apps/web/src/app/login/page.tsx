import type { Metadata } from "next";

export const metadata: Metadata = { title: "Iniciar sesión" };

export default function LoginPage() {
  return (
    <main className="shell">
      <h1>Iniciar sesión</h1>
      <p className="muted">La autenticación se implementa en P02. Esta página es solo un marcador.</p>
    </main>
  );
}
