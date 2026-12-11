import type { InvoiceDetailBody } from "../../api/invoices";
import { platform } from "../../platform/runtime";
import { invoicePrintUrl } from "../../ui/links";
import { moneyText } from "../../ui/money";
import { displayCurrency } from "../../ui/money-preferences";
import { showToast } from "../../ui/toast";
import { clearAllMarks } from "./line-marks";
import type { SaleScreen } from "./sale-screen";
import { afterCharge, type PendingSale } from "./sale-store";

const newId = () => crypto.randomUUID();

function debtNote(screen: SaleScreen, invoice: InvoiceDetailBody): string {
  const balance = invoice.customer?.balance_usd_cents;
  if (invoice.payment_type !== "credit" || balance === undefined) return "";
  const name = screen.state.sale.cart.customer?.name ?? "El cliente";
  return ` ${name} ahora debe ${moneyText(balance, Number.NaN, "USD").primary}.`;
}

/** Venta registrada: vacía el carrito, avisa con «Imprimir» y deja el foco en la búsqueda para la siguiente. */
export function completeSale(screen: SaleScreen, request: PendingSale, invoice: InvoiceDetailBody, note: string): void {
  const total = moneyText(invoice.total_usd_cents, invoice.total_bs_cents, displayCurrency()).primary;
  const message = `Venta registrada: factura #${invoice.number} por ${total}.${debtNote(screen, invoice)}${note ? ` ${note}` : ""}`;
  screen.state.sale = afterCharge(screen.state.sale, request, "done", newId);
  clearAllMarks(screen.state.marks);
  screen.saved();
  screen.elements.dialog.close();
  const print = platform() === "android" ? undefined : { label: "Imprimir", href: invoicePrintUrl(invoice.id, true) };
  showToast(message, "success", print);
  screen.elements.searchInput.focus({ preventScroll: true });
}
