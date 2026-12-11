import { ApiError } from "../../api/api-error";
import { getCustomer } from "../../api/customers";
import { onEvent, onResync } from "../../realtime/bus";
import type { CustomerForm } from "./customer-form";
import { owes } from "./customer-format";
import type { CustomerList } from "./customer-list";
import { balanceChangeAction, type CustomerLiveAction, customerChangeAction } from "./customer-live";

async function refreshRow(list: CustomerList, id: string): Promise<void> {
  try {
    const customer = await getCustomer(id);
    if (list.visible().debtorsOnly && !owes(customer)) await list.reload();
    else list.replace(customer);
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) await list.reload();
  }
}

function apply(list: CustomerList, action: CustomerLiveAction): void {
  if (action.kind !== "reload" && list.isLoading()) void list.reload();
  if (action.kind === "reload") void list.reload();
  if (action.kind === "refresh-row") void refreshRow(list, action.id);
  if (action.kind === "set-balance") {
    const customer = list.find(action.id);
    if (customer) list.replace({ ...customer, balance_usd_cents: action.balanceUsdCents });
  }
}

type BalancePayload = { customer_id: string | null; customer_balance_usd_cents: number | null };

/** Mantiene la lista y el modal al día con los cambios de los demás dispositivos. */
export function bindCustomerRealtime(list: CustomerList, form: CustomerForm): void {
  const onBalance = (payload: BalancePayload) =>
    apply(list, balanceChangeAction(payload.customer_id, payload.customer_balance_usd_cents, list.visible()));
  onEvent("customer.changed", (change) => {
    form.notify(change);
    apply(list, customerChangeAction(change, list.visible()));
  });
  onEvent("invoice.created", onBalance);
  onEvent("invoice.voided", onBalance);
  onEvent("payment.created", onBalance);
  onEvent("payment.deleted", onBalance);
  onEvent("data.imported", () => void list.reload());
  onResync(() => void list.reload());
}
