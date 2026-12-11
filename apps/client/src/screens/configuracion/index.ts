import { currentSession } from "../../ui/current-session";
import { requiredElement } from "../../ui/dom";
import { mountAboutPanel } from "./about-panel";
import { mountAccessPanel, showOwnerBlocks } from "./access-panel";
import { mountAlertsToggle } from "./alerts-toggle";
import { mountDataPanel } from "./data-panel";
import { mountDevices } from "./devices";
import { mountRatePanel } from "./rate-panel";
import { mountSettingsForms } from "./settings-forms";

mountSettingsForms(
  requiredElement(document, "#negocio-formulario", HTMLFormElement),
  requiredElement(document, "#ventas-formulario", HTMLFormElement),
);
mountAlertsToggle(requiredElement(document, "#avisos-stock", HTMLInputElement));
mountRatePanel(requiredElement(document, "#tasa", HTMLElement));
mountDevices();
mountAboutPanel(requiredElement(document, "#acerca", HTMLElement));

void currentSession().then((session) => {
  const owner = showOwnerBlocks(session);
  mountAccessPanel(requiredElement(document, "#acceso", HTMLElement), session);
  mountDataPanel(requiredElement(document, "#datos", HTMLElement), owner);
});
