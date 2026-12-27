const canvas = document.getElementById("stage");
const ctx = canvas.getContext("2d");
let bank = null;

function resize(w, h) {
  canvas.width = w;
  canvas.height = h;
}

window.monaCat.onFrame(async (payload) => {
  const { moment, resourcesDir } = payload;
  if (!bank || bank.directory !== resourcesDir) {
    bank = new window.SpriteBank(resourcesDir);
  }
  const size = canvas.width || 78;
  await bank.draw(ctx, moment, size);
});

window.addEventListener("resize", () => {
  resize(window.innerWidth, window.innerHeight);
});
resize(window.innerWidth, window.innerHeight);