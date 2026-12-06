# Assistant de conseil V0.8

La logique de validation, sélection du contexte, gestion des clés et transport HTTP est native Rust. Les réglages et le volet sont rendus par Rust/WASM ; React monte ces composants pendant la migration. HTML/CSS et le pont wasm-bindgen restent nécessaires au rendu WebView.

Désactivé par défaut. Choisir OpenAI ou Anthropic et un identifiant de modèle accessible au compte, sans modèle imposé. La clé reste dans le Gestionnaire d’identifiants Windows et aucun secret n’est placé dans SQLite. Sous Linux, le coffre non implémenté est signalé sans fichier de repli.

Chaque demande commence par un aperçu local : question, informations de session et notes seulement si cochées, texte ajouté explicitement. Les données sont marquées comme contenu non fiable. Aucun historique ni sortie de terminal n’est ajouté automatiquement. Le consentement expire après cinq minutes ou modification des réglages ; l’interface l’annule aussi à toute modification du contexte. Un aperçu ne peut servir qu’une fois et un seul envoi est autorisé à la fois.

Endpoints HTTPS fixes : https://api.openai.com/v1/responses et https://api.anthropic.com/v1/messages. Aucune redirection, connect timeout huit secondes, délai total quarante-cinq secondes, réponse limitée à 512 Kio et texte à 64 Kio. Les corps d’erreur ne sont pas affichés. Pas de nouvelle tentative automatique ; un timeout peut survenir après traitement facturable par le fournisseur. Les clés ne quittent le coffre que pendant l’envoi autorisé et utilisent des buffers Zeroizing et des headers sensibles.

Aucun outil ni fonction d’exécution n’est fourni au modèle. Seuls les blocs de texte sont affichés, comme texte brut. Les réponses sont des conseils : pas d’exploits, d’automatisation d’attaque ni de commandes exécutées. La séparation technique des terminaux empêche le modèle de les piloter ; elle ne garantit pas l’exactitude des réponses.

Tests : configuration SQLite, sélection explicite du contexte, payload sans outils, expiration/configuration, extraction texte et serveur HTTP local. Parcours Windows des réglages après redémarrage et du volet sans clé. Aucun appel fournisseur authentifié exécuté faute de clé. Les identifiants de modèle et droits du compte restent à vérifier auprès du fournisseur.
