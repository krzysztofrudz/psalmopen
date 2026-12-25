const bridge = window.projection;
const stage = document.querySelector("#audience-stage");
const lyrics = document.querySelector("#lyrics");
const captionNote = document.querySelector("#caption-note");
let rendered = false;

function configureCanvas({ width, height }) {
  document.body.classList.add("virtual-audience");
  stage.style.width = `${width}px`;
  stage.style.height = `${height}px`;

  const fit = () => {
    const scale = Math.min(window.innerWidth / width, window.innerHeight / height);
    stage.style.setProperty("--canvas-scale", scale);
  };
  window.addEventListener("resize", fit);
  fit();
}

function render({ slide, blackout, caption, canvas }) {
  if (!rendered && canvas) configureCanvas(canvas);
  lyrics.classList.toggle("live-transcript", Boolean(caption) && !blackout);
  lyrics.textContent = blackout ? "" : caption || slide.text;
  lyrics.scrollTop = caption ? lyrics.scrollHeight : 0;
  captionNote.hidden = blackout || !caption;
  rendered = true;
}

bridge.onAudienceState(render);
bridge.getAudienceState().then((state) => {
  if (!state) return;
  if (!rendered) render(state);
  bridge.audienceReady();
});
