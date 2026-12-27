const $ = (id) => document.getElementById(id);

async function load() {
  const s = await window.monaSettings.read();
  $("title").value = s.title || "Mona";
  $("size").value = s.size;
  $("sizeLabel").textContent = `${s.size}px`;
  $("enabled").checked = s.enabled !== false;
  $("autoRest").checked = s.autoRest !== false;
  $("nap").value = String(s.nap ?? -1);
}

$("size").addEventListener("input", () => {
  $("sizeLabel").textContent = `${$("size").value}px`;
});

$("save").addEventListener("click", async () => {
  await window.monaSettings.write({
    title: $("title").value.trim() || "Mona",
    size: Number($("size").value),
    enabled: $("enabled").checked,
    autoRest: $("autoRest").checked,
    nap: Number($("nap").value),
  });
  $("save").textContent = "Saved";
  setTimeout(() => {
    $("save").textContent = "Save";
  }, 1200);
});

$("help").addEventListener("click", () => window.monaSettings.openHelp());

load();