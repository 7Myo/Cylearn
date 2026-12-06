# Journal des versions

## 0.9.1

- Toolbox portée à 25 fiches sourcées : détails cliquables, licence, OS, état observé, documentation, dépôt, guides et installation manuelle par OS. Index et validation Rust, recherche sans accents, catégories et favoris conservés. Logos officiels vérifiés ou icône neutre.
- Huit palettes Worket et modes clair/sombre/système. Personnalisation des trois couleurs, verre, arrondis et texte ; aperçu, sauvegarde temporisée et remise par défaut. Modèle partagé et interface en Rust.
- Avatar public GitHub actualisé, 7Myo et lien centrés ; dernière image conservée et repli embarqué.
- Mise à jour intégrée Rust : stables du dépôt officiel, notes originales, confirmation par Installer, progression, signature obligatoire liée à la version et relance. Aucun démarrage d’installation automatique. Pas de bouton Installer sans paquet signé compatible.
- Sauvegarde transactionnelle des champs de session/notes et journal de reprise de brouillons autorisés, sans clés. Installation refusée si terminaux ou installation d’outil actifs.
- Publication des signatures et du manifeste Windows x64 par GitHub Actions, clé privée chiffrée hors dépôt et secrets CI protégés. README mis à jour.

### Validation

- 29 tests Rust standard, tests de signature d’un vrai installateur et d’altération, 4 TypeScript, Clippy natif/WASM. Windows : thèmes au redémarrage, remise par défaut, huit miniatures, fiches/recherche/largeur réduite, avatar actualisé puis hors ligne.
- Installateur final 0.9.1 installé sous Windows 11 ; carnet, PowerShell/CMD, GitHub, chronomètre et alertes au redémarrage validés. CI et parcours complet de mise à jour à confirmer avant publication ; voir docs/v0.9.1-validation.md.

### Limites

- Windows 11 x64 est le seul parcours graphique et d’update à valider ici. Linux : compilation CI, sans proposition d’installation intégrée ; Windows 10, Arch et Kali non testés graphiquement.
- La V0.9.0 publique ne contient aucun updater : première installation manuelle requise. Le bootstrap QA équipé permet le test vers la nouvelle stable, sans annoncer un parcours depuis l’ancien binaire public.
- Signature Tauri des paquets distincte d’Authenticode : l’exécutable reste non signé par Windows. Les sessions de terminal doivent être fermées avant l’update ; anciens processus et sorties non restaurés.
- Toolbox : pas d’auto-installateur nouveau non vérifié, aucune installation réelle d’outil tiers annoncée. Certains liens éditeurs peuvent exiger un navigateur ou un formulaire. Vue web intégrée toujours reportée ; IA facultative, sans exécution.

## 0.9.0

- Suivi des chronomètres actifs groupé dans Rust : un seul appel périodique, sans transférer toutes les sessions ni leurs contenus chaque seconde.
- Corrige la concurrence entre suivi global et session masquée qui pouvait cacher une alerte sur le tableau de bord. Un seul circuit émet les alertes ; les mises à jour portent une révision pour ignorer les retours devenus anciens.
- Ouverture des bases déjà migrées sans réservation de verrou d’écriture. Migration transactionnelle conservée et refus des schémas futurs.
- Tests de conservation intégrale du schéma V0.7, de lecture concurrente, de chronomètres multiples et de reprise. Mesure reproductible du démarrage, de la mémoire et du CPU Windows.

### Validation

- 24 tests Rust standard, test du coffre interactif séparé, 4 TypeScript, formatage et Clippy natif/WASM réussis. CI Windows et Ubuntu verte (run 47649799149).
- Installateur final 0.9.0 exécuté, application installée testée : reprise V0.8 → V0.9 des notes, dispositions et préférences IA, chronomètre/alertes après redémarrage, recherche, largeur réduite, logos/favoris, GitHub, couleur après redémarrage, fermeture brutale et reprise des terminaux. Données SQLite préexistantes identiques.
- Mesure finale Windows : accueil 632 ms, sept processus, working sets agrégés 370,1 à 375,8 Mio, CPU 1,69 % d’un cœur sur 6,48 s. Échantillon isolé, sans garantie de performance ; protocole et limites dans docs/v0.9-validation.md.

### Limites

- Windows 11 x64 prioritaire. Compilation Ubuntu en CI distincte de toute validation graphique Linux ; Windows 10, Arch et Kali non testés graphiquement.
- Coffre Windows uniquement, fournisseurs IA et Root-Me authentifiés non testés sans clés. Notes enregistrées explicitement ; anciens processus et sorties de terminal non restaurés. Installateur non signé.
- Vue web intégrée reportée. Toolbox élargie, thèmes Worket, avatar et mise à jour intégrée signée réservés à V0.9.1. Pas de V1.

## 0.8.0

- Assistant de conseil facultatif OpenAI/Anthropic, désactivé par défaut ; modèle configurable et modes direct/pédagogue.
- Réglages et volet écrits en Rust/WASM. Clés dans le coffre Windows, sans lecture de leur valeur par l’interface.
- Contexte sélectionné explicitement, aperçu local puis confirmation par envoi. Aucun outil, exécution de commande, retry automatique ni historique de conversation persistant.
- Messages utilisateur pour clé absente/refusée, réponse invalide, réseau, modèle et limites du fournisseur.
- README complet et contrôle de cohérence documentaire ajouté à la CI.

### Validation

- Vingt et un tests Rust standard et quatre tests TypeScript ; formatage et Clippy natif/WASM.
- Serveur HTTP local : succès des deux formats, authentification refusée, limites, erreur HTTP, réponse invalide, trop volumineuse et tronquée.
- Application Windows réelle : réglages retrouvés après redémarrage, modèle invalide refusé, aperçu sans réseau, consentement invalidé à la modification, erreur de clé absente et repli du volet.
- Build propre 0.8.0, installateur exécuté (code 0), version du registre et de l’exécutable vérifiée. Application installée : recherche, largeur réduite, logos/favoris, GitHub, assistant, notes et terminaux PowerShell/CMD après redémarrage. Comparaison SQLite des données préexistantes identique après nettoyage ciblé QA.

### Limites

- Aucun appel fournisseur authentifié réel exécuté faute de clés ; tests HTTP locaux uniquement. Les requêtes confirmées peuvent être facturées et les réponses doivent être vérifiées.
- Coffre Windows seulement ; assistant indisponible sous Linux sans coffre, sans repli en clair. Linux : compilation CI, validation graphique non effectuée.
- Installateur non signé ; navigateur intégré toujours reporté. Toolbox élargie, thèmes complets, avatar et mise à jour intégrée réservés à V0.9.1.

## 0.7.1

- Corrige le test Windows du lanceur d’installation : les cas de sortie non nulle et de dépassement utilisent un sous-processus Rust déterministe plutôt qu’un shell. Les assertions et délais restent conservés.
- Aucun changement des fonctions d’installation ni des données utilisateur.

### Validation

- Quinze tests Rust standard réussis localement, dont code de sortie 7 et dépassement du délai ; la fixture auxiliaire est invoquée par le test parent. Quatre tests TypeScript, build frontend, formatage et Clippy natif réussis. CI Windows et Ubuntu réussie (run 47644011275).
- Installateur 0.7.1 exécuté manuellement, version vérifiée dans le registre/exécutable, application installée testée sous Windows 11 (navigation, catalogue, notes et terminaux après redémarrage). Données préexistantes comparées et conservées.

## 0.7.0

- Intégration Root-Me facultative : clé conservée dans le coffre Windows, aperçu de challenge demandé explicitement, puis création confirmée d’une nouvelle session.
- Refus des redirections, plafonnement des réponses et validation des données ; les descriptions restent du texte sans HTML actif.
- Tableau de bord migré vers Rust/WASM avec statistiques locales et temps total.
- Toolbox et Capture the Flag, abrégé CTF en fenêtre étroite ; quatre logos officiels embarqués avec sources et licences.

### Validation

- Quinze tests Rust standard, test séparé du coffre Windows, quatre tests TypeScript, Clippy natif/WASM.
- Tests HTTP locaux de format, limites, authentification refusée et redirection ; import persistant sans modification des sessions existantes.
- Parcours Windows de la configuration Root-Me sans clé, de navigation, de recherche, de largeur réduite et des logos officiels.

### Limites

- Aucun accès Root-Me authentifié réel testé faute de clé utilisateur ; les tests HTTP utilisent un serveur local.
- Coffre système disponible sous Windows ; sous Linux, l’intégration affiche une indisponibilité explicite et ne stocke aucune clé en clair.
- Vue web intégrée reportée : API enfant Tauri instable et isolation non validée. Aucune fenêtre de navigateur séparée en remplacement.
- Interface Rust encore partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur non signé.

## 0.6.0

- Choix PowerShell ou CMD par terminal sous Windows, conservé dans la disposition.
- Catalogue rendu en Rust/WASM : recherche, catégories, favoris locaux, exemples et liens officiels pour quatre outils pédagogiques.
- Parcours d’installation Wireshark via WinGet : plan et conditions, confirmation explicite, installateur interactif, code de sortie et vérification de présence.

### Validation

- Onze tests Rust et quatre tests TypeScript ; Clippy natif et WASM.
- Parcours Windows de création et restauration PowerShell/CMD, recherche, favoris et annulation du plan d’installation.
- Tests d’échec et de dépassement du délai d’un processus ; aucun paquet tiers installé pendant ces essais.

### Limites

- L’installateur de Wireshark et son élévation Windows ne sont pas validés par une installation réelle. Les délais et limites sont détaillés dans docs/tool-installation.md.
- Installation automatique proposée uniquement pour Wireshark sous Windows avec WinGet. Autres outils : liens officiels. Logos du catalogue encore à intégrer.
- Migration de l’interface Rust partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur Cylearn non signé.

## 0.5.0

- Carnet local par session, enregistrement explicite et reprise après redémarrage.
- Historique des sessions avec temps enregistré, état et sélection de session.
- Premier composant d’interface migré en Rust/WASM : carnet et historique. HTML et CSS assurent le rendu ; JavaScript conserve un pont IPC et le montage transitoire depuis React.

### Validation

- Huit tests Rust, dont sauvegarde, réouverture et validation des notes ; quatre tests TypeScript et Clippy natif/WASM.
- Carnet Rust réellement utilisé dans Cylearn sous Windows 11, fermeture complète et reprise du texte enregistré.

### Limites

- Enregistrer les notes avant de changer de session ou fermer Cylearn. Pas de synchronisation distante.
- Migration de l’interface encore partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur non signé.

## 0.4.0

- Terminaux interactifs indépendants dans chaque espace CTF, avec déplacement, redimensionnement, affichage côte à côte ou superposé.
- Restauration de la disposition des terminaux à la réouverture d’une session. De nouveaux shells sont créés au redémarrage.
- Confirmation avant la fermeture d’un terminal ou de Cylearn lorsque des terminaux sont ouverts.
- Harmonisation des espaces CTF, des réglages et de la page À propos avec l’interface sombre de Cylearn.

### Validation

- Sept tests Rust, dont deux terminaux indépendants, redimensionnement et arrêt d’un processus enfant sous Windows, ainsi que quatre tests TypeScript.
- Parcours Windows 11 de deux terminaux, saisie interactive, isolation, disposition, confirmation, réouverture et arrêt brutal de l’application.
- Compilation et audit des dépendances. Les paquets non maintenus signalés par RustSec sont documentés dans la V0.3.

### Limites

- Huit terminaux au maximum peuvent être ouverts simultanément dans l’application.
- La disposition est conservée. L’historique des shells et les processus terminés ne sont pas restaurés.
- Windows 10, Arch et Kali ne sont pas validés graphiquement. Les processus Linux détachés de leur groupe de terminal peuvent nécessiter une fermeture manuelle.
- L’installateur Windows n’est pas signé.

## 0.3.0

- Création immédiate d’espaces CTF, édition des informations principales et reprise des sessions enregistrées localement.
- Chronomètre persistant avec durée cible, pause, reprise et alertes silencieuses. Le temps continue à s’écouler lorsque l’application est fermée.
- Tableau de bord alimenté par les sessions et bouton GitHub dans À propos.

### Validation

- Quatre tests de navigation et de couleurs et six tests Rust, dont migration SQLite et persistance du chronomètre.
- Sous Windows 11, installation NSIS x64, ouverture de l’application installée, changement de session et redémarrage après une alerte.
- Les minutes hebdomadaires comptent les sessions créées pendant la semaine courante. Une session couvrant plusieurs semaines est entièrement attribuée à sa semaine de création.
- Le navigateur intégré, les terminaux et le carnet restent prévus dans les versions suivantes. Les alertes s’affichent lorsque l’application fonctionne.
- L’installateur Windows n’est pas signé. Windows 10, Arch et Kali n’ont pas été testés graphiquement.

## 0.2.0

- Tableau de bord avec objectif hebdomadaire, état des sessions et accès à Root-Me, Hack The Box et TryHackMe.
- Réglages en français et en anglais, quatre couleurs prédéfinies et champ HEX avec aperçu immédiat.
- Préférences SQLite locales et validation côté Rust. Les options de navigateur et de notifications sont stockées en vue de leurs versions respectives.

### Validation

- Compilation optimisée et parcours dans WebView2 sous Windows 11. Les tests couvrent la lecture des réglages, l’aperçu de couleur et le retour à l’accent enregistré, ainsi que l’enregistrement de la langue et de la couleur puis leur restauration au redémarrage.
- Deux tests Rust vérifient la persistance SQLite et le rejet des valeurs invalides. Quatre tests TypeScript vérifient la navigation, la validation HEX et le contraste.
- Les statistiques s’initialisent sans session. Le suivi des activités, le navigateur intégré et les notifications ne font pas partie de cette version.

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
