import { guide, markdown } from "@/lib/agentGuide";

export async function GET(request: Request) {
  const path = new URL(request.url).searchParams.get("page") || "/";
  const text = await guide(path);
  return text ? markdown(text) : new Response("Not found", { status: 404 });
}
