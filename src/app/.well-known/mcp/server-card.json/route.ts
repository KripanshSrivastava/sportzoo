import { card } from "@/lib/mcpServer";
export const dynamic = "force-static";
export function GET() {
  return Response.json(card);
}
