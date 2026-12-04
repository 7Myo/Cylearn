# Progression Cylearn

Dernier jalon publié : V0.2.0, commit cbcf0ab sur main. CI Windows Server et Ubuntu validée.

V0.3 en cours : sessions SQLite, chronomètre et alertes persistants, bouton GitHub, tableau de bord alimenté par les sessions. Les tests Rust et frontend passent. Une installation NSIS x64 et un parcours Windows 11 ont vérifié le changement de session, une alerte sur une autre page et la reprise sans répétition après redémarrage. Le bouton GitHub a été activé sans erreur signalée par le système. Un build propre est en cours avant une nouvelle validation de l’installateur.

Limites : les temps hebdomadaires sont attribués à la semaine de création de chaque session. Les alertes s’affichent lorsque Cylearn fonctionne. Windows 10, Arch et Kali ne sont pas validés graphiquement. L’interface conserve React/TypeScript, sa migration vers Rust reste à faire.

Prochaine action : achever le build propre, tester l’installateur produit, contrôler les fichiers publiés puis créer le commit et la release v0.3.0 avec le fichier .exe. Ensuite commencer les terminaux V0.4.
