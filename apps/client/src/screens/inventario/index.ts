import { bindScanButton } from "../../ui/scan/scan-sheet";
import { consumeFlag } from "../../ui/url-state";
import { inventoryElements } from "./elements";
import { bindFiltersBar } from "./product-filters-bar";
import { bindProductForm } from "./product-form";
import { createProductList, type ProductList } from "./product-list";
import { bindInventoryRealtime } from "./product-realtime";
import { onScannedCode, type ScanTargets, searchExactCode } from "./product-scan";
import { openRequestedHistory } from "./requested-history";
import { bindRowActions } from "./row-actions";
import { bindStockDialog } from "./stock-dialog";
import { bindStockHistory } from "./stock-history";

const elements = inventoryElements();
let list: ProductList;
const filters = bindFiltersBar(elements, (offset) => list.goTo(offset));
list = createProductList(elements, filters.current);

const form = bindProductForm(elements, (product, created) => {
  if (created) void list.reload();
  else list.replace(product);
});
const stock = bindStockDialog(elements.stockDialog, elements.stockForm, (product) => list.replace(product));
const history = bindStockHistory(elements);
const scan: ScanTargets = { elements, filters, list, form };

bindRowActions({ elements, list, form, stock, history, filters });
filters.onEnter((q) => searchExactCode(scan, q));
bindInventoryRealtime({ list, form, stock, history });

const handleScannedCode = (code: string) => onScannedCode(scan, code);
bindScanButton(elements.scanButton, handleScannedCode);
bindScanButton(elements.codeScanButton, handleScannedCode);

void list.goTo(0);
if (consumeFlag("nuevo")) form.open();
void openRequestedHistory(history);
