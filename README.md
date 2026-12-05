# Cylearn

Cylearn est une application desktop open source pour organiser ses sessions CTF et apprendre la cybersécurité. L’interface propose le français et l’anglais. Les sessions et les préférences sont stockées dans l’espace de données local de Cylearn, dans une base SQLite.

## Démarrer sur Windows 11

Installe [Node.js 24](https://nodejs.org/), Rust stable avec la cible MSVC, les outils de build C++ et Microsoft Edge WebView2. Consulte les [prérequis Tauri](https://v2.tauri.app/start/prerequisites/) pour les composants Windows. La chaîne vérifiée utilise Rust 1.100.0 et Node.js 24.

```powershell
npm.cmd ci
npm.cmd run tauri dev
```

Pour compiler un exécutable autonome avec les ressources de l’interface embarquées, utilise la commande suivante. Lance ensuite `src-tauri/target/release/cylearn.exe` dans le dossier du projet. WebView2 doit être disponible sur le système.

```powershell
npm.cmd run tauri build -- --no-bundle
```

## Vérifier

```powershell
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --features tauri/custom-protocol -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
```

Après compilation, `node tests/windows-smoke.mjs` vérifie la navigation dans les ressources embarquées via une instance WebView2 de test.

Voir [l’architecture et les plateformes](docs/architecture.md) et le [journal des versions](CHANGELOG.md). Le [code est sous licence MIT](LICENSE).

L’interface reprend le design de [Worket](https://github.com/Alln13k/Worket) avec autorisation. La police Bricolage Grotesque est distribuée sous [SIL Open Font License 1.1](public/licenses/bricolage-grotesque.txt).

Une session peut être créée depuis Espaces CTF. Son chronomètre continue à fonctionner après la fermeture de Cylearn, jusqu’à sa mise en pause ou la fin de la session. Les alertes s’affichent dans l’application lorsqu’elle fonctionne.

Dans un espace CTF, les terminaux sont créés à la demande. Déplace leur en-tête ou redimensionne leur fenêtre pour organiser la disposition. À la réouverture, Cylearn recrée des shells vides dans la disposition enregistrée. Fermer Cylearn arrête les processus des terminaux sous Windows. Utilise les commandes uniquement dans des environnements autorisés.
