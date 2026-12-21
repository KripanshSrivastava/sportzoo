"use client";

import { useEffect } from "react";
import { usePathname } from "next/navigation";
import { directoryTool } from "@/lib/agentTool";

type ModelContext = {
  registerTool(tool: typeof directoryTool & { execute: () => Promise<{content: {type: string; text: string}[]}> }, options?: {signal: AbortSignal}): void;
  unregisterTool?(name: string): void;
};

export function WebMcp() {
  const path = usePathname();
  useEffect(() => {
    const context = (navigator as Navigator & { modelContext?: ModelContext }).modelContext;
    if (!context?.registerTool || path.startsWith("/admin")) return;
    const controller = new AbortController();
    try {
      context.registerTool({
        ...directoryTool,
        async execute() {
          const response = await fetch("/markdown", { credentials: "omit", signal: controller.signal });
          return { content: [{type: "text", text: response.ok ? await response.text() : "Service directory unavailable."}] };
        },
      }, { signal: controller.signal });
    } catch { return; }
    return () => {
      try { context.unregisterTool?.(directoryTool.name); } finally { controller.abort(); }
    };
  }, [path]);
  return null;
}
