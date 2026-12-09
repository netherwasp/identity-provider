import { EventSeverity, EventMessage } from "../interfaces/http-msg-interface";

const TOAST_MAP: Record<EventSeverity, { severity: string; summary: string }> = {
  success: { severity: 'success', summary: 'Success' },
  info: { severity: 'info', summary: 'Info' },
  warning: { severity: 'warn', summary: 'Warning' },
  error: { severity: 'error', summary: 'Error' },
};

export function toToast(m: EventMessage['message']) {
  const t = TOAST_MAP[m.severity] ?? TOAST_MAP.info;
  return { ...t, detail: m.detail };
}
