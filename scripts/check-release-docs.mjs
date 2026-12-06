import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const read = (path) => readFile(new URL(`../${path}`, import.meta.url), "utf8");
const [packageText, tauriText, cargoText, uiCargoText, readme, changelog] = await Promise.all([
  "package.json", "src-tauri/tauri.conf.json", "src-tauri/Cargo.toml", "rust-ui/Cargo.toml", "README.md", "CHANGELOG.md",
].map(async (path) => (await read(path)).replaceAll("\r\n", "\n")));
const version = JSON.parse(packageText).version;
assert.equal(JSON.parse(tauriText).version, version, "Version Tauri incohérente.");
assert.equal(cargoText.match(/^version\s*=\s*"([^"]+)"/m)?.[1], version, "Version Rust native incohérente.");
assert.equal(uiCargoText.match(/^version\s*=\s*"([^"]+)"/m)?.[1], version, "Version Rust UI incohérente.");
assert.equal(readme.match(/Version documentée : \*\*([^*]+)\*\*/)?.[1], version, "Mettre à jour la version documentée dans README.md.");
assert.ok(changelog.includes(`\n## ${version}\n`), "Ajouter cette version dans CHANGELOG.md.");
assert.ok(readme.includes(`Cylearn_${version}_x64-setup.exe`), "Mettre à jour le nom de l’installateur dans README.md.");
for (const section of ["Fonctionnalités disponibles", "Installer sous Windows 11", "Plateformes et validation", "Données et confidentialité", "Limites connues", "Développer et compiler", "Vérifier les changements", "Livraison et documentation", "Licence et crédits"]) {
  assert.ok(readme.includes(`## ${section}`), `Section README manquante : ${section}`);
}
console.log(`Documentation de release cohérente : ${version}. Relire les fonctionnalités, tests et limites avant publication.`);
