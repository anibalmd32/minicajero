import { movementElements } from "./elements";
import { mountLiveChip } from "./live-chip";
import { bindMovementFilters } from "./movement-filters-bar";
import { createMovementList, type MovementList } from "./movement-list";
import { bindMovementLive, type MovementLive } from "./movement-live";
import { mountDaySummary } from "./summary-panel";

const elements = movementElements();
let list: MovementList;
let live: MovementLive;
const filters = bindMovementFilters(elements, () => {
  live.clearPending();
  void list.reload();
});
list = createMovementList(elements, filters.current);
live = bindMovementLive(elements, list, filters.current);

mountLiveChip(elements.live);
mountDaySummary(elements.summary);
void list.reload();
