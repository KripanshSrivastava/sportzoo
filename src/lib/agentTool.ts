export const directoryTool = {
  name: "get_event_services",
  description: "List Elephant Corporate's public event services, contact information and booking links in India. Does not create a booking.",
  inputSchema: { type: "object", properties: {}, additionalProperties: false },
  annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true },
} as const;
