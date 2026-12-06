# Cylearn

**Un espace de travail local pour organiser ses sessions Capture the Flag et apprendre la cybersécurité.**

[Télécharger](https://github.com/7Myo/Cylearn/releases/latest) · [Changelog](CHANGELOG.md) · [Issues](https://github.com/7Myo/Cylearn/issues) · [Licence MIT](LICENSE)

Version documentée : **0.9.1**. Dernière release publiée : [v0.9.1](https://github.com/7Myo/Cylearn/releases/tag/v0.9.1).

Cylearn s’adresse aux débutants, étudiants et participants aux CTF. L’application centralise les sessions, le temps de travail, les terminaux, les notes et les ressources pédagogiques. Elle fonctionne sans assistant IA et ne remplace pas les plateformes d’apprentissage.

Le projet est en développement avant la V1. Ce README distingue les fonctions livrées des travaux en préparation et doit être mis à jour à chaque version.

## Fonctionnalités disponibles

| Fonction | Comportement livré |
| --- | --- |
| Tableau de bord | Objectif hebdomadaire, temps enregistré, temps total, sessions récentes et liens vers les plateformes. |
| Capture the Flag | Création immédiate, titre, cible, objectif, fin et reprise des sessions. Libellé CTF en fenêtre étroite. |
| Chronomètre | Durée cible, pause, reprise et persistance après fermeture. Suivi groupé en Rust et alertes à mi-parcours et aux seuils applicables de 15 minutes, 5 minutes et 30 secondes restantes. |
| Terminaux | PowerShell ou CMD sous Windows, terminaux indépendants, déplacement, redimensionnement, superposition et disposition restaurée avec de nouveaux shells. |
| Carnet | Notes locales par session, enregistrement explicite et reprise après redémarrage. Historique des sessions avec sélection. |
| Toolbox | 25 fiches cliquables : réseau, mémoire, journaux, fichiers, métadonnées, crypto, images/audio, analyse statique et défense. Licences, OS, état observé, sources, guides et méthodes manuelles. Recherche normalisée, catégories et favoris. |
| Installation d’outils | Plan WinGet pour Wireshark sous Windows, conditions affichées, confirmation et vérification de présence. Autres outils : documentation officielle. |
| Root-Me | Clé facultative dans le coffre Windows, aperçu de challenge demandé explicitement, puis import confirmé dans une nouvelle session. |
| Assistant de conseil | Facultatif, OpenAI ou Anthropic, modèle configurable, modes direct/pédagogue, contexte choisi et aperçu confirmé avant chaque envoi. |
| Apparence | Huit palettes Worket, clair/sombre/système, trois couleurs personnalisées, verre, arrondis et taille du texte. Aperçu immédiat, sauvegarde automatique temporisée et remise par défaut. |
| Préférences | Français/anglais, objectif hebdomadaire et notifications. |
| À propos | Avatar GitHub de 7Myo actualisé, pseudo et lien centrés ; dernière image en cache et image embarquée hors ligne. |
| Mises à jour | Détection des stables 7Myo/Cylearn en arrière-plan, notes originales et installation confirmée d’un paquet Windows x64 signé. Aucun lancement d’installation au démarrage. |

Les exemples de la Toolbox restent du texte : leur affichage ne lance aucune commande. Les commandes saisies manuellement dans un terminal s’exécutent avec les droits de l’utilisateur.

## Installer sous Windows 11

1. Ouvrir la [release v0.9.1](https://github.com/7Myo/Cylearn/releases/tag/v0.9.1).
2. Télécharger **Cylearn_0.9.1_x64-setup.exe** dans les fichiers de la release.
3. Vérifier si nécessaire son empreinte avec la commande ci-dessous et la comparer à celle des notes de version.
4. Lancer l’installateur et suivre ses étapes, puis ouvrir Cylearn.

```powershell
Get-FileHash .\Cylearn_0.9.1_x64-setup.exe -Algorithm SHA256
```

L’exécutable est **non signé Authenticode** ; le paquet de mise à jour possède une signature cryptographique Tauri distincte. Windows peut encore afficher SmartScreen lors de la première installation. Pour l’installation manuelle : vérifier sa provenance et son empreinte avant de décider de poursuivre ; ne pas désactiver les protections du système. Microsoft Edge WebView2 doit être disponible. Le ZIP du code source ne contient pas une application prête à installer.

Pour une mise à jour intégrée après la première installation de la V0.9.1, cliquer sur l’icône au-dessus de Réglages, lire les notes puis **Installer**. Terminer les opérations et fermer les terminaux avant de continuer. Le travail de session et les notes ouverts sont sauvegardés, les brouillons autorisés et l’écran courant sont repris. Aucun secret saisi dans un champ de clé n’est conservé comme brouillon. Une erreur de téléchargement ou de vérification laisse la version actuelle disponible.

La V0.9.0 publique ne contient aucun updater : la première installation de la version qui introduit cette fonction reste manuelle. Le parcours de validation utilise un bootstrap QA antérieur équipé du nouveau mécanisme ; il ne constitue pas un test de mise à jour intégrée depuis le binaire public V0.9.0. Les détails et résultats réellement exécutés figurent dans [la validation V0.9.1](docs/v0.9.1-validation.md).

Pour une mise à jour manuelle, sauvegarder les données importantes, terminer les installations d’outils en cours et fermer Cylearn avant de lancer le nouvel installateur. La conservation des données est vérifiée pendant les essais de chaque release. Un retour vers une version antérieure n’est pas garanti après migration de la base.

## Premiers pas

1. Ouvrir **Capture the Flag**, puis **Nouveau CTF**. Aucun formulaire n’est nécessaire pour commencer.
2. Ajouter un titre, la cible et l’objectif si utile, puis enregistrer les changements.
3. Choisir la durée cible et démarrer le chronomètre. Il continue à s’écouler lorsque Cylearn est fermé, jusqu’à sa pause ou la fin de la session.
4. Choisir PowerShell ou CMD et créer les terminaux nécessaires. Leur fermeture arrête leurs processus sous Windows.
5. Écrire dans le carnet et **enregistrer les notes avant de changer de session ou de fermer l’application**.
6. Retrouver les ressources dans la Toolbox et mettre des outils en favoris.

**Ctrl+K** ouvre la recherche globale. « CTF » retrouve Capture the Flag, y compris lorsque le nom complet est affiché.

Pour l’assistant, ouvrir Réglages, choisir le fournisseur et un modèle accessible à son compte, enregistrer sa clé dans le champ masqué puis activer. Dans une session, ouvrir le volet Assistant, poser une question et sélectionner explicitement le contexte. Préparer l’aperçu puis confirmer l’envoi. Les réponses restent du texte de conseil ; aucune commande ni outil n’est exécuté. Les requêtes API peuvent être facturées.

Pour Root-Me, ouvrir Réglages, saisir la clé dans le champ masqué de l’application, demander un aperçu avec un identifiant numérique, puis confirmer l’import. Ne jamais publier une clé dans une issue, une capture ou le dépôt.

## Plateformes et validation

| Plateforme | État réel |
| --- | --- |
| Windows 11 x64 | Compilation, installation et parcours réels exécutés sur le PC de développement. |
| Windows 10 x64 | Cible prévue ; aucune validation graphique locale. |
| Ubuntu 24.04 | Compilation et vérifications dans la CI ; cela ne valide pas l’interface sur un bureau Linux. |
| Arch Linux / Kali Linux | Contraintes documentées ; aucune validation graphique locale. |

Le coffre Root-Me et assistant est actuellement implémenté pour Windows. Sous Linux, l’intégration affiche une indisponibilité explicite et ne stocke pas la clé en clair. L’installation automatique d’outils est limitée au parcours Wireshark/WinGet sous Windows.

Voir les [contraintes techniques](docs/architecture.md), les [runs de CI](https://github.com/7Myo/Cylearn/actions) et les [résultats par release](https://github.com/7Myo/Cylearn/releases).

## Données et confidentialité

- Sessions, notes, dispositions et préférences sont conservées dans `cylearn.sqlite3`, dans le répertoire de données locales déclaré par le système pour Cylearn. Sous Windows, l’identifiant publié est `io.github.7myo.cylearn`.
- Les clés Root-Me et assistant utilisent le Gestionnaire d’identifiants Windows. L’interface ne reçoit pas leur valeur lors de la lecture de l’état du coffre.
- Interface, polices et logos vérifiés sont embarqués ; les marques sans droits de réutilisation vérifiés utilisent une icône neutre. Il n’y a pas de télémétrie cachée.
- Le profil public GitHub est actualisé depuis son API et son CDN d’avatars. La dernière image est gardée localement. Le contrôle de mise à jour contacte les releases publiques de 7Myo/Cylearn au démarrage ; aucun contenu de session n’y est envoyé.
- Les liens officiels ouvrent le navigateur système après un clic. Les requêtes Root-Me sont explicites, vers son domaine HTTPS officiel, sans redirection de la clé.
- L’assistant ne transmet que la question et le contexte sélectionné après confirmation à OpenAI ou Anthropic. Aucun envoi automatique ni nouvelle tentative automatique ; un délai expiré ne garantit pas que le fournisseur n’a pas traité ou facturé la requête. Aucun historique de conversation n’est enregistré.
- L’installation d’un outil contacte ses sources externes après confirmation. Consulter ses conditions et sa politique de confidentialité.

Pour sauvegarder la base manuellement, fermer complètement Cylearn avant de copier le fichier. Ne pas supprimer ni remplacer la base pendant que l’application fonctionne. Vérifier les notes et captures avant tout partage : elles peuvent contenir des informations privées.

Utiliser les terminaux et outils uniquement dans des environnements autorisés.

## Limites connues

- Les alertes s’affichent lorsque Cylearn fonctionne ; aucune notification en arrière-plan n’est promise lorsque l’application est fermée.
- Les statistiques hebdomadaires attribuent le temps à la semaine de création de la session ; une session couvrant plusieurs semaines n’est pas encore répartie.
- Huit terminaux simultanés au maximum. La disposition est restaurée, pas l’historique de sortie ni les anciens processus. L’updater refuse de commencer tant que des terminaux ou une installation d’outil sont actifs, afin de ne pas interrompre leurs opérations.
- Les notes nécessitent un enregistrement explicite pendant l’usage normal. L’installation d’une mise à jour sauvegarde le travail ouvert avant de redémarrer. Pas de synchronisation distante.
- Les appels IA authentifiés réels restent non testés faute de clés ; les retours HTTP sont vérifiés avec un serveur local. Les réponses peuvent être incorrectes : les vérifier avant usage.
- L’accès Root-Me authentifié réel n’a pas été testé faute de clé utilisateur ; les tests HTTP utilisent un serveur local.
- L’installation réelle de Wireshark et son élévation Windows n’ont pas été effectuées pendant les essais. Après expiration d’un délai WinGet, un installateur Windows peut continuer indépendamment. Voir les [limites détaillées](docs/tool-installation.md).
- Le navigateur intégré est reporté : API de vue enfant Tauri instable et isolation non validée. Aucune fenêtre de navigateur séparée en remplacement.
- La migration Rust est partielle. Le rendu existant est conservé lorsque sa réécriture n’améliore pas le produit.

## Développer et compiler

Chaîne vérifiée : **Node.js 24**, **Rust 1.100.0**, MSVC et SDK Windows. Installer les outils C++ et WebView2 selon les [prérequis officiels Tauri](https://v2.tauri.app/start/prerequisites/). Sous Linux, installer les dépendances natives de sa distribution ; ne pas supposer que les paquets Ubuntu portent les mêmes noms sous Arch ou Kali.

Depuis la racine du dépôt, dans PowerShell :

```powershell
npm.cmd ci
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.106 --locked
npm.cmd run tauri dev
```

Compiler l’installateur Windows :

```powershell
npm.cmd run tauri build -- --config src-tauri/tauri.unsigned.conf.json
```

Cette commande produit un installateur local sans artefacts de mise à jour signés. Pour le mainteneur Windows disposant de la clé chiffrée hors dépôt, `python scripts/sign-update.py build` produit l’installateur et sa signature. La clé privée et son mot de passe ne doivent jamais être ajoutés au dépôt ni aux assets ; les secrets de signature GitHub Actions sont configurés séparément. Voir [le fonctionnement de l’updater](docs/v0.9.1-updater-review.md).

Sortie normale : `src-tauri/target/release/bundle/nsis/`. Si `CARGO_TARGET_DIR` est défini, les sorties sont placées dans ce répertoire. Pour produire seulement l’exécutable embarquant l’interface :

```powershell
npm.cmd run tauri build -- --no-bundle --config src-tauri/tauri.unsigned.conf.json
```

### Organisation du code

| Dossier | Rôle |
| --- | --- |
| `src-tauri/src/` | Logique native Rust, SQLite, processus, coffre et intégrations. |
| `rust-ui/src/` | Rendu et comportements Rust/WASM : accueil, carnet, historique, Toolbox, apparence, profil, updater et panneaux Root-Me/assistant. |
| `shared/` | Modèles Rust partagés : validation, variables d’apparence et index normalisé du catalogue. |
| `src/` | Interface existante et montage des blocs Rust pendant la transition. |
| `public/` | Polices, logos et licences tierces. |
| `tests/` | Vérifications automatisées et parcours WebView2 Windows. |
| `docs/` | Architecture, limites, intégrations et travaux préparatoires. |

HTML/CSS assure le rendu dans la WebView. Le JavaScript généré par wasm-bindgen sert de liaison technique ; React/TypeScript et xterm restent présents dans les parties non migrées. Voir le [suivi de migration](docs/rust-ui-migration.md).

## Vérifier les changements

```powershell
npm.cmd run check:release
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo fmt --manifest-path rust-ui/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --features tauri/custom-protocol -- -D warnings
cargo clippy --locked --manifest-path rust-ui/Cargo.toml --target wasm32-unknown-unknown -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
```

Le test du coffre Windows exige une session utilisateur interactive. Il est exclu de la suite standard et a été exécuté séparément sur le PC Windows avec une entrée temporaire isolée :

```powershell
cargo test --locked --manifest-path src-tauri/Cargo.toml vault::tests::windows_vault_roundtrip_in_an_isolated_test_entry -- --ignored
```

Les scripts `*-local-check.mjs` lancent réellement l’application via WebView2. Ils peuvent créer des sessions de test ou modifier des préférences : utiliser un profil isolé ou une sauvegarde et nettoyer uniquement leurs données. Ne pas les lancer aveuglément sur une base de travail importante.

La V0.9 ajoute des tests de migration depuis le schéma V0.7, de lecture pendant une écriture réservée, de suivi de plusieurs chronomètres et de reprise sans doublon. Le script `tests/resources-local-check.mjs` mesure démarrage, mémoire et CPU dans l’application Windows réelle ; les conditions et résultats sont dans [la validation V0.9](docs/v0.9-validation.md).

Les notes de release distinguent tests unitaires, compilation CI, parcours graphiques et installation réelle. Un test non exécuté reste indiqué comme tel.

## Suite du projet

La V0.9.1 regroupe les fiches Toolbox, les thèmes Worket, le profil GitHub et le premier dispositif de mise à jour intégrée. Les plateformes Linux restent à valider graphiquement avant de proposer un paquet d’update compatible. La V1 nécessite l’accord du mainteneur.

## Contribuer et signaler un problème

Ouvrir une [issue](https://github.com/7Myo/Cylearn/issues) avec la version, le système, les étapes de reproduction et les résultats attendu/observé. Ajouter des journaux ou captures uniquement après suppression des clés et contenus privés.

Préserver les données existantes, limiter chaque changement à un bloc vérifiable et exécuter les contrôles appropriés. Ne pas ajouter de télémétrie, de commandes automatiques non demandées ni de secrets. Pour une faille sensible, éviter de publier des données personnelles ou un moyen d’exploitation dans une issue publique ; aucune adresse de signalement privé dédiée n’est actuellement annoncée.

## Livraison et documentation

À chaque version : actualiser ce README, le changelog et `PROGRESS.md`, vérifier les versions, tester les fonctions et le véritable installateur Windows, puis publier des notes indiquant nouveautés, tests, limites, installation et signature. `check:release` refuse un README ou un changelog dont la version ne correspond pas aux manifests. Il ne remplace pas la relecture du contenu ni les essais réels.

## Licence et crédits

Le code Cylearn est sous [licence MIT](LICENSE).

- Direction visuelle issue de [Worket](https://github.com/Alln13k/Worket), reprise avec l’autorisation donnée par le mainteneur.
- Bricolage Grotesque : [SIL Open Font License 1.1](public/licenses/bricolage-grotesque.txt).
- Glyphes Lucide : [licence fournie](public/licenses/Lucide.txt).
- Logos officiels : [sources, titulaires et licences](public/tool-logos/SOURCES.md). Ils sont embarqués sans modification pour identifier les outils ; aucune affiliation n’est revendiquée.

Les licences tierces sont conservées dans `public/licenses/`. Elles ne sont pas remplacées par la licence MIT du code Cylearn.
