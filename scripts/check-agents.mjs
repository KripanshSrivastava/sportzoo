// Run after npm run build. This test only contacts a temporary loopback server.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";

const base = "http://127.0.0.1:18874";
const server = spawn(process.execPath, ["node_modules/next/dist/bin/next", "start", "-H", "127.0.0.1", "-p", "18874"], {stdio:["ignore","pipe","inherit"]});
try {
  await Promise.race([once(server,"exit").then(() => { throw new Error("Server stopped"); }),
    new Promise(resolve => server.stdout.on("data", chunk => {if (chunk.toString().includes("Ready")) resolve();}))]);
  async function get(path, accept="text/html") {
    const r = await fetch(base+path,{ headers: {accept},redirect:"manual" });
    console.log(path, r.status, r.headers.get("content-type"), r.headers.get("vary"));
    assert.equal(r.status,200);
    return [r,await r.text()];
  }
  const [home,html] = await get("/");
  console.log("Link",home.headers.get("link")?.slice(0,220));
  const org = [...html.matchAll(/<script type="application\/ld\+json">(.+?)<\/script>/g)].map(m=>JSON.parse(m[1])).find(x=>x["@type"]==="Organization");
  for (const key of ["name","url","logo","telephone","email","address"]) assert.ok(org?.[key],key);
  const [md,body] = await get("/","text/markdown");
  assert.match(md.headers.get("content-type"),/^text\/markdown/);
  assert.match(body,/^# /);
  assert.ok(!body.includes("<html"));
  assert.match((await get("/","text/html,text/markdown;q=0"))[1],/<html/);
  assert.match((await get("/contact","text/markdown"))[1],/^# Contact/);
  assert.match((await get("/blog/how-to-plan-a-successful-corporate-offsite","text/markdown"))[1],/^# /);
  assert.match((await get("/corporate-events/corporate-gifting","text/markdown"))[1],/^# /);
  assert.match((await get("/llms.txt"))[1],/request-a-quote/);
  assert.match((await get("/robots.txt"))[1],/Content-Signal: search=yes, ai-train=no/);
  const card=JSON.parse((await get("/.well-known/mcp/server-card.json"))[1]);
  assert.equal(new URL(card.endpoint).pathname,"/mcp");
  async function rpc(method,params={},id=1,origin=new URL(card.endpoint).origin) {
    return fetch(base+"/mcp",{method:"POST",headers:{"Content-Type":"application/json",origin,accept:"application/json, text/event-stream"},body:JSON.stringify({jsonrpc:"2.0",method,params,id:id ?? undefined})});
  }
  const init=await (await rpc("initialize",{protocolVersion:card.protocolVersion,capabilities:{},clientInfo:{name:"test",version:"1"}})).json();
  assert.equal(init.result.serverInfo.name,card.name);
  const notification = await rpc("notifications/initialized",{},null);
  assert.equal(notification.status,202);
  const tools=(await (await rpc("tools/list")).json()).result.tools;
  assert.equal(tools.length,1);
  const call=await (await rpc("tools/call",{name:tools[0].name,arguments:{}})).json();
  assert.equal(call.result.content[0].text,body);
  assert.equal((await rpc("tools/list",{},1,"https://other.invalid")).status,403);
  assert.equal((await (await rpc("tools/call",{name:"send_email"})).json()).error.code,-32602);
  assert.equal((await fetch(base+"/api/admin/settings",{headers:{accept:"text/markdown"}})).status,401);
  assert.match(home.headers.get("link")||"",/llms\.txt/);
  console.log("Discovery and read-only tool checks passed.");
} finally { server.kill(); }
