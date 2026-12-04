# Journal des versions

## 0.1.0

- Socle desktop Tauri 2 et Rust, interface React et TypeScript en français.
- Habillage Graphite de Worket, avec son interface en deux panneaux, ses commandes de fenêtre intégrées et sa typographie Bricolage Grotesque.
- Navigation entre l’accueil, les espaces CTF et la page À propos. La version affichée provient de Tauri.
- Permissions natives réduites, ressources locales et vérifications de compilation configurées sur Windows Server et Ubuntu.

### Validation

- Sur Windows 11 x64, deux tests de navigation automatisés et un parcours dans la WebView2 native ont vérifié l’ouverture, les trois écrans, la recherche locale de pages, le plein écran, la fermeture et la lecture de la version de l’application.
- Compilation TypeScript/Vite, formatage Rust, Clippy et exécution de la cible de tests Rust vérifiés. La V0.1 ne contient pas encore de cas de test unitaires Rust.
- L’application V0.1 fournit la navigation. La création de sessions, le stockage utilisateur et l’installation via un paquet restent à valider dans les versions concernées.
- Les audits npm et RustSec ne signalent aucune vulnérabilité connue. RustSec signale `chrono` comme non maintenu dans le verrou Cargo. Il ne figure pas dans l’arbre de dépendances actif de la V0.1.
- Aucun test de l’interface sous Windows 10, Arch Linux ou Kali Linux.
