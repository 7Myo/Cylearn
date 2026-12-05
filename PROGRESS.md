# Progression Cylearn

V0.7.0 validée sous Windows 11 ; publication en cours : https://github.com/7Myo/Cylearn/releases/tag/v0.7.0

Tests : quinze tests Rust standard, test du coffre Windows exécuté séparément, quatre tests TypeScript, Clippy natif/WASM, audit npm et RustSec (avertissement chrono déjà documenté). Installateur propre 0.7.0 installé/lancé : tableau de bord Rust, navigation, Root-Me sans clé, logos, recherche/CTF à largeur réduite, PowerShell/CMD et notes après redémarrage. Sessions et préférences conservées après comparaison SQLite. Installateur non signé, SHA-256 be0c90bdb78030eb32c6c093ced995c8d9a46140bf1982a66a7830b47b870885.

Limites : Root-Me authentifié réel non testé faute de clé ; tests HTTP sur serveur local. Coffre Linux non implémenté, erreur explicite sans stockage en clair. Vue web enfant reportée, API Tauri instable et isolation non validée. Windows 10, Arch et Kali non validés graphiquement. V0.6 et sa CI Windows/Ubuntu réussies.

Prochaine action : vérifier publication/CI V0.7, puis assistant de conseil facultatif V0.8, consolidation V0.9 et demande V0.9.1. La nouvelle consigne Rust privilégie les préférences, la validation des fiches et l’index de recherche ; conserver le rendu existant quand une réécriture n’améliore rien. Nouveau code applicatif sans commentaires, sauf mentions de licence.

V0.9.1 préparatoire, non livrée : matrices locales docs/v0.9.1-toolbox-review.md et docs/v0.9.1-appearance-review.md ; huit palettes extraites dans src-tauri/resources/theme-presets.json. Aucun audit distinct, confirmation du mainteneur. À réaliser : Toolbox élargie et fiches cliquables sourcées, thèmes Worket complets, avatar GitHub/7Myo/lien centrés avec dernière image hors ligne. Vérifier les installations chez l’éditeur, aucun script distant exécuté. Aucune V1.
