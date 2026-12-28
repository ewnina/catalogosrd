import type { ReactNode } from "react";

export const metadata = {
  title: "Catalog Platform",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="es-DO">
      <body>{children}</body>
    </html>
  );
}
