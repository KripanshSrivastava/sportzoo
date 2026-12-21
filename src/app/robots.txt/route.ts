import { siteConfig } from "@/config/site";
import { isProduction } from "@/lib/env";

export const dynamic = "force-static";
export function GET() {
  const lines = isProduction ? [
    "User-agent: *", "Content-Signal: search=yes, ai-train=no", "Allow: /",
    "Disallow: /api/", "Disallow: /admin", "Disallow: /thank-you", "",
    "Sitemap: " + siteConfig.url + "/sitemap.xml", "Host: " + siteConfig.url,
  ] : ["User-agent: *", "Disallow: /"];
  return new Response(lines.join("\n") + "\n", { headers: { "Content-Type": "text/plain; charset=utf-8" } });
}
