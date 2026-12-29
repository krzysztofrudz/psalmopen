import { mount } from "svelte";
import "./presentation/theme.css";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import OperatorView from "./presentation/OperatorView.svelte";
import AudienceView from "./presentation/AudienceView.svelte";

import Projection from "./presentation/Projection.svelte";
const label = getCurrentWebviewWindow().label;
const View = label === "main" ? OperatorView : label === "audience" ? AudienceView : Projection;
mount(View, { target: document.getElementById("app")! });
