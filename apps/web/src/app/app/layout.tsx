import Link from "next/link";
import type { ReactNode } from "react";

// Área autenticada. El guard de /proxy.ts solo mejora la navegación; la API valida todo.
export default function AdminLayout({ children }: { children: ReactNode }) {
  return (
    <>
      <header className="bar">
        <div className="shell">
          <strong>Administración</strong>
          <nav aria-label="Administración">
            <Link href="/">Inicio</Link>
          </nav>
        </div>
      </header>
      <main className="shell">{children}</main>
    </>
  );
}
