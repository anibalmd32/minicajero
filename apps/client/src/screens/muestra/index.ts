import { showToast } from "../../ui/toast";
import { bindCustomerDialog } from "./customer-dialog";
import { sampleElements } from "./elements";
import { bindSessionProbe } from "./session-probe";

const elements = sampleElements();
bindCustomerDialog(elements.customer, elements.opener);
elements.toastButton.addEventListener("click", () => showToast("Así se ve un aviso de confirmación", "info"));
bindSessionProbe(elements.sessionButton, elements.sessionOutput);
