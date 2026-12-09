export type ToastKind = "success" | "error" | "info";

const TOAST_DURATION_MS = 4000;
const CONTAINER_ID = "toasts";

const ALERT_CLASS_BY_KIND: Record<ToastKind, string> = {
  success: "alert-success",
  error: "alert-error",
  info: "alert-info",
};

/** Clases daisyUI de un aviso según su tipo. */
export function toastClasses(kind: ToastKind): string {
  return `alert ${ALERT_CLASS_BY_KIND[kind]} shadow-sm`;
}

function toastContainer(): HTMLElement {
  const existing = document.getElementById(CONTAINER_ID);
  if (existing) return existing;
  const container = document.createElement("div");
  container.id = CONTAINER_ID;
  container.className = "toast toast-top toast-center sm:toast-bottom sm:toast-end z-50";
  container.setAttribute("aria-live", "polite");
  document.body.append(container);
  return container;
}

/** Muestra un aviso breve que se cierra solo. */
export function showToast(message: string, kind: ToastKind = "success"): void {
  const toast = document.createElement("div");
  toast.className = toastClasses(kind);
  toast.setAttribute("role", kind === "error" ? "alert" : "status");
  toast.textContent = message;
  toastContainer().append(toast);
  window.setTimeout(() => toast.remove(), TOAST_DURATION_MS);
}
