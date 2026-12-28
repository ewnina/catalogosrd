import Link from "next/link";
import type { ReactNode } from "react";

export default function MarketingLayout({ children }: { children: ReactNode }) {
  return (
    <>
      <header className="bar">
        <div className="shell">
          <Link href="/">
            <strong>Catalog Platform</strong>
          </Link>
          <nav aria-label="Principal">
            <Link href="/login">Iniciar sesión</Link>
          </nav>
        </div>
      </header>
      <main className="shell">{children}</main>
      <footer className="shell muted">Catalog Platform · es-DO</footer>
    </>
  );
}
