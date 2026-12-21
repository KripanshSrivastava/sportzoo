import { guide } from "@/lib/agentGuide";

export const dynamic = "force-dynamic";
export async function GET() {
  return new Response(await guide("/", true), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
