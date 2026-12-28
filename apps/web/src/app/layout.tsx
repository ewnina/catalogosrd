import type { ReactNode } from "react";
import "./globals.css";

export const metadata = {
  title: { default: "Catalog Platform", template: "%s · Catalog Platform" },
  description: "Catálogos digitales para tu negocio.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="es-DO">
      <body>{children}</body>
    </html>
  );
}
