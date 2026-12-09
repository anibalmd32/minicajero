import { showToast } from "../../ui/toast";
import { bindCustomerDialog } from "./customer-dialog";
import { sampleElements } from "./elements";

const elements = sampleElements();
bindCustomerDialog(elements.customer, elements.opener);
elements.toastButton.addEventListener("click", () => showToast("Así se ve un aviso de confirmación", "info"));
