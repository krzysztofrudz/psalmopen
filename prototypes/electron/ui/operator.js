const bridge = window.projection;
const displayPicker = document.querySelector("#display");
const slideList = document.querySelector("#slide-list");
const previewLabel = document.querySelector("#preview-label");
const previewText = document.querySelector("#preview");
const liveLabel = document.querySelector("#live-label");
const liveText = document.querySelector("#live");
const liveStatus = document.querySelector("#live-status");
const blackoutLabel = document.querySelector("#blackout-label");
const startButton = document.querySelector("#start");
const stopButton = document.querySelector("#stop");
const publishButton = document.querySelector("#publish");
const previousButton = document.querySelector("#previous");
const nextButton = document.querySelector("#next");
const blackoutButton = document.querySelector("#blackout");
const outputStatus = document.querySelector("#output-status");
const previewSuggestion = document.querySelector("#preview-suggestion");
const liveCaptionsToggle = document.querySelector("#live-captions");

let state;
let previewIndex = 0;
const slideEntries = [];

function populateSlides(slides) {
  for (const [index, slide] of slides.entries()) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "slide-entry";
    const number = document.createElement("span");
    number.className = "slide-number";
    number.setAttribute("aria-hidden", "true");
    number.textContent = String(index + 1).padStart(2, "0");
    const details = document.createElement("span");
    details.className = "slide-details";
    const title = document.createElement("span");
    title.className = "slide-title";
    title.textContent = slide.title;
    const section = document.createElement("span");
    section.className = "slide-section";
    section.textContent = slide.section;
    details.append(title, section);
    button.append(number, details);
    button.addEventListener("click", () => {
      previewIndex = index;
      renderPreview();
    });
    item.append(button);
    slideList.append(item);
    slideEntries.push(button);
  }
}

function renderPreview() {
  const slide = state.slides[previewIndex];
  previewLabel.textContent = `${slide.title} — ${slide.section}`;
  previewText.textContent = slide.text;
  slideEntries.forEach((button, index) => {
    button.setAttribute("aria-pressed", String(index === previewIndex));
  });
}

function renderDisplay() {
  const selectedDisplay = state.activeDisplayId === null ? displayPicker.value : String(state.activeDisplayId);
  displayPicker.replaceChildren(
    new Option("Select a display", ""),
    ...state.displays.map(({ id, label }) => new Option(label, String(id))),
  );
  displayPicker.value = state.displays.some(({ id }) => String(id) === selectedDisplay) ? selectedDisplay : "";

  const active = state.outputStatus === "opening" || state.outputStatus === "live";
  displayPicker.disabled = active;
  startButton.disabled = active || !displayPicker.value;
  startButton.hidden = active;
  stopButton.hidden = !active;
  startButton.textContent = state.outputStatus === "disconnected" ? "Resume projection" : "Start projection";

  if (state.outputStatus === "disconnected") {
    outputStatus.textContent = "Projection disconnected. Select an available display and resume when ready.";
  } else if (active && state.activeDisplayId === "virtual") {
    outputStatus.textContent = state.outputStatus === "live" ? "Simulation active." : "Opening simulation…";
  } else if (active) {
    outputStatus.textContent = state.outputStatus === "live" ? "Projection active." : "Opening projection…";
  } else {
    outputStatus.textContent = "Select an audience display to start projection.";
  }
}

function renderOutput() {
  const slide = state.slides[state.liveIndex];
  liveCaptionsToggle.checked = state.liveCaptions;
  liveLabel.textContent = state.caption ? "Automatic captions" : `${slide.title} — ${slide.section}`;
  liveText.textContent = state.blackout ? "" : state.caption || slide.text;
  blackoutLabel.hidden = !state.blackout;
  const outputState = state.outputStatus === "live" && state.blackout ? "blackout" : state.outputStatus;
  const labels = {
    idle: "Off air",
    opening: "Connecting",
    live: state.caption ? "Live captions" : "On air",
    disconnected: "Disconnected",
    blackout: "Blackout",
  };
  liveStatus.dataset.status = outputState;
  liveStatus.textContent = labels[outputState];
  blackoutButton.textContent = state.blackout ? "Restore output" : "Black out";
  blackoutButton.classList.toggle("is-blacked-out", state.blackout);
  blackoutButton.disabled = false;
  publishButton.disabled = false;
  previousButton.disabled = state.liveIndex === 0;
  nextButton.disabled = state.liveIndex === state.slides.length - 1;
}

function render(nextState) {
  if (!state) {
    previewIndex = nextState.liveIndex;
    populateSlides(nextState.slides);
  }
  state = nextState;
  renderPreview();
  renderDisplay();
  renderOutput();
}

displayPicker.addEventListener("change", () => {
  startButton.disabled = !displayPicker.value;
});
liveCaptionsToggle.addEventListener("change", () => bridge.setLiveCaptions(liveCaptionsToggle.checked));
startButton.addEventListener("click", () => {
  const target = state?.displays.find(({ id }) => String(id) === displayPicker.value);
  if (target) void bridge.command("start", target.id);
});
stopButton.addEventListener("click", () => bridge.command("stop"));
publishButton.addEventListener("click", () => bridge.command("publish", previewIndex));
previewSuggestion.addEventListener("click", () => {
  const index = state?.slides.findIndex(({ title }) => title === previewSuggestion.dataset.title);
  if (index === undefined || index < 0) return;
  previewIndex = index;
  renderPreview();
});
previousButton.addEventListener("click", () => bridge.command("previous"));
nextButton.addEventListener("click", () => bridge.command("next"));
blackoutButton.addEventListener("click", () => bridge.command("blackout"));

bridge.onOperatorState(render);
bridge.getOperatorState().then((initialState) => {
  if (!state) render(initialState);
}).catch((error) => {
  outputStatus.textContent = `Unable to open the local session: ${error.message}`;
});
