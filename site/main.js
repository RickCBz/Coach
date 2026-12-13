// Repositorio en GitHub, "usuario/repositorio". Es el único lugar donde se configura.
const REPO = "RickCBz/lcoach";

const $$ = (sel) => document.querySelectorAll(sel);

$$("[data-download]").forEach((a) => (a.href = `https://github.com/${REPO}/releases/latest`));
$$("[data-repo]").forEach((a) => (a.href = `https://github.com/${REPO}`));

async function latestRelease() {
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`);
    if (!res.ok) return;
    const release = await res.json();
    const exe = release.assets.find((a) => a.name.endsWith("-setup.exe"));
    if (!exe) return;
    // L.Coach_0.1.0_x64-setup.exe -> 0.1.0
    const version = exe.name.split("_")[1] ?? release.tag_name.replace(/^\D+/, "");
    const mb = (exe.size / 1048576).toLocaleString(undefined, { maximumFractionDigits: 1 });
    $$("[data-download]").forEach((a) => (a.href = exe.browser_download_url));
    $$("[data-filename]").forEach((el) => (el.textContent = exe.name));
    $$("[data-release]").forEach((el) => {
      el.textContent = `v${version} (${mb} MB)`;
      el.hidden = false;
    });
  } catch {
    // Sin conexión o sin cupo en la API: queda el enlace a la última versión.
  }
}
latestRelease();
