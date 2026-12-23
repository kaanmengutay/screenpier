/** Starts the interface. See docs/architecture.md for how the files fit together. */

import { getVersion } from "@tauri-apps/api/app";
import { setupActions } from "./actions";
import { setupAppearance } from "./appearance";
import { setupApproval } from "./components/approval";
import { fail } from "./components/toast";
import { setupPanelResize } from "./interactions/panel-resize";
import { setupTabDrag } from "./interactions/tab-drag";
import { setupTabMenu } from "./interactions/tab-menu";
import { setupPolling } from "./polling";
import { render } from "./render";
import { sendSavedChoices } from "./settings";
import { state } from "./state";
import { announceVersion, setupUpdates } from "./updates";
import { setupWindow } from "./window";

setupApproval();
setupActions();
setupTabDrag();
// After the actions, so that a click in the menu is handled before the menu closes.
setupTabMenu();
setupPanelResize();
setupWindow();

sendSavedChoices().catch(fail);
setupAppearance();
render();
setupPolling();
setupUpdates();

getVersion()
  .then((version) => {
    state.version = version;
    render();
    announceVersion(version);
  })
  .catch(() => {});
