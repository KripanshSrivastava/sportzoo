import { NextRequest, NextResponse } from "next/server";
import { ADMIN_COOKIE_NAME } from "@/lib/adminAuth";
import { isValidSessionToken } from "@/lib/sessionToken";

const PUBLIC_ADMIN_PATHS = ["/admin/login", "/api/admin/login"];

function prefersMarkdown(accept: string) {
  let markdown = 0, html = 0;
  for (const entry of accept.toLowerCase().split(",")) {
    const [type, ...params] = entry.trim().split(/\s*;\s*/);
    const quality = Number(params.find(p => p.startsWith("q="))?.slice(2) ?? 1);
    if (quality <= 0 || quality > 1 || !Number.isFinite(quality)) continue;
    if (type === "text/markdown") markdown = Math.max(markdown, quality);
    if (type === "text/html") html = Math.max(html, quality);
  }
  return markdown > 0 && markdown >= html;
}

export async function middleware(request: NextRequest) {
  const { pathname } = request.nextUrl;

  if (PUBLIC_ADMIN_PATHS.includes(pathname)) return NextResponse.next();

  if (pathname.startsWith("/admin") || pathname.startsWith("/api/admin")) {
    const secret = process.env.ADMIN_SESSION_SECRET;
    const token = request.cookies.get(ADMIN_COOKIE_NAME)?.value;
    const valid = secret ? await isValidSessionToken(token, secret) : false;

    if (!valid) {
      if (pathname.startsWith("/api/admin")) {
        return NextResponse.json({ ok: false, message: "Not authenticated." }, { status: 401 });
      }
      const loginUrl = new URL("/admin/login", request.url);
      loginUrl.searchParams.set("from", pathname);
      return NextResponse.redirect(loginUrl);
    }
  }

  if (!pathname.startsWith("/admin") && !pathname.startsWith("/api/") &&
      ["GET", "HEAD"].includes(request.method) && !request.headers.has("rsc") &&
      prefersMarkdown(request.headers.get("accept") ?? "")) {
    const target = request.nextUrl.clone();
    target.pathname = "/markdown";
    target.search = "";
    target.searchParams.set("page", pathname);
    return NextResponse.rewrite(target);
  }
  return NextResponse.next();
}

export const config = {
  matcher: ["/admin/:path*", "/api/admin/:path*", "/",
    "/((?!api/|admin/|_next/|mcp$|markdown$|thank-you$)[a-z0-9-]+(?:/[a-z0-9-]+)?)"],
};
