export type ToastKind = "success" | "error" | "warning" | "info";

const CONTAINER_ID = "toasts";
const DURATION_MS: Record<ToastKind, number> = { success: 4000, info: 4000, warning: 6000, error: 7000 };

const ALERT_CLASS_BY_KIND: Record<ToastKind, string> = {
  success: "alert-success",
  error: "alert-error",
  warning: "alert-warning",
  info: "alert-info",
};

/** Clases daisyUI de un aviso según su tipo. */
export function toastClasses(kind: ToastKind): string {
  return `alert ${ALERT_CLASS_BY_KIND[kind]} max-w-[min(28rem,calc(100vw-2rem))] whitespace-normal font-semibold`;
}

/** Tiempo en pantalla: los errores y advertencias duran más para poder leerlos. */
export function toastDuration(kind: ToastKind): number {
  return DURATION_MS[kind];
}

function toastContainer(): HTMLElement {
  const existing = document.getElementById(CONTAINER_ID);
  if (existing) return existing;
  const container = document.createElement("div");
  container.id = CONTAINER_ID;
  container.className = "toast toast-top toast-center z-[70] lg:toast-bottom lg:toast-end";
  document.body.append(container);
  return container;
}

function buildToast(message: string, kind: ToastKind): HTMLElement {
  const toast = document.createElement("div");
  toast.className = toastClasses(kind);
  toast.dataset.kind = kind;
  toast.setAttribute("role", kind === "error" || kind === "warning" ? "alert" : "status");
  toast.textContent = message;
  return toast;
}

/** Muestra un aviso breve que se cierra solo. Un aviso nuevo reemplaza al anterior del mismo tipo. */
export function showToast(message: string, kind: ToastKind = "success"): void {
  const container = toastContainer();
  for (const previous of container.querySelectorAll<HTMLElement>(`[data-kind="${kind}"]`)) previous.remove();
  const toast = buildToast(message, kind);
  container.append(toast);
  window.setTimeout(() => toast.remove(), toastDuration(kind));
}
