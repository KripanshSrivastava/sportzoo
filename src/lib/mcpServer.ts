import { siteConfig } from "@/config/site";
import { directoryTool } from "./agentTool";
import { guide } from "./agentGuide";

const protocolVersion = "2025-11-25";
const endpoint = siteConfig.url + "/mcp";
const serverInfo = { name: "elephant-corporate", version: "1.0.0", title: "Elephant Corporate" };
const capabilities = { tools: { listChanged: false } };
export const card = {
  $schema: "https://static.modelcontextprotocol.io/schemas/mcp-server-card/v1.json",
  name: serverInfo.name, version: "1.0", serverInfo, protocolVersion, capabilities,
  authentication: { required: false },
  description: directoryTool.description, endpoint, url: endpoint,
  transport: { type: "streamable-http", url: endpoint, endpoint },
  tools: [directoryTool],
};

export async function handle(request: Request) {
  const origin = request.headers.get("origin");
  if (origin && origin !== siteConfig.url &&
      !(process.env.NODE_ENV === "development" && origin === new URL(request.url).origin))
    return new Response(null, { status: 403 });
  if (request.headers.get("content-type")?.split(";")[0].trim() !== "application/json")
    return new Response(null, { status: 415 });
  const error = (code: number, message: string, id: unknown = null, status = 200) =>
    Response.json({ jsonrpc: "2.0", id, error: { code, message } }, { status });
  const reader = request.body?.getReader();
  let raw = "";
  if (reader) {
    const decoder = new TextDecoder();
    let size = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > 16384) {
        await reader.cancel();
        return new Response(null, { status: 413 });
      }
      raw += decoder.decode(value, {stream: true});
    }
    raw += decoder.decode();
  }
  let rpc;
  try { rpc = JSON.parse(raw); } catch { return error(-32700, "Parse error", null, 400); }
  if (rpc?.jsonrpc !== "2.0" || typeof rpc.method !== "string")
    return error(-32600, "Invalid request", null, 400);
  const { id, method, params } = rpc;
  if (id === undefined) return new Response(null, { status: 202 });
  if (typeof id !== "string" && typeof id !== "number") return error(-32600, "Invalid id", null, 400);
  const result = (value: unknown) => Response.json({jsonrpc: "2.0", id, result: value});
  switch (method) {
    case "initialize":
      return result({ serverInfo, capabilities, protocolVersion:
        params?.protocolVersion === "2025-06-18" ? "2025-06-18" : protocolVersion });
    case "ping": return result({});
    case "tools/list": return result({tools: [directoryTool]});
    case "tools/call": {
      const args = params?.arguments ?? {};
      if (params?.name !== directoryTool.name || typeof args !== "object" || Array.isArray(args) || Object.keys(args).length)
        return error(-32602, "Expected get_event_services with no arguments", id);
      return result({content: [{type: "text", text: await guide()}]});
    }
    default: return error(-32601, "Method not found", id);
  }
}
