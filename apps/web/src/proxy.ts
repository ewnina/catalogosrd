// Next.js 16 "proxy" (antes middleware): solo navegación/UX. La autoridad es la API Rust.
import { NextResponse, type NextRequest } from "next/server";
import { SESSION_COOKIE, loginRedirect } from "@/server/session-gate";

export function proxy(request: NextRequest) {
  const target = loginRedirect(request.nextUrl.pathname, request.cookies.has(SESSION_COOKIE));
  if (target) return NextResponse.redirect(new URL(target, request.url));
  return NextResponse.next();
}

export const config = {
  matcher: ["/app/:path*", "/platform/:path*"],
};
