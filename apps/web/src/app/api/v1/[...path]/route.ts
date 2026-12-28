import { API_ROUTES } from "@/server/bff/allowlist";
import { forward } from "@/server/bff/forward";
import { upstreamUrl } from "@/server/env";

export const dynamic = "force-dynamic";

type Ctx = { params: Promise<{ path: string[] }> };

async function handle(request: Request, ctx: Ctx): Promise<Response> {
  const { path } = await ctx.params;
  return forward(request, path, { upstream: upstreamUrl(), rules: API_ROUTES });
}

export const GET = handle;
export const POST = handle;
export const PUT = handle;
export const PATCH = handle;
export const DELETE = handle;
