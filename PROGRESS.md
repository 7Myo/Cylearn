# Progression Cylearn

Correctif V0.7.1 isolé depuis v0.7.0 dans la branche codex/v0.7.1-fix. Les travaux V0.8 et V0.9.1 du répertoire principal sont conservés sans modification.

Échec CI identifié : install::tests::runner_reports_failure_and_stops_waiting_for_a_hung_process, expiration de dix secondes pendant le démarrage PowerShell du cas exit 7. Le test invoque désormais le binaire de tests Rust avec une fixture de sortie 7 ou d’attente. La fixture est ignorée en lancement direct mais réellement invoquée par le test parent. Assertions et délais conservés.

Tests locaux réussis : quinze tests Rust, quatre tests TypeScript, build frontend, formatage et Clippy natif. Fixture auxiliaire exécutée par le test parent. Build propre de l’installateur en cours (%TEMP%/Cylearn-v071-clean, session 86780).

Prochaine action : commit/push normal du correctif, attendre CI Windows/Linux verte, installer et tester le fichier 0.7.1 sous Windows 11, puis tag/release sans doublon. Reprendre ensuite V0.8 puis V0.9 ; Toolbox élargie et thèmes réservés à V0.9.1.
