export { handle as POST } from "@/lib/mcpServer";
export function GET() {
  return new Response(null, {status: 405, headers: { Allow: "POST" }});
}
